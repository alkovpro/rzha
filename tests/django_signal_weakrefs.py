"""Compare Django signal receiver cleanup with the native executable."""
import argparse
import gzip
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

import django
from django_catalog_sites import FIXTURES, REPO, ROOT, class_slice, compile_native

LEDGER = REPO / "docs/django-signal-weakrefs.tsv.gz"


def inputs():
    # Spread the sample over all 3**12 receiver vectors. Each vector is
    # run once with cleanup pending and once with the fast path selected.
    for i in range(150_000):
        number = i * (3**12 - 1) // 149_999
        states = []
        for _ in range(12):
            number, digit = divmod(number, 3)
            states.append("swd"[digit])
        for flag in ("0", "1"):
            yield flag + "\t" + "".join(states)


def check(args, work):
    assert django.get_version() == "5.2.15"
    stdlib = Path(sysconfig.get_path("stdlib"))
    (work / "dispatcher_slice.py").write_text(
        "import _weakref as weakref\n"
        + class_slice(ROOT / "dispatch/dispatcher.py", "Signal", {"_clear_dead_receivers"})
    )
    wrappers = class_slice(stdlib / "_weakrefset.py", "WeakSet", {
        "difference_update", "intersection_update", "symmetric_difference_update"
    })
    (work / "weakref_sources.py").write_text(
        class_slice(stdlib / "weakref.py", "finalize", {"_select_for_exit"}).replace(
            "class finalize:", "class Finalizers:\n    _registry = {}\n    @classmethod"
        )
        + "from _weakref import ref\n"
        + class_slice(stdlib / "_weakrefset.py", "WeakSet", {"__init__", "add", "__contains__"})
        + wrappers.replace("class WeakSet:", "class Updates:")
        + '    def __isub__(self, item):\n        print(("difference", item))\n'
        + '    def __iand__(self, item):\n        print(("intersection", item))\n'
        + '    def __ixor__(self, item):\n        print(("symmetric difference", item))\n'
    )
    checks = work / "checks.py"
    shutil.copyfile(FIXTURES / "weakref_controls.py", checks)
    controls = work / "weakref-checks"
    compile_native(checks, controls, args.baseline)
    expected_controls = subprocess.check_output([sys.executable, checks])
    actual_controls = subprocess.check_output([controls])
    assert actual_controls == expected_controls, (actual_controls, expected_controls)

    entry = work / "main.py"
    source = (FIXTURES / "django_signal_weakrefs.py").read_text()
    entry.write_text(source)
    binary = work / "django-signal-weakrefs"
    compile_native(entry, binary, args.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(source.replace("from dispatcher_slice import Signal", "from django.dispatch import Signal"))
    rows = list(inputs())
    assert len(rows) == len(set(rows)) == 300_000
    data = ("\n".join(rows) + "\n").encode()
    expected = subprocess.check_output([sys.executable, oracle], input=data)
    actual = subprocess.check_output([binary], input=data)
    results = expected.decode().splitlines()
    assert len(results) == len(rows)
    if actual != expected:
        for row, got, want in zip(rows, actual.decode().splitlines(), results):
            assert got == want, (row, got, want)
        raise AssertionError("output length differs")
    ledger = ("case\tcleanup_pending\treceivers\t(surviving_indices, pending_after)\n"
              + "".join(f"{i}\t{row}\t{result}\n" for i, (row, result) in enumerate(zip(rows, results), 1))).encode()
    if args.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        for path in (binary, controls):
            shutil.copy2(path, args.save / path.name)
        for name, content in (("input", data), ("expected", expected), ("controls.expected", expected_controls)):
            (args.save / name).write_bytes(content)
        (args.save / "replay.sh").write_text(
            'set -eu\ncd "$(dirname "$0")"\nactual=$(mktemp)\n'
            'trap \'rm -f "$actual"\' EXIT\n./weakref-checks > "$actual"\ncmp controls.expected "$actual"\n'
            './django-signal-weakrefs < input > "$actual"\ncmp expected "$actual"\n'
        )
    print("300,000 signal receiver cleanup cases and weakref controls matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(parser.parse_args(), Path(scratch))
