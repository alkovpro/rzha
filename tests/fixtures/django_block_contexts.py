import sys
from blocks import BlockContext
from _collections import defaultdict


def factory():
    return 19


def controls():
    d = defaultdict(factory, saved=4)
    print((type(d).__name__, isinstance(d, dict), d.get("other"), d["saved"], d["other"]))
    copied = d.copy()
    d.default_factory = int
    print((copied.default_factory is factory, copied["copy"], d["counter"], len(copied), len(d)))
    d.default_factory = None
    try:
        print(d["absent"])
    except KeyError:
        print("missing")
    try:
        defaultdict(42)
    except TypeError:
        print("bad factory")


def run(text):
    for row in text.splitlines():
        n = int(row)
        ctx = BlockContext()
        a = n % 5
        b = n % 7
        ctx.add_blocks({a: n})
        ctx.add_blocks({b: n + 1})
        ctx.push(a, -n)
        print((ctx.get_block(b), ctx.pop(a), ctx.pop(b), ctx.pop(a), ctx.get_block(a)))


controls()
run(sys.stdin.read())
