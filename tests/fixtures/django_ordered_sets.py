import sys
from sys import intern
from ordered_set import OrderedSet


def run(data, mode):
    for row in data.splitlines():
        path, other = row.split("\t")
        prefix = path + "#"
        key = prefix + other
        equal = prefix + other
        stored = intern(key)
        assert key is not equal and stored is key and intern(equal) is key
        values = OrderedSet([other, equal, key])
        if mode == "overwrite":
            values.add(key)
        elif mode == "reinsert":
            values.remove(equal)
            values.add(key)
        elif mode == "discard":
            values.discard(key)
        elif mode == "missing":
            values.discard(path)
        elif mode == "move-first":
            values.remove(other)
            values.add(other)
        elif mode == "empty":
            values = OrderedSet()
            values.add(stored)
            values.add(other)
        keys = list(values.dict)
        print((keys, key in values, keys[0] is stored, keys[-1] is equal))


run(sys.stdin.read(), sys.argv[1])
