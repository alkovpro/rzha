import functools
import inspect
import json
import re
import sys


def original(n: int, suffix="yes"):
    """original documentation"""
    return (n, suffix)


original.label = "live"


@functools.wraps(original)
def wrapper(*args, **kwargs):
    return original(*args, **kwargs)


@functools.wraps(wrapper)
def outer(*args, **kwargs):
    return wrapper(*args, **kwargs)


print(
    (outer.__name__, outer.__doc__, outer.label, outer.__module__, outer.__qualname__)
)
print((outer.__wrapped__ is wrapper, wrapper.__wrapped__ is original))
print(
    (outer.__annotations__ is original.__annotations__, str(inspect.signature(outer)))
)
print(outer(n=5))
saved = functools.partial(original, 3, suffix="before")
saved.keywords["suffix"] = "after"
print((saved(), saved(suffix="override"), saved.func is original, saved.args))


def unchanged():
    return 19


functools.update_wrapper(unchanged, original, assigned=("__doc__",), updated=())
print((unchanged.__name__, unchanged.__doc__, unchanged(), hasattr(unchanged, "label")))
d = {True: "bool", 1: "same", ("x", 0): "one", ("x", 1): "two"}
print(list(d.items()))
print(({**d}.get(("x", 0)), dict(d)[1.0], d.pop(("x", 1))))
print(json.dumps({"edge": ["\x01\x7f\n🌍", '"\\', None, False, -9]}))
m = re.search(r"count=\s*(\d+)", "🌍count=no count=　٤２!")
print((m[0], m[1], m.span(), m.span(1), int(m[1])))
print(re.search(r"id=(\d+)", "id=Ⅷ") is None)
print(sys.stderr.write("native diagnostic · 🌍\n"))
sys.stderr.flush()

original.__annotations__["n"] = str
print(str(inspect.signature(wrapper)))
print(functools.partial(original) == functools.partial(original))
print(re.search(r"aa(\d+)", "aaa123")[1])
