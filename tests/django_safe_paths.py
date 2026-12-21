"""Differential test of Django's safe_join on POSIX file and directory names."""

import argparse
import gzip
import inspect
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django.core.exceptions import SuspiciousFileOperation, SuspiciousOperation
from django.utils._os import safe_join
from django_catalog_sites import ROOT, FIXTURES, REPO, compile_native

LEDGER = REPO / "docs/django-safe-paths.tsv.gz"


def sample(items, count):
    return [items[i * (len(items) - 1) // (count - 1)] for i in range(count)]


def cases():
    # Only include distributed source/assets, independent of wheel bytecode caches.
    paths = sorted(
        p.relative_to(ROOT).as_posix()
        for p in ROOT.rglob("*")
        if p.is_file()
        and "__pycache__" not in p.parts
        and p.suffix in {".py", ".html", ".css", ".js", ".mo"}
    )
    dirs = sorted({str(Path(path).parent) for path in paths} - {"."})
    for directory in sample(dirs, 200):
        base = "/srv/django/" + directory
        leaf = directory.rsplit("/", 1)[-1]
        for path in sample(paths, 100):
            yield (base, *path.split("/"))
            yield (base, base + "/./" + path)
            yield (base, base + "-archive/" + path)
            yield (base, "..", "outside-" + leaf, path)
            yield (base, "..", leaf, path)


def expected(fields):
    try:
        return safe_join(*fields)
    except SuspiciousFileOperation as exc:
        return type(exc).__name__ + ": " + str(exc)


def check(args, work):
    assert django.get_version() == "5.2.15"
    pkg = work / "django"
    for directory in (pkg, pkg / "utils", pkg / "core"):
        directory.mkdir()
        (directory / "__init__.py").touch()
    (pkg / "core/exceptions.py").write_text(
        inspect.getsource(SuspiciousOperation)
        + "\n"
        + inspect.getsource(SuspiciousFileOperation)
    )
    (pkg / "utils/_os.py").write_text(
        "from os.path import abspath, dirname, join, normcase, sep\nfrom django.core.exceptions import SuspiciousFileOperation\n\n"
        + inspect.getsource(safe_join)
    )
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_safe_join.py", entry)
    binary = work / "django-safe-join"
    compile_native(entry, binary, args.baseline)
    inputs = list(cases())
    assert len(inputs) == len(set(inputs)) == 100000
    controls = [
        ("/", "..", "x"),
        ("//", "entry"),
        ("///root", ".."),
        ("/x", ""),
        ("/x", "/x"),
        ("/x", "/xy"),
        ("/x", "a", ".."),
        ("/x", "λ"),
        ("/base",),
        ("/x", "/"),
    ]
    outputs = [expected(f) for f in inputs + controls]
    data = ("\n".join("\t".join(row) for row in inputs + controls) + "\n").encode()
    result = subprocess.run([binary], input=data, capture_output=True)
    assert result.returncode == 0, result.stderr[-1000:]
    actual = result.stdout.decode().splitlines()
    assert len(actual) == len(outputs)
    for i, (a, b) in enumerate(zip(actual, outputs)):
        assert a == b, (i, a, b)
    rows = ["case\tbase\tcomponents (JSON)\tresult"]
    for i, (fields, out) in enumerate(zip(inputs, outputs), 1):
        rows.append(
            f"{i}\t{fields[0]}\t{json.dumps(fields[1:], ensure_ascii=False)}\t{out}"
        )
    ledger = ("\n".join(rows) + "\n").encode()
    if args.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    control = work / "posix_imports.py"
    shutil.copyfile(FIXTURES / control.name, control)
    checks = work / "posix-checks"
    compile_native(control, checks, args.baseline)
    files = work / "files"
    files.mkdir()
    (files / "file").touch()
    (files / "dirlink").symlink_to(".", target_is_directory=True)
    (files / "broken").symlink_to("missing")
    oracle = subprocess.check_output([sys.executable, control], cwd=files)
    assert subprocess.check_output([checks], cwd=files) == oracle
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, args.save / binary.name)
        shutil.copy2(checks, args.save / checks.name)
        (args.save / "controls.expected").write_bytes(oracle)
        (args.save / "input").write_bytes(data)
        (args.save / "expected").write_bytes(result.stdout)
        (args.save / "replay.sh").write_text("""set -eu
cd "$(dirname "$0")"
suite=$(pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
./django-safe-join < input > "$work/actual"
cmp expected "$work/actual"
cd "$work"
touch file
ln -s . dirlink
ln -s missing broken
"$suite/posix-checks" > controls
cmp "$suite/controls.expected" controls
""")
    rejected = sum(
        o.startswith("SuspiciousFileOperation:") for o in outputs[: len(inputs)]
    )
    print(
        f"{len(inputs)} safe_join cases matched Django ({len(inputs) - rejected} accepted, {rejected} rejected); {len(controls)} controls"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as directory:
        check(parser.parse_args(), Path(directory))
