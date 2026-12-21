"""Compare compiled Django If-Match decisions and source-frame events with CPython."""
import argparse
import ast
import gzip
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django_catalog_sites import FIXTURES, ROOT, REPO, compile_native

LEDGER = REPO / "docs/django-trace-hooks.tsv.gz"
MODES = ("plain", "calls", "trace", "quiet", "profile", "both")


def etag_cases():
    paths = sorted(p.relative_to(ROOT).as_posix() for p in ROOT.rglob("*.py"))
    targets = [""] + [('W/' if i % 2 else '') + f'"{path}"'
                      for i, path in enumerate(paths[:199])]
    for target in targets:
        rows = ["", "*"]
        for i in range(248):
            other = f'"{paths[199 + i]}"'
            candidate = target or '"absent"'
            rows.append([other, f"{candidate}|{other}", f"{other}|{candidate}"][i % 3])
        assert len(set(rows)) == 250
        for row in rows:
            yield f"{target}\t{row}"


def verify(work, options):
    assert django.get_version() == "5.2.15"
    source = (ROOT / "utils/cache.py").read_text()
    fn = next(n for n in ast.parse(source).body if getattr(n, "name", "") == "_if_match_passes")
    (work / "cache_slice.py").write_text("\n" * (fn.lineno - 1) + ast.get_source_segment(source, fn) + "\n")
    fixture = (FIXTURES / "django_trace_hooks.py").read_text()
    entry = work / "main.py"
    entry.write_text(fixture)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from cache_slice import", "from django.utils.cache import"))
    binary = work / "django-trace-hooks"
    compile_native(entry, binary, options.baseline)
    rows = list(etag_cases())
    assert len(set(rows)) == 50_000
    data = ("\n".join(rows) + "\n").encode()
    ledger = work / "ledger"
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp)', "trap 'rm -f \"$tmp\"' EXIT"]
    if options.save:
        options.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, options.save / binary.name)
        (options.save / "input").write_bytes(data)
    for name in ("trace_hook_controls", "thread_stack_size"):
        fixture = FIXTURES / f"{name}.py"
        native = work / name
        compile_native(fixture, native, options.baseline)
        reference = subprocess.check_output([sys.executable, fixture])
        assert subprocess.check_output([native]) == reference, name
        if options.save:
            shutil.copy2(native, options.save / name)
            (options.save / f"{name}.expected").write_bytes(reference)
            replay.extend([f'./{name} > "$tmp"', f'cmp "$tmp" {name}.expected'])
    count = 0
    with ledger.open("wb") as raw, gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as out:
        out.write(b"case\tobserver\ttarget\tcandidates\tdecision_and_source_events\n")
        for mode in MODES:
            expected = subprocess.check_output([sys.executable, oracle, mode], input=data)
            actual = subprocess.check_output([binary, mode], input=data)
            for row, want, got in zip(rows, expected.splitlines(), actual.splitlines(), strict=True):
                assert want == got, (mode, row, want, got)
                count += 1
                out.write(f"{count}\t{mode}\t{row}\t".encode() + want + b"\n")
            assert actual == expected
            if options.save:
                (options.save / f"{mode}.expected").write_bytes(expected)
                replay.extend([f'./{binary.name} {mode} < input > "$tmp"', f'cmp "$tmp" {mode}.expected'])
    assert count == 300_000
    if options.write_ledger:
        shutil.copyfile(ledger, LEDGER)
    else:
        with gzip.open(ledger) as actual, gzip.open(LEDGER) as expected:
            while chunk := actual.read(1024 * 1024):
                assert chunk == expected.read(len(chunk))
            assert not expected.read(1)
    if options.save:
        (options.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print(f"{count:,} Django If-Match decisions and source event transcripts matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as temp:
        verify(Path(temp), parser.parse_args())
