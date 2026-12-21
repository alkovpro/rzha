"""Compare native Django query log snapshots and capacity warnings with CPython."""
import argparse
import gzip
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

import django
from django_catalog_sites import FIXTURES, ROOT, REPO, class_slice, compile_native

LEDGER = REPO / "docs/django-query-deques.tsv.gz"
LIMITS = ("0", "2", "None")


def prepare(work):
    stdlib = Path(sysconfig.get_path("stdlib"))
    # Isolate the actual re-export. Linking the entire collections module is
    # exercised separately through the full import probe.
    export = next(line.strip() for line in (stdlib / "collections/__init__.py").read_text().splitlines()
                  if line.strip() == "from _collections import deque")
    (work / "deque_export.py").write_text(export + "\n")
    stack = class_slice(stdlib / "contextlib.py", "_BaseExitStack", {"__init__", "_push_exit_callback"})
    (work / "stack_slice.py").write_text("from deque_export import deque\n" + stack)
    base = ROOT / "db/backends/base/base.py"
    reader = class_slice(base, "BaseDatabaseWrapper", {"queries"})
    (work / "query_log.py").write_text(
        "import warning_recorder as warnings\n" + reader +
        "\nLogReader = BaseDatabaseWrapper\n"
        "def read_log(reader):\n"
        "    warnings.messages.clear()\n"
        "    rows = reader.queries()\n"
        "    return rows, list(warnings.messages)\n"
    )
    (work / "warning_recorder.py").write_text(
        "messages = []\n\ndef warn(message, stacklevel=1):\n    messages.append(message)\n"
    )
    (work / "query_reference.py").write_text(
        "from django.db.backends.base.base import BaseDatabaseWrapper\n"
        "import warnings\nclass LogReader: pass\n"
        "def read_log(reader):\n"
        "    with warnings.catch_warnings(record=True) as seen:\n"
        "        warnings.simplefilter('always')\n"
        "        rows = BaseDatabaseWrapper.queries.fget(reader)\n"
        "    return rows, [str(w.message) for w in seen]\n"
    )


def verify(work, options):
    assert django.get_version() == "5.2.15"
    prepare(work)
    save = options.save
    if save:
        save.mkdir(parents=True, exist_ok=True)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp)', """trap 'rm -f "$tmp"' EXIT"""]
    for name in ("deque_controls", "django_query_deques"):
        source = (FIXTURES / f"{name}.py").read_text()
        entry = work / f"{name}.py"
        entry.write_text(source)
        binary = work / name.replace("_", "-")
        compile_native(entry, binary, options.baseline)
        oracle = work / "oracle.py"
        oracle.write_text(source.replace("from deque_export import", "from collections import")
                          .replace("from stack_slice import", "from contextlib import")
                          .replace("from query_log import", "from query_reference import"))
        if save:
            shutil.copy2(binary, save / binary.name)
        if name == "deque_controls":
            wanted = subprocess.check_output([sys.executable, oracle])
            actual = subprocess.check_output([binary])
            assert wanted == actual, (wanted, actual)
            if save:
                (save / "controls.expected").write_bytes(wanted)
                replay.extend([f'./{binary.name} > "$tmp"', 'cmp "$tmp" controls.expected'])
    # Every sequence of five operations over the ten fixture operations occurs once per bound.
    rows = [f"{n:05d}" for n in range(100_000)]
    data = ("\n".join(rows) + "\n").encode()
    if save:
        (save / "input").write_bytes(data)
    ledger = bytearray(b"case\tmaxlen\toperations\tpopped_log_and_warnings\n")
    count = 0
    for limit in LIMITS:
        expected = subprocess.check_output([sys.executable, oracle, limit], input=data)
        actual = subprocess.check_output([binary, limit], input=data)
        for row, want, got in zip(rows, expected.splitlines(), actual.splitlines(), strict=True):
            assert want == got, (limit, row, want, got)
            count += 1
            ledger.extend(f"{count}\t{limit}\t{row}\t".encode() + want + b"\n")
        assert actual == expected
        if save:
            (save / f"{limit}.expected").write_bytes(expected)
            replay.extend([f'./{binary.name} {limit} < input > "$tmp"', f'cmp "$tmp" {limit}.expected'])
    assert count == 300_000
    if options.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if save:
        (save / "replay.sh").write_text("\n".join(replay) + "\n")
    print(f"{count:,} Django query logs, capacity warnings and popped entries matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as temp:
        verify(Path(temp), parser.parse_args())
