"""Compare the stdlib's original TLS certificate date conversion with the target."""
import argparse
import calendar
import inspect
from pathlib import Path
import shutil
import ssl
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


ENTRY = """import sys
from binding import cert_time_to_seconds

def run():
    for text in sys.stdin.read().splitlines():
        try:
            print(cert_time_to_seconds(text))
        except ValueError as e:
            print(str(e))

run()
"""


def date_line(n):
    # The time and year together distinguish each input, including invalid dates.
    year = 1 + n // 60
    month = calendar.month_abbr[n % 12 + 1]
    day = 1 + (n // 7) % 31
    hour, minute, second = n // 11 % 24, n // 17 % 60, n % 60
    if n % 19 == 0:
        month = month.swapcase()
    if n % 23 == 0:
        second = 60 + n % 2
    return f"{month} {day:2d} {hour:02d}:{minute:02d}:{second:02d} {year:04d} GMT"


def run(work, options):
    (work / "binding.py").write_text(inspect.getsource(ssl.cert_time_to_seconds))
    (work / "datetime.py").write_text("from _datetime import date\n")
    (work / "calendar.py").write_text(
        "import datetime\n_EPOCH_ORD = datetime.date(1970, 1, 1).toordinal()\n"
        + inspect.getsource(calendar.timegm))
    entry = work / "main.py"
    entry.write_text(ENTRY)
    binary = work / "certificate-times"
    compile_native(entry, binary, options.baseline, optimized=True)
    controls = ["?", "XXX 01 00:00:00 2001 GMT", "Jan 01 00:00:00 0000 GMT",
                "Jan 00 00:00:00 2020 GMT", "Feb 31 23:59:61 2000 GMT",
                "Jan 01 00:00:00 1970 GMT!", "Feb 29 12:34:56 2024 GMT",
                "Jan １ 00:00:00 1980 GMT", "Jan 1٢ ０:5٩:0٨ ２０２４ gMt"]
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if options.save:
        options.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, options.save / binary.name)
    for group in range(-1, 10):
        rows = controls if group < 0 else [date_line(n) for n in range(group*30000, (group+1)*30000)]
        answers = []
        for row in rows:
            try:
                answers.append(str(ssl.cert_time_to_seconds(row)))
            except ValueError as err:
                answers.append(str(err))
        data = ("\n".join(rows)+"\n").encode()
        expected = ("\n".join(answers)+"\n").encode()
        actual = subprocess.check_output([binary], input=data)
        if actual != expected:
            for row, answer, result in zip(rows, answers, actual.decode().splitlines()):
                assert result == answer, (row, answer, result)
            raise AssertionError("unexpected number of answer lines")
        if options.save:
            (options.save / f"{group}.in").write_bytes(data)
            (options.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./certificate-times < {group}.in > "$out"', f'cmp -- {group}.out "$out"'])
    if options.save:
        (options.save / "replay.sh").write_text("\n".join(replay)+"\n")
    print(f"300,000 certificate times and {len(controls)} controls matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(tmp).resolve(), parser.parse_args())
