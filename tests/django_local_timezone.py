"""Compare compiled Django timezone formatting against installed Django and libc."""
import argparse
import calendar
import errno
import _signal
import gzip
import os
from datetime import date
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile

import django
from django_catalog_sites import FIXTURES, REPO, ROOT, class_slice, compile_native

LEDGER = REPO / "docs/django-local-timezone.tsv.gz"
NORTH = ",M3.2.0/2,M11.1.0/2"
SOUTH = ",M10.1.0/2,M4.1.0/3"
ZONES = ("UTC0", "JST-9", "NST3:30", "NPT-5:45", "HST10", "LINT-14",
         "EST5EDT" + NORTH, "CST6CDT" + NORTH, "NST3:30NDT" + NORTH,
         "AEST-10AEDT-11" + SOUTH, "LHST-10:30LHDT-11" + SOUTH, "NZST-12NZDT-13" + SOUTH)
ORACLE = """import sys
from datetime import datetime, timezone
from django.utils.dateformat import TimeFormat
for line in sys.stdin:
    dt = datetime.fromtimestamp(int(line), timezone.utc).astimezone()
    f = TimeFormat(dt)
    print((dt.isoformat(), f.T(), f.O(), f.Z()))
"""


def timestamps():
    # Include the second before, at and after every transition in the test rules.
    epochs = set()
    for year in range(2010, 2036):
        for month, nth, hour, west_offsets in (
            (3, 2, 2, (18000, 21600, 12600)), (11, 1, 2, (14400, 18000, 9000)),
            (10, 1, 2, (-36000, -37800, -43200)), (4, 1, 3, (-39600, -46800)),
        ):
            day = 1 + (6 - date(year, month, 1).weekday()) % 7 + 7 * (nth - 1)
            local = calendar.timegm((year, month, day, hour, 0, 0))
            epochs.update(local + west + second for west in west_offsets for second in (-1, 0, 1))
    start = calendar.timegm((2010, 1, 1, 0, 0, 0))
    step = 0
    while len(epochs) < 25_000:
        epochs.add(start + step * 32749)
        step += 1
    return sorted(epochs)


def verify(work, args):
    assert django.get_version() == "5.2.15"
    source = ROOT / "utils/dateformat.py"
    (work / "format_slice.py").write_text(class_slice(source, "TimeFormat", {"O", "T", "Z"}))
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_local_timezone.py", entry)
    binary = work / "django-local-timezone"
    compile_native(entry, binary, args.baseline)
    stamps = timestamps()
    data = "".join(f"{ts}\n" for ts in stamps).encode()
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp)', "trap 'rm -f \"$tmp\"' EXIT"]
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, args.save / binary.name)
        (args.save / "input").write_bytes(data)
    controls = work / "controls.py"
    source = (FIXTURES / "local_timezone_controls.py").read_text()
    # Exercise every integer export, including aliases absent from the reverse lookup.
    for module in (errno, _signal):
        for key, value in vars(module).items():
            if type(value) is int:
                source += f"assert {module.__name__}.{key} == {value}\n"
    source += f"assert valid_signals() == {set(_signal.valid_signals())!r}\n"
    controls.write_text(source)
    control_binary = work / "timezone-controls"
    compile_native(controls, control_binary, args.baseline)
    for zone in ("UTC0", "Europe/Dublin", "Australia/Lord_Howe", "Asia/Kathmandu",
                 "ABCDEFGHIJK0", "ABC0DEF0" + NORTH):
        env = dict(os.environ, TZ=zone)
        expected = subprocess.check_output([sys.executable, controls], env=env)
        assert subprocess.check_output([control_binary], env=env) == expected, zone
        if args.save and zone == "UTC0":
            shutil.copy2(control_binary, args.save / control_binary.name)
            (args.save / "controls.expected").write_bytes(expected)
            replay += ['TZ=UTC0 ./timezone-controls > "$tmp"', 'cmp "$tmp" controls.expected']
    ledger = bytearray(b"case\tTZ\tepoch\tDjango_result\n")
    for group, zone in enumerate(ZONES):
        env = dict(os.environ, TZ=zone)
        expected = subprocess.check_output([sys.executable, "-c", ORACLE], input=data, env=env)
        actual = subprocess.check_output([binary], input=data, env=env)
        if actual != expected:
            for ts, got, want in zip(stamps, actual.splitlines(), expected.splitlines(), strict=True):
                assert got == want, (zone, ts, got, want)
            raise AssertionError((zone, "output length or newline mismatch"))
        for i, (ts, row) in enumerate(zip(stamps, expected.splitlines(), strict=True), 1):
            ledger.extend(f"{group * len(stamps) + i}\t{zone}\t{ts}\t".encode() + row + b"\n")
        if args.save:
            (args.save / f"{group}.expected").write_bytes(expected)
            replay.append(f'TZ={shlex.quote(zone)} ./{binary.name} < input > "$tmp"')
            replay.append(f'cmp "$tmp" {group}.expected')
    assert len(ZONES) * len(stamps) == 300_000
    if args.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if args.save:
        (args.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django local timezone cases matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    with tempfile.TemporaryDirectory() as scratch:
        verify(Path(scratch).resolve(), parser.parse_args())
