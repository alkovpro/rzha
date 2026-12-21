def extension_suffixes():
    return list(_suffixes)


def _frozen_module_names():
    return list(_frozen)


def is_builtin(name, /):
    if not isinstance(name, str):
        raise TypeError("is_builtin() argument must be str")
    return _builtins.get(name, 0)


def is_frozen(name, /):
    if not isinstance(name, str):
        raise TypeError("is_frozen() argument must be str")
    return name in _available


def create_builtin(spec, /):
    return create(spec.name, _errno_doc)


def exec_builtin(mod, /):
    return execute(mod, _errno_constants, _errno_codes)


def get_frozen_object(name, data=None, /):
    if not isinstance(name, str):
        raise TypeError("get_frozen_object() argument 1 must be str, not " + type(name).__name__)
    if data is not None:
        raise NotImplementedError("execution of supplied marshalled code is unsupported")
    if name not in _available:
        raise ImportError("No such frozen object named " + repr(name))
    return frozen_code(name)


def create_dynamic(spec, file=None, /):
    return create_extension(spec.name, spec.origin, file)


def exec_dynamic(mod, /):
    return exec_extension(mod)
