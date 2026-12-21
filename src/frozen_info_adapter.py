
def find_frozen(name, /, *, withdata=False):
    if not isinstance(name, str):
        raise TypeError("find_frozen() argument 1 must be str, not " + type(name).__name__)
    info = _frozen_info.get(name)
    if info is None:
        return None
    if withdata:
        raise NotImplementedError("retrieving marshalled frozen bytecode is unsupported")
    return info


def is_frozen_package(name, /):
    if not isinstance(name, str):
        raise TypeError("is_frozen_package() argument must be str, not " + type(name).__name__)
    info = _frozen_info.get(name)
    if info is None:
        raise ImportError("No such frozen object named " + repr(name))
    return info[1]
