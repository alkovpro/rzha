"""Compare native protocol 0/1 reduction with Django and the target CPython."""
import argparse
import ast
import gzip
from itertools import zip_longest
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

import django
from django_catalog_sites import FIXTURES, REPO, ROOT, class_slice, compile_native

LEDGER = REPO / "docs/django-reduction-state.tsv.gz"


def rows():
    for i in range(75_000):
        n = i * (4**10 - 1) // 74_999
        digits = ""
        for _ in range(10):
            n, digit = divmod(n, 4)
            digits += str(digit)
        for kind in "RT":
            for proto in "01":
                yield f"{digits}\t{kind}\t{proto}"


def prepare(work):
    source = (Path(sysconfig.get_path("stdlib")) / "copyreg.py").read_text()
    nodes = [n for n in ast.parse(source).body
             if getattr(n, "name", None) in {"_reduce_ex", "_reconstructor"}
             or isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name)
             and n.targets[0].id in {"_HEAPTYPE", "_new_type"}]
    assert len(nodes) == 4
    (work / "reducer_slice.py").write_text("\n".join(ast.get_source_segment(source, n) for n in nodes))
    response = ROOT / "template/response.py"
    (work / "django_slice.py").write_text(
        "class ContentNotRenderedError(Exception):\n    pass\n" +
        class_slice(response, "SimpleTemplateResponse", {"rendering_attrs", "__getstate__"}) +
        class_slice(ROOT / "test/runner.py", "RemoteTestResult", {"__getstate__"})
    )


def check(work, args):
    assert django.get_version() == "5.2.15"
    prepare(work)
    controls = work / "reduction-controls"
    entry = work / "controls.py"
    shutil.copyfile(FIXTURES / "reduction_controls.py", entry)
    compile_native(entry, controls, args.baseline)
    reference = subprocess.check_output([sys.executable, entry])
    assert subprocess.check_output([controls]) == reference
    source = (FIXTURES / "django_reduction_state.py").read_text()
    entry = work / "main.py"
    entry.write_text(source)
    binary = work / "django-reduction-state"
    compile_native(entry, binary, args.baseline)
    real = work / "oracle.py"
    real.write_text(source.replace("from reducer_slice", "from copyreg").replace(
        "from django_slice import ContentNotRenderedError, SimpleTemplateResponse, RemoteTestResult",
        "from django.template.response import ContentNotRenderedError, SimpleTemplateResponse\n"
        "from django.test.runner import RemoteTestResult"
    ))
    cases = list(rows())
    assert len(cases) == len(set(cases)) == 300_000
    data = ("\n".join(cases) + "\n").encode()
    expected = subprocess.check_output([sys.executable, real], input=data)
    actual = subprocess.check_output([binary], input=data)
    if actual != expected:
        for row, got, want in zip_longest(cases, actual.splitlines(), expected.splitlines()):
            assert got == want, (row, got, want)
    results = expected.decode().splitlines()
    assert len(results) == len(cases)
    ledger = ("case\tfields\tclass\tprotocol\tstate_or_error\n" +
              "".join(f"{i}\t{row}\t{v}\n" for i, (row, v) in enumerate(zip(cases, results), 1))).encode()
    if args.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(controls, args.save / controls.name)
        (args.save / "controls.expected").write_bytes(reference)
        shutil.copy2(binary, args.save / binary.name)
        (args.save / "input").write_bytes(data)
        (args.save / "expected").write_bytes(expected)
        (args.save / "replay.sh").write_text(
            'set -eu\ncd "$(dirname "$0")"\ntmp=$(mktemp)\n'
            'trap \'rm -f "$tmp"\' EXIT\n./reduction-controls > "$tmp"\ncmp controls.expected "$tmp"\n./django-reduction-state < input > "$tmp"\ncmp expected "$tmp"\n'
        )
    print("300,000 Django reduction cases matched the target CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    parser.add_argument("--baseline", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch).resolve(), parser.parse_args())
