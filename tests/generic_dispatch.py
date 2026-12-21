"""Compare explicit generic function registrations with CPython."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    entry = work / "main.py"
    entry.write_text("""
from functools import singledispatch

@singledispatch
def describe(x, suffix="!"):
    return "other" + suffix

@describe.register(int)
def number(x, suffix="!"):
    return "number" + suffix

class Base:
    pass

class Child(Base):
    pass

@describe.register(Base)
def base(x, suffix="!"):
    return "base" + suffix

for obj in [True, 3, "hi", Child()]:
    print(describe(obj, suffix="?"))
print(describe.dispatch(bool) is number)
print(describe.registry[Base] is base)
print(describe.__name__)
print(describe.__wrapped__(1))

def add_pair(a, b):
    return a + b
for v in map(add_pair, [1, 2, 3], [4, 5]):
    print(v)
for line in filter(None, map(str.strip, ["  Django ", "", " \u2003", "5.2 "])):
    print(line)
print(str.rstrip("one...", "."))
for line in map('"{}"'.format, ["chapter", "a,b"]):
    print(line)
def positive(v):
    if v < 0:
        raise ValueError("negative")
    return v > 0
pending = filter(positive, [0, 2, -1, 3])
print(next(pending))
def advance(items):
    try:
        print(next(items))
    except ValueError as err:
        print(str(err))
advance(pending)
print(next(pending))

class Item:
    def __init__(self, path):
        self.path = path
    def __truediv__(self, name):
        return Item(self.path + "/" + name)
    def read(self):
        return self.path

def request(item):
    return (item / "hello").read()
print(request(Item("root")))
for n, d, expected in RATIOS:
    print(n / d == expected)

""")
    ratios = [(1, 3), (2**53 + 1, 2**53), (10**401 + 3, 10**400), (1, 2**1074), (1, 2**1075), (-7, 3)]
    entry.write_text(entry.read_text().replace("in RATIOS:", "in " + repr([(n, d, n / d) for n, d in ratios]) + ":"))
    binary = work / "generic-dispatch"
    compile_native(entry, binary, None)
    actual = subprocess.check_output([binary])
    expected = subprocess.check_output([sys.executable, entry])
    assert actual == expected, (actual, expected)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
