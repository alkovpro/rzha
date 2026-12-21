import gc
from _weakref import ref
class Node:
    pass

def controls():
    gc.collect()
    print(gc.isenabled())
    gc.disable()
    a = Node()
    b = Node()
    a.peer = b
    b.peer = a
    w = ref(a)
    del a
    gc.collect()
    print(w() is b.peer)
    del b
    print(w() is not None)
    print(gc.collect() >= 2)
    print(w() is None)
    print(gc.isenabled())
    gc.enable()
    print(gc.isenabled())

controls()

import sys
from target_sources import finalize, pickle_union, _reconstructor
from functools import reduce
from operator import or_


def make_survivor():
    obj = Node()
    obj.peer = obj
    return ref(obj)


def automatic():
    gc.collect()
    gc.disable()
    delayed = make_survivor()
    hold = [Node() for i in range(1000)]
    print(delayed() is not None)
    gc.enable()
    more = [Node() for i in range(2000)]
    print(delayed() is None)


automatic()


def current():
    return sys.exc_info()


def nesting():
    print(current())
    try:
        raise ValueError("outside")
    except ValueError as outer:
        kind, obj, tb = current()
        print((kind, obj is outer, tb is outer.__traceback__))
        try:
            raise TypeError("inside")
        except TypeError as inner:
            print(current()[1] is inner)
        print(current()[1] is outer)
    print(current())


nesting()


class Info:
    def __init__(self, index):
        self.index = index
        self.atexit = True


class Task:
    def __init__(self, label):
        self.label = label

    def __call__(self):
        registry = finalize._registry
        del registry[self]
        print((self.label, gc.isenabled()))
        if self.label == "error":
            raise ValueError("finalizer failed")


def shutdown():
    registry = finalize._registry
    registry[Task("first")] = Info(1)
    registry[Task("error")] = Info(2)
    finalize._exitfunc()
    print((finalize._shutdown, gc.isenabled(), len(registry)))
    gc.disable()
    registry[Task("disabled")] = Info(3)
    finalize._exitfunc()
    print(gc.isenabled())
    gc.enable()


shutdown()


def check_union():
    value = int | str | None | int
    rebuild, args = pickle_union(value)
    print((str(value), value.__args__, rebuild(*args) == value))
    print((isinstance(1, value), isinstance([], value), int | int is int))
    print(reduce(or_, [2, 4], 1))
    try:
        reduce(or_, [])
    except TypeError:
        print("empty fold")


check_union()


class NeedsInit:
    def __init__(self, required):
        self.field = required


def allocation():
    instance = _reconstructor(NeedsInit, object, None)
    print((type(instance) is NeedsInit, hasattr(instance, "field")))
    print((int.__new__(int, "24"), int.__new__.__self__ is int))


allocation()
