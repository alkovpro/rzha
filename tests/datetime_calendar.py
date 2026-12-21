"""Differential checks for the Linux 3.11 datetime dependency, through _build_struct_time."""
import argparse
import ast
import datetime
import random
import shutil
import subprocess
import sys
import sysconfig
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
compiler = root / "target/debug/rzha"
parser = argparse.ArgumentParser()
parser.add_argument("--source", type=Path,
                    default=Path(sysconfig.get_path("stdlib")) / "datetime.py")
parser.add_argument("--save", type=Path)
args = parser.parse_args()


def run_case(work, source, error=None):
    entry = work / "entry.py"
    entry.write_text(source)
    output = work / "out"
    subprocess.run([compiler, entry, output, "--python", sys.executable], check=True)
    binary = work / "native"
    subprocess.run(["rustc", output / "main.rs", "-o", binary], check=True)
    native = subprocess.run([binary], capture_output=True)
    python = subprocess.run([sys.executable, entry], capture_output=True)
    assert native.stdout == python.stdout, (native.stdout, python.stdout)
    if error is None:
        assert native.returncode == python.returncode == 0, (native.stderr, python.stderr)
    else:
        assert native.returncode == python.returncode == 1
        assert error in native.stderr and error in python.stderr, (native.stderr, python.stderr)
    return binary, python.stdout


with tempfile.TemporaryDirectory() as folder:
    work = Path(folder)
    cases = ["""
import math
import sys
import time
from operator import index
print(math.modf(-42.25))
print(math.modf(-2.0))
print(math.modf(9007199254740992))
print(math.modf(-0.75)[0] * (24.0 * 3600.0) + 2)
print(9007199254740993 > 9007199254740992.0)
print(sys.version_info)
print(sys.version_info.minor)
print(sys.version_info >= (3, 11))
print(index(True))
t = time.struct_time((2000, 2, 29, 12, 34, 56, 1, 60, 0))
print(t)
print(t.tm_yday)
print(t.tm_zone)
print(len(t))
print(t[1:3])
a = [1, 2]
alias = a
b = a[:]
for n in a:
    if n == 1:
        alias.append(3)
    print(n)
alias += [4]
print(a)
print(b)
del alias, b
def middle():
    print('evaluated once')
    return 3
print(1 < middle() < 5)
print(5 < middle() < middle())
"""]
    # Exercise both sides of the u64 fast paths, including product overflow.
    arithmetic = [
        "def arithmetic(x, y):",
        "    product = x * y",
        "    return product + x // y",
        "def rebound(x):",
        "    x = x * 2",
        "    return x // 3",
        "print(rebound(10))",
        "print(arithmetic(True, True))",
        "print(2.5 * 4)",
        "print('x' * 3)",
    ]
    for x, y in [(0, 3), (2**64 - 1, 1), (2**64 - 1, 2), (2**32, 2**32),
                 (2**64, 3), (7, 2**64), (-7, 3), (7, -3), (-7, -3)]:
        arithmetic.append(f"print(arithmetic({x}, {y}))")
        arithmetic.append(f"print(({x} * {y}, {x} // {y}))")
    run_case(work, "\n".join(arithmetic))
    # The simple function uses Rust bindings, but reassigning a parameter
    # still requires the regular locals table.
    rust = (work / "out/main.rs").read_text()
    assert 'locals.insert("product".into()' not in rust
    assert 'locals.insert("x".into()' in rust

    rng = random.Random(20)
    for _ in range(20):
        x = rng.randrange(-10**80, 10**80)
        y = rng.choice([-1, 1]) * rng.randrange(1, 10**30)
        cases.append(f"print(({x} * {y}, {x} // {y}, {x} % {y}, divmod({x}, {y}), {x} >> 31))")
    run_case(work, "\n".join(cases))
    for source, error in [
        ("x, y = (1,)\n", b"ValueError"),
        ("print(1 // 0)\n", b"ZeroDivisionError"),
        ("print(-1 // 0)\n", b"ZeroDivisionError"),
        ("assert 1 < 2 < 0, 'calendar assertion'\n", b"AssertionError: calendar assertion"),
    ]:
        run_case(work, source, error)

    text = args.source.read_text()
    calendar = next((n for n in ast.parse(text).body if isinstance(n, ast.FunctionDef)
                     and n.name == "_build_struct_time"), None)
    if calendar is None:
        if args.save:
            raise RuntimeError(f"Expected Linux calendar implementation in {args.source}")
        print("Core checks passed; calendar source slice runs in the Linux 3.11 build")
    else:
        # Preserve imports, initialization, function bodies and source order verbatim.
        (work / "calendar_slice.py").write_text("".join(text.splitlines(True)[:calendar.end_lineno]))
        lines = ["import calendar_slice as cal", "print(cal._DAYS_BEFORE_MONTH)"]
        ordinals = [1, 365, 366, 36524, 146097, 730179, datetime.date.max.toordinal()]
        ordinals += [rng.randint(1, datetime.date.max.toordinal()) for _ in range(32)]
        for ordinal in ordinals:
            date = datetime.date.fromordinal(ordinal)
            lines += [f"print(cal._ord2ymd({ordinal}))",
                      f"print(cal._ymd2ord({date.year}, {date.month}, {date.day}))"]
        lines.append("print(cal._build_struct_time(2000, 2, 29, 12, 34, 56, -1))")
        binary, expected = run_case(work, "\n".join(lines))
        if args.save:
            shutil.copy2(binary, args.save)
            Path(str(args.save) + ".expected").write_bytes(expected)
        print("Calendar initialization and 39 ordinal/date round trips matched CPython")
