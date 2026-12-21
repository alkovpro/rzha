"""Compare native calendar output with the build interpreter, including unchanged library functions."""
import argparse
import ast
import os
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

import django

parser = argparse.ArgumentParser()
parser.add_argument("--source", type=Path, default=Path(sysconfig.get_path("stdlib")) / "datetime.py")
parser.add_argument("--save", type=Path)
args = parser.parse_args()
compiler = Path(__file__).resolve().parents[1] / "target/debug/rzha"


def extract(path, names):
    source = path.read_text()
    parts = []
    for node in ast.parse(source).body:
        name = getattr(node, "name", None)
        if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name):
            name = node.targets[0].id
        if name in names:
            parts.append(ast.get_source_segment(source, node))
    return parts


helpers = extract(args.source, {"_wrap_strftime", "_is_ascii_digit", "_parse_hh_mm_ss_ff",
                                "_FRACTION_CORRECTION", "_parse_isoformat_time"})
django_funcs = extract(Path(django.__file__).parent / "utils/timezone.py", {"is_aware", "is_naive"})
assert len(django_funcs) == 2
if args.save:
    assert len(helpers) == 5
source = ["from _datetime import date, time, datetime, timedelta, timezone", "import time as _time",
          *django_funcs, *helpers,
          "def current():\n    return Policy.utc", "class Policy:\n    mode = 'UTC'",
          "Policy.utc = Policy.mode", "print(current())",
          "z = timezone(timedelta(hours=-3, microseconds=-1), 'A%B')",
          "d = datetime(2016,1,1,0,2,3,4500,tzinfo=z,fold=1)",
          "n = datetime(2020,2,29)", "print((is_aware(d), is_naive(d), is_aware(n), is_naive(n)))"]
expressions = ["d.year", "d.month", "d.day", "d.hour", "d.minute", "d.second", "d.microsecond",
               "time(2, tzinfo=timezone(timedelta(hours=2))) == time(0,tzinfo=timezone.utc)",
               "datetime(2020,1,1,fold=1) == datetime(2020,1,1)", "d.fold", "d.tzinfo", "d.date()", "d.time()", "d.timetz()", "d.utcoffset()",
               "d.dst()", "d.tzname()", "d.toordinal()", "d.weekday()", "d.isoweekday()",
               "d.timestamp()", "d.utctimetuple()[:]", "d.timetuple()[:]", "d.isoformat(' ')",
               "z.dst(None)", "z.utcoffset(None)", "timezone.utc.tzname(None)",
               "time(12,3).isoformat()", "date(1,1,1).toordinal()",
               "getattr(n,'fold')", "hasattr(n,'utcoffset')", "getattr(d.date(),'microsecond',42)"]
source.extend(f"print({expr})" for expr in expressions)
if len(helpers) == 5:
    for value in ["d", "n", "d.date()"]:
        for directive in "aAbBhYyCmdeHIMSpwujUWGgVFDxTXRcnt%fzZ":
            source.append(f"print(_wrap_strftime({value}, '%{directive}', {value}.timetuple()))")
    for value in ["12", "1234Z", "12:34:56.1", "12:34:56.1234567+02:30", "00:00-00:00:01.5"]:
        source.extend([f"parts = _parse_isoformat_time({value!r})", "print(parts[:4])", "print(parts[4])"])

with tempfile.TemporaryDirectory() as temp:
    work = Path(temp)
    entry, out, binary = work / "entry.py", work / "out", work / "program"
    entry.write_text("\n".join(source) + "\n")
    env = dict(os.environ, LC_ALL="C")
    expected = subprocess.check_output([sys.executable, entry], env=env)
    if subprocess.run([compiler, entry, out, "--python", sys.executable]).returncode:
        import json
        raise AssertionError(json.loads((out / "report.json").read_text())["compilation_errors"])
    subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
    run = subprocess.run([binary], env=env, capture_output=True)
    assert run.returncode == 0, (run.stdout, run.stderr)
    actual = run.stdout
    if actual != expected:
        import difflib
        raise AssertionError("\n".join(difflib.unified_diff(expected.decode().splitlines(), actual.decode().splitlines())))
    if args.save:
        shutil.copy2(binary, args.save)
        Path(str(args.save) + ".expected").write_bytes(expected)
