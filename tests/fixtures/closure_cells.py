from factory import (
    FrameType,
    TracebackType,
    _cell_factory,
    prepare_class,
    resolve_bases,
    saved,
)
from proxy import new_method_proxy

CellType = type(_cell_factory())


def outer(initial):
    value = initial

    def read():
        return value

    def change(step=1):
        nonlocal value
        value += step
        return value

    def clear():
        nonlocal value
        del value

    return read, change, clear


def middle(a):
    def make(b):
        def pair():
            return b, a

        return pair

    return make


def delayed():
    def get():
        return late

    late = "after def"
    return get


def independent():
    def inner():
        return 42

    return inner


def contains(s, key):
    return key in s


def checks():
    first = _cell_factory()
    second = _cell_factory()
    print((CellType, first.cell_contents, first is second))
    print((CellType(7).cell_contents, first == second))
    read, change, clear = outer(4)
    other, other_change, unused = outer(4)
    slot = read.__closure__[0]
    print((slot is change.__closure__[0], slot is other.__closure__[0]))
    print((change(), read(), other(), other_change(step=5)))
    slot.cell_contents = 12
    print((read(), change(2), slot.cell_contents))
    clear()
    try:
        print(slot.cell_contents)
    except ValueError:
        print("empty cell")
    try:
        read()
    except NameError:
        print("empty free variable")
    slot.cell_contents = 20
    print(read())
    pair = middle("first")("second")
    print(
        (pair(), pair.__closure__[0].cell_contents, pair.__closure__[1].cell_contents)
    )
    print((delayed()(), independent().__closure__, contains.__closure__))
    del slot.cell_contents
    try:
        print(slot.cell_contents)
    except ValueError:
        print("cell contents deleted")
    print((pair.__code__.co_freevars, pair.__code__.co_flags, change.__code__.co_flags))
    print((contains.__code__.co_name, contains.__code__.co_flags, pair.__globals__ is contains.__globals__))
    proxy = new_method_proxy(contains)
    print(
        (
            proxy.__name__,
            proxy.__qualname__,
            proxy._mask_wrapped,
            proxy.__closure__[0].cell_contents is contains,
        )
    )


checks()

obj = object()
init = object.__init__
to_text = obj.__str__
join = str.join
print((type(init), type(to_text), type(join)))
print((init(obj), to_text() == str(obj), join("/", ("a", "b"))))


def failing():
    raise ValueError("bad")


def check_trace():
    try:
        failing()
    except ValueError as exc:
        trace = exc.__traceback__
        tail = trace.tb_next
        print(
            (
                type(trace),
                type(trace.tb_frame),
                trace.tb_frame.f_code.co_name,
                trace.tb_lineno,
            )
        )
        print((tail.tb_frame.f_code.co_name, tail.tb_lineno, tail.tb_next))


check_trace()


class Base:
    def __init__(self, entries):
        self.entries = entries

    def __mro_entries__(self, bases):
        return self.entries


class Prepare:
    def __prepare__(self, name, bases, **kw):
        return {"name": name, "options": kw}


def class_checks():
    print((TracebackType, FrameType))
    try:
        saved()
    except NameError:
        print("deleted module alias")
    print(resolve_bases((Base((str, int)), str, Base(()), Base((int,)))))
    try:
        resolve_bases((Base(0),))
    except TypeError as exc:
        print(str(exc))
    options = {"metaclass": Prepare(), "extra": 3}
    print(prepare_class("Foo", (int,)))
    print(prepare_class("Bar", (), options)[1:])
    print("metaclass" in options)


class_checks()


def default_capture(start):
    def read(copied=start):
        return copied, start

    start += 1
    return read


print(default_capture(4)())
