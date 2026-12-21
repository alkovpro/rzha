"""Differential tests for collecting cycles of Django signal receivers."""
import argparse
import ast
import gzip
import os
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

import django
from django_catalog_sites import FIXTURES, REPO, ROOT, class_slice, compile_native

LEDGER = REPO / "docs/django-receiver-cycles.tsv.gz"


def inputs():
    # Five receivers, each with six choices of outgoing edge and one root bit.
    space = 6**5 * 32
    for i in range(150_000):
        edges, roots = divmod(i * (space - 1) // 149_999, 32)
        targets = []
        for _ in range(5):
            edges, digit = divmod(edges, 6)
            targets.append("-01234"[digit])
        prefix = "".join(targets) + "\t" + format(roots, "05b")
        for collect in ("0", "1"):
            yield prefix + "\t" + collect


def target_sources(stdlib):
    # Keep method decorators and bodies exactly as installed on the target.
    source = (stdlib / "weakref.py").read_text()
    nodes = ast.parse(source).body
    cls = next(n for n in nodes if isinstance(n, ast.ClassDef) and n.name == "finalize")
    pieces = ["import sys", "class finalize:", "    _registry = {}",
              "    _dirty = False", "    _shutdown = False"]
    for node in cls.body:
        if getattr(node, "name", "") in {"_exitfunc", "_select_for_exit"}:
            first = node.decorator_list[0].lineno - 1
            pieces.append("\n".join(source.splitlines()[first:node.end_lineno]))
    source = (stdlib / "copyreg.py").read_text()
    for n in ast.parse(source).body:
        if getattr(n, "name", "") in {"pickle_union", "_reconstructor"}:
            pieces.append(ast.get_source_segment(source, n))
    return "\n".join(pieces) + "\n"


def check(args, work):
    assert django.get_version() == "5.2.15"
    (work / "dispatcher_slice.py").write_text(
        "import _weakref as weakref\n" + class_slice(
            ROOT / "dispatch/dispatcher.py", "Signal", {"_clear_dead_receivers", "_remove_receiver"}
        )
    )
    (work / "target_sources.py").write_text(target_sources(Path(sysconfig.get_path("stdlib"))))
    entry = work / "controls.py"
    shutil.copyfile(FIXTURES / "gc_controls.py", entry)
    controls = work / "gc-controls"
    compile_native(entry, controls, args.baseline)
    oracle = subprocess.run([sys.executable, entry], env={**os.environ, "PYTHONNODEBUGRANGES": "1"},
                            capture_output=True, check=True)
    native = subprocess.run([controls], capture_output=True, check=True)
    assert native.stdout == oracle.stdout, (native.stdout, oracle.stdout)
    assert native.stderr == oracle.stderr, (native.stderr, oracle.stderr)
    entry = work / "main.py"
    source = (FIXTURES / "django_receiver_cycles.py").read_text()
    entry.write_text(source)
    binary = work / "django-receiver-cycles"
    compile_native(entry, binary, args.baseline)
    real = work / "oracle.py"
    real.write_text(source.replace("from dispatcher_slice import Signal", "from django.dispatch import Signal"))
    rows = list(inputs())
    assert len(rows) == len(set(rows)) == 300_000
    data = ("\n".join(rows) + "\n").encode()
    expected = subprocess.check_output([sys.executable, real], input=data)
    actual = subprocess.check_output([binary], input=data)
    results = expected.decode().splitlines()
    assert len(results) == len(rows)
    if actual != expected:
        for row, got, want in zip(rows, actual.splitlines(), expected.splitlines()):
            assert got == want, (row, got, want)
        raise AssertionError("output length differs")
    ledger = ("case\tedges\troots\tcollect\t(survivors,dirty_before,dirty_after)\n"
              + "".join(f"{i}\t{row}\t{r}\n" for i, (row, r) in enumerate(zip(rows, results), 1))).encode()
    if args.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        for path in (binary, controls):
            shutil.copy2(path, args.save / path.name)
        for name, content in (("input", data), ("expected", expected), ("controls.expected", oracle.stdout)):
            (args.save / name).write_bytes(content)
        # The final image contains no source files for traceback line lookup.
        (args.save / "trace.expected").write_bytes(b"".join(
            line for line in oracle.stderr.splitlines(keepends=True) if not line.startswith(b"    ")
        ))
        (args.save / "replay.sh").write_text(
            'set -eu\ncd "$(dirname "$0")"\ntmp=$(mktemp -d)\n'
            'trap \'rm -rf "$tmp"\' EXIT\n./gc-controls > "$tmp/out" 2> "$tmp/err"\n'
            'cmp "$tmp/out" controls.expected\nsed \'/^    /d\' "$tmp/err" > "$tmp/trace"\n'
            'cmp "$tmp/trace" trace.expected\n./django-receiver-cycles < input > "$tmp/out"\ncmp expected "$tmp/out"\n'
        )
    print("300,000 Django receiver graph cases and GC/finalizer controls matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    with tempfile.TemporaryDirectory() as scratch:
        check(parser.parse_args(), Path(scratch).resolve())
