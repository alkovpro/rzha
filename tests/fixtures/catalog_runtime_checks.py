# The acceptance harness prepends the original MutableMapping marker and pop().
from inspect import signature
from struct import unpack


class Store(MutableMapping):
    __marker = object()

    def __init__(self):
        self.data = {}

    def __getitem__(self, key):
        return self.data[key]

    def __setitem__(self, key, value):
        self.data[key] = value

    def __delitem__(self, key):
        del self.data[key]

    def local_marker(self):
        return self.__marker


def pop_missing(s):
    try:
        item = s.pop("absent")
    except KeyError:
        return "KeyError"
    return item


s = Store()
s["x"] = 17
print(s.pop("x"))
print(s.pop("x", None))
print(pop_missing(s))
mark = MutableMapping._MutableMapping__marker
print(s.local_marker() is mark)
print(signature(s.pop).parameters["default"].default is mark)
MutableMapping._MutableMapping__marker = object()
print(s.pop("x") is mark)
MutableMapping._MutableMapping__marker = mark
print(pop_missing(s))


class Label:
    def __str__(self):
        return "label"

    def __repr__(self):
        return "Label()"


obj = Label()
print("%s/%r" % (obj, obj))
print("%(a(b)c)s / %(v)04d %%" % {"a(b)c": "🌍", "v": -3})
print("%(int)d" % {"int": -3.75})
print("empty" % {})
print("%s %(x)s" % {"x": "yes"})
print(unpack(">II", b"\0\0\0\x01\xff\xff\xff\xff"))
print(unpack("<2I", b"\x01\0\0\0\xff\xff\xff\xff"))
n = 17
n %= -5
print(n)


def missing_key():
    try:
        text = "%(x)s" % {}
    except KeyError:
        return "KeyError"
    return text


def too_few():
    try:
        text = "%(x)s %s" % {"x": 3}
    except TypeError:
        return "TypeError"
    return text


def bad_key():
    try:
        text = "%(x" % {"x": 3}
    except ValueError:
        return "ValueError"
    return text


print((missing_key(), too_few(), bad_key()))

label = "a"
print(label is label)
