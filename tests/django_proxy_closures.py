"""Run Django's new_method_proxy against CPython on lazy and initialized objects."""

import argparse
import ast
from collections import Counter
import gzip
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import types

import django
from django.utils.functional import new_method_proxy
from django_catalog_sites import FIXTURES, REPO, ROOT, compile_native

LEDGER = REPO / "docs/django-proxy-closures.tsv.gz"


def check(args, work):
    assert django.get_version() == "5.2.15"
    (work / "proxy.py").write_text(
        "empty = object()\n" + inspect.getsource(new_method_proxy)
    )
    source = Path(types.__file__).read_text()
    factory = next(
        n
        for n in ast.parse(source).body
        if isinstance(n, ast.FunctionDef) and n.name == "_cell_factory"
    )
    tb_types = next(
        n
        for n in ast.parse(source).body
        if isinstance(n, ast.Try)
        and any(
            isinstance(t, ast.Name) and t.id == "TracebackType" for t in ast.walk(n)
        )
    )
    (work / "factory.py").write_text(
        "\n".join(
            (
                "import sys",
                ast.get_source_segment(source, factory),
                ast.get_source_segment(source, tb_types),
                "def encoding():\n    return sys.getdefaultencoding()",
                "saved = encoding",
                "del sys, encoding",
                *(
                    inspect.getsource(fn)
                    for fn in (
                        types.resolve_bases,
                        types._calculate_meta,
                        types.prepare_class,
                    )
                ),
            )
        )
    )
    entry, controls = (work / "main.py", work / "checks.py")
    shutil.copyfile(FIXTURES / "django_proxy_closures.py", entry)
    shutil.copyfile(FIXTURES / "closure_cells.py", controls)
    binary, checks = work / "django-proxy-closures", work / "closure-checks"
    compile_native(controls, checks, args.baseline)
    expected_checks = subprocess.check_output([sys.executable, controls])
    actual_checks = subprocess.check_output([checks])
    assert actual_checks == expected_checks, (actual_checks, expected_checks)
    compile_native(entry, binary, args.baseline)
    paths = sorted(
        p.relative_to(ROOT).as_posix()
        for p in ROOT.rglob("*")
        if p.suffix in {".py", ".html", ".css", ".js"}
    )
    keys = Counter(part for path in paths for part in Path(path).parts[:-1])
    needles = sorted(keys, key=lambda k: (-keys[k], k))[:50]
    sampled = [paths[i * (len(paths) - 1) // 999] for i in range(1000)]
    rows = [
        "\t".join((path, key, mode))
        for path in sampled
        for key in needles
        for mode in ("lazy", "ready")
    ]
    assert len(set(rows)) == len(rows) == 100000
    data = ("\n".join(rows) + "\n").encode()
    expected = subprocess.check_output([sys.executable, entry], input=data)
    actual = subprocess.check_output([binary], input=data)
    if actual != expected:
        for row, a, e in zip(rows, actual.splitlines(), expected.splitlines()):
            assert a == e, (row, a, e)
        raise AssertionError("different output lengths")
    results = expected.decode().splitlines()
    assert len(results) == len(rows)
    ledger = (
        "case\tdjango_path\tneedle\tinitial_state\t(first_call, second_call, setup_count)\n"
        + "".join(
            f"{i}\t{row}\t{result}\n"
            for i, (row, result) in enumerate(zip(rows, results), 1)
        )
    ).encode()
    if args.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        for path in (binary, checks):
            shutil.copy2(path, args.save / path.name)
        (args.save / "input").write_bytes(data)
        (args.save / "expected").write_bytes(expected)
        (args.save / "checks.expected").write_bytes(expected_checks)
        (args.save / "replay.sh").write_text("""set -eu
cd "$(dirname "$0")"
actual=$(mktemp)
trap 'rm -f "$actual"' EXIT
./closure-checks > "$actual"
cmp checks.expected "$actual"
./django-proxy-closures <input > "$actual"
cmp expected "$actual"
""")
    print(
        "100,000 new_method_proxy cases and closure controls matched CPython",
        dict(Counter(results)),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(parser.parse_args(), Path(tmp))
