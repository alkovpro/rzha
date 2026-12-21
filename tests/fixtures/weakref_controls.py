from _weakref import ref, ReferenceType, getweakrefs, getweakrefcount, _remove_dead_weakref

class Receiver:
    pass

def check():
    obj = Receiver()
    r = ref(obj)
    seen = []
    def gone(wr):
        seen.append(wr() is None)
    second = ref(obj, gone)
    d = {"key": second}
    print((type(r), r is ref(obj), getweakrefcount(obj), getweakrefs(obj) == [r, second], r() is obj))
    print((second == r, isinstance(r, ReferenceType), second.__callback__ is gone))
    _remove_dead_weakref(d, "key")
    print(len(d))
    del obj
    print((seen, r(), second(), r == second, second.__callback__))
    _remove_dead_weakref(d, "key")
    print(len(d))
check()


def callbacks():
    items = []
    def oldest(w):
        items.append(("old", w() is None))
    def newest(w):
        items.append(("new", w() is None))
    obj = Receiver()
    old = ref(obj, oldest)
    new = ref(obj, newest)
    del obj
    print(items)
    # A callback on a temporary runs before the next tuple element is evaluated.
    print((ref(Receiver(), newest)() is None, len(items)))
    cached_target = Receiver()
    cached = ref(cached_target)
    refs = {cached}
    del cached_target
    print(cached in refs)
    try:
        refs.add(ref(Receiver()))
    except TypeError:
        print("first hash after death")

    def make_closure(value):
        def read():
            return value
        return read
    read = make_closure(7)
    wr = ref(read)
    print(wr()())
    del read
    print(wr())
    try:
        ref([])
    except TypeError:
        print("list rejected")
    print(getweakrefs(1))


callbacks()

from itertools import count
from weakref_sources import Finalizers, Updates, WeakSet


class Info:
    def __init__(self, order, active):
        self.index = order
        self.atexit = active


def selection():
    registry = Finalizers._registry
    registry["b"] = Info(3, True)
    registry["off"] = Info(0, False)
    registry["a"] = Info(1, True)
    registry["tie"] = Info(1, True)
    print(Finalizers._select_for_exit())
    f = "outer"
    print(([f for (f, [i, j]) in [("inner", (1, 2))] if i < j], f))
    try:
        print([i for (i, j) in [(1,)]])
    except ValueError:
        print("wrong unpacking arity")
    subscribers = WeakSet()
    subscriber = Receiver()
    subscribers.add(subscriber)
    subscribers.add(subscriber)
    print((subscribers.__contains__(subscriber), len(subscribers.data)))
    del subscriber
    print(len(subscribers.data))
    updates = Updates()
    updates.difference_update(1)
    updates.intersection_update(2)
    updates.symmetric_difference_update(3)
    sequence = count(start=-2, step=3)
    print((next(sequence), next(sequence), next(sequence)))
    sequence = count(0.5, 0.25)
    print((next(sequence), next(sequence)))


selection()


def record(tag, extra=""):
    print(tag + extra)


def register_exit(active):
    if active:
        import atexit
        atexit.register(record, "last", extra="!")
        atexit.register(record, "first")


register_exit(True)
