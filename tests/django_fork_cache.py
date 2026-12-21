"""Compare versioned Django cache entries across real native forks with CPython."""
import argparse
import ast
import gzip
from itertools import product
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django_catalog_sites import FIXTURES, ROOT, REPO, class_slice, compile_native

LEDGER = REPO / "docs/django-fork-cache.tsv.gz"
NATIVE_BACKEND = """
class MemoryCache(BaseCache):
    def __init__(self):
        self.version = 1
        self.data = {}

    def get(self, key, default, version):
        return self.data.get(default_key_func(key, "worker-test", version), default)

    def set(self, key, value, version):
        self.data[default_key_func(key, "worker-test", version)] = value

    def delete(self, key, version):
        return self.data.pop(default_key_func(key, "worker-test", version), None)

def make_cache():
    return MemoryCache()
"""
ORACLE_BACKEND = """
from django.core.cache.backends.locmem import LocMemCache

def make_cache():
    return LocMemCache("fork-test", {"KEY_PREFIX": "worker-test", "TIMEOUT": None})
"""


def verify(work, options):
    assert django.get_version() == "5.2.15"
    source_path = ROOT / "core/cache/backends/base.py"
    source = source_path.read_text()
    key_func = next(n for n in ast.parse(source).body if getattr(n, "name", "") == "default_key_func")
    (work / "cache_backend.py").write_text(ast.get_source_segment(source, key_func) + "\n"
        + class_slice(source_path, "BaseCache", {"_missing_key", "incr_version"}) + NATIVE_BACKEND)
    (work / "oracle_backend.py").write_text(ORACLE_BACKEND)
    fixture = (FIXTURES / "django_fork_cache.py").read_text()
    entry = work / "main.py"
    entry.write_text(fixture)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from cache_backend", "from oracle_backend"))
    binary = work / "django-fork-cache"
    compile_native(entry, binary, options.baseline)
    paths = sorted(p.relative_to(ROOT).as_posix() for p in ROOT.rglob("*.py"))
    keys = [paths[i * (len(paths) - 1) // 499] for i in range(500)]
    assert len(set(keys)) == 500
    starts = ["default", *range(-7, 7)]
    deltas = (-20, -3, -1, 0, 1, 2, 3, 7, 10, 100)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp)', "trap 'rm -f \"$tmp\"' EXIT"]
    if options.save:
        options.save.mkdir(exist_ok=True, parents=True)
        shutil.copy2(binary, options.save / binary.name)
    controls = FIXTURES / "fork_controls.py"
    native = work / "fork-controls"
    compile_native(controls, native, options.baseline)
    reference = subprocess.run([sys.executable, controls], capture_output=True, check=True, timeout=20)
    observed = subprocess.run([native], capture_output=True, check=True, timeout=20)
    assert observed.stdout == reference.stdout
    for result in (observed, reference):
        assert b"ValueError: fork callback failed" in result.stderr
    if options.save:
        shutil.copy2(native, options.save / native.name)
        (options.save / "controls.expected").write_bytes(reference.stdout)
        replay.extend(['./fork-controls > "$tmp"', 'cmp "$tmp" controls.expected'])
    count = 0
    ledger = work / "results.gz"
    with ledger.open("wb") as raw, gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as out:
        out.write(b"case\tkey\tversion\tdelta\tmissing\tworker_result_old_new\n")
        for group, delta in enumerate(deltas):
            rows = [f"{key}\t{start}\t{delta}\t{missing}" for key, start, missing in product(keys, starts, (0, 1))]
            data = ("\n".join(rows) + "\n").encode()
            expected = subprocess.check_output([sys.executable, oracle], input=data, timeout=120)
            actual = subprocess.check_output([binary], input=data, timeout=120)
            for row, want, got in zip(rows * 2, expected.splitlines(), actual.splitlines(), strict=True):
                assert got == want, (row, got, want)
                count += 1
                out.write(f"{count}\t{row}\t".encode() + want + b"\n")
            assert actual == expected
            if options.save:
                (options.save / f"{group}.input").write_bytes(data)
                (options.save / f"{group}.expected").write_bytes(expected)
                replay.extend([f'./{binary.name} < {group}.input > "$tmp"', f'cmp "$tmp" {group}.expected'])
    assert count == 300_000
    if options.write_ledger:
        shutil.copyfile(ledger, LEDGER)
    else:
        with gzip.open(ledger) as actual, gzip.open(LEDGER) as expected:
            while chunk := actual.read(1024 * 1024):
                assert expected.read(len(chunk)) == chunk
            assert not expected.read(1)
    if options.save:
        (options.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print(f"{count:,} Django cache version operations matched CPython across parent and child processes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    with tempfile.TemporaryDirectory() as temp:
        verify(Path(temp), parser.parse_args())
