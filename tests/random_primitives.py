"""Compare random's numerical dependencies with target CPython, including libm bits."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    entry = work / "main.py"
    entry.write_text("""
from itertools import accumulate, filterfalse
from math import pi, e, tau, acos, cos, sin, log, sqrt, exp, isfinite, floor, ceil
from struct import pack
from _random import Random

def odd(n):
    return n % 2

def product(a, b):
    return a * b

def controls():
    print(list(filterfalse(odd, [1, 2, 3, 4])))
    print(list(filterfalse(None, [0, 1, False, 2])))
    print(list(accumulate([1, 2, 3])))
    print(list(accumulate([2, 3, 4], product, initial=5)))
    for x in [0.125, 0.25, 0.5, 1.0]:
        print(pack(">8d", log(x), log(x, 2), exp(x), sqrt(x), acos(x), cos(x), sin(x), tau))
        print((floor(-x), ceil(x), isfinite(x)))
    print(pack(">3d", pi, e, log(1 << 4096)))
    try:
        sqrt(-1)
    except ValueError as err:
        print(str(err))
    try:
        exp(1000)
    except OverflowError as err:
        print(str(err))

def generator_checks():
    from time import perf_counter
    from time import perf_counter_ns
    start = perf_counter_ns()
    middle = perf_counter()
    end = perf_counter_ns()
    print((0.0 <= middle <= perf_counter(), end >= start))
    for seed in [0, 1, True, -37, (1 << 513) + 12345]:
        gen = Random(seed)
        other = Random()
        saved = gen.getstate()
        print(saved)
        other.setstate(saved)
        for k in [0, 1, 31, 32, 33, 64, 193]:
            print((gen.getrandbits(k), other.getrandbits(k)))
        for i in range(630):
            print(pack(">d", gen.random()))
        gen.seed(seed)
        print(gen.getstate() == saved)
        try:
            gen.setstate(saved[:624] + (625,))
        except ValueError as err:
            print(str(err))
        print(gen.getstate() == saved)

controls()
generator_checks()
""")
    binary = work / "random-primitives"
    compile_native(entry, binary, None)
    expected = subprocess.check_output([sys.executable, entry])
    actual = subprocess.check_output([binary])
    assert actual == expected, (actual, expected)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
