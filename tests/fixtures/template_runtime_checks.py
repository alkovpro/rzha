import dotted.child
import re
from enum import Enum
from registry import lookup, register, unregister


def local_child():
    import dotted.child

    return dotted.child


print((local_child().__name__, dotted.child.value))


class Mode(Enum):
    A = 0
    AGAIN = 0
    B = 1


print((Mode.AGAIN.name, Mode(1).name, Mode["AGAIN"].value, isinstance(Mode.A, Enum)))
for pattern in (
    re.compile(r"(ab.*?xy|a.*?y)"),
    re.compile(r"(a|ab)"),
    re.compile(r"ab|cd"),
    re.compile(r"(\[.*?\])"),
):
    source = "abxyy[π]aba\nacycd"
    print(pattern.split(source))
    print(pattern.split(source, 1))
    print(pattern.split(source, -1))
    for m in pattern.finditer(source):
        print((m.span(), m[0]))


events = []


def lazy(xs):
    events.append("entered")
    for value in xs:
        events.append(value)
        yield value
        yield "after"
    events.append("done")


g = lazy([3, 5])
print(events)
print(next(g))
print(events)
print(next(g))
print(events)
print(list(g))
print(next(g, "end"))
print(events)


def convert(value):
    return (value, len(value))


def decline(name):
    events.append(name)
    return None


def custom(name):
    events.append("search-" + name)
    if name == "project_codec":
        return (convert, convert, None, None)


def find(name):
    try:
        entry = lookup(name)
    except LookupError:
        return "missing"
    return entry[0]("abc")


events.clear()
register(decline)
register(custom)
print(find(" Project--codec "))
print(find("PROJECT CODEC"))
unregister(decline)
print(find("project_codec"))
unregister(custom)
print(find("project_codec"))
print(events)


def invalid(name):
    return "invalid"


def rejected(name):
    try:
        value = lookup(name)
    except TypeError:
        return "invalid"
    return value


register(invalid)
print(rejected("unregistered_x"))
unregister(invalid)


def late(name):
    if name == "project_late":
        return (convert, convert, None, None)


def install_late(name):
    if name == "project_late":
        register(late)


register(install_late)
print(find("project-late"))
print(find("project-late"))
unregister(install_late)
unregister(late)
unregister(late)
