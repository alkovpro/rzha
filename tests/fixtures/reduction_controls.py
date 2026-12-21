from reducer_slice import _reduce_ex, _reconstructor

try:
    from no_such_reduction_controls_package.core import OptionalType
except ImportError:
    OptionalType = None

if OptionalType is not None:
    print(OptionalType.copy)


class Plain:
    pass


class Child(Plain):
    pass


class Restored:
    def __setstate__(self, value):
        self.restored = value


def run():
    for cls in (object, int, list, dict, set, bytearray, Plain, Child):
        print((hasattr(cls, "__flags__"), bool(cls.__flags__ & (1 << 9))))
    print((False & True, True & True, (1 << 150) & -1, -5 & (1 << 140), -2 << 75))
    try:
        print(1 << -1)
    except ValueError:
        print("negative shift")
    obj = Child()
    print((obj.__getstate__(), object.__getstate__(obj), Child.__getstate__ is object.__getstate__))
    obj.name = "original"
    print(obj.__getstate__() is obj.__dict__)
    for proto in (0, 1):
        f, args, state = _reduce_ex(obj, proto)
        print((f is _reconstructor, args[0] is Child, args[1] is object, state is obj.__dict__))
    try:
        obj.__dict__["__slots__"] = ("x",)
        _reduce_ex(obj, 0)
    except TypeError as exc:
        print(str(exc))
    restored = Restored()
    print((hasattr(restored, "__setstate__"), hasattr(obj, "__setstate__")))
    restored.__setstate__({"key": 42})
    print(restored.restored)
    table = {list: list.copy, dict: dict.copy, set: set.copy, bytearray: bytearray.copy}
    nested = [1]
    for source in ([nested], {"key": nested}, {1}, bytearray(b"abc")):
        clone = table[type(source)](source)
        print((type(clone).__name__, clone == source, clone is source))
    clone = list.copy([nested])
    clone[0].append(2)
    print(nested)
    buf = bytearray([0, 1, 255])
    clone = bytearray.copy(buf)
    clone[-1] = 9
    print((list(buf), list(clone), buf == b"\x00\x01\xff", buf.copy() == buf))
    bound = buf.copy
    print((list(bound()), list(bytearray(3))))
    try:
        list.copy({})
    except TypeError:
        print("wrong receiver")
    print(OptionalType is None)


run()
