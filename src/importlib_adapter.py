import sys


def import_module(name, package=None):
    return load_linked(name, package)


def _find_spec(name, path):
    finders = sys.meta_path
    if finders is None:
        raise ImportError("sys.meta_path is None, Python is likely shutting down")
    for finder in finders:
        spec = finder.find_spec(name, path, None)
        if spec is not None:
            return spec
    return None


def _find_and_load(name, path):
    spec = _find_spec(name, path)
    if spec is None:
        error = ModuleNotFoundError("No module named '" + name + "'")
        error.name = name
        raise error
    loader = spec.loader
    module = None
    if loader is not None:
        module = loader.create_module(spec)
    if module is None:
        module = new_module(name)
    module.__spec__ = spec
    module.__loader__ = loader
    locations = spec.submodule_search_locations
    if locations is None:
        module.__package__ = name.rpartition(".")[0]
    else:
        module.__package__ = name
        module.__path__ = locations
    if spec.has_location:
        module.__file__ = spec.origin
    sys.modules[name] = module
    try:
        if loader is not None:
            loader.exec_module(module)
        elif locations is None:
            raise ImportError("missing loader")
    except BaseException:
        sys.modules.pop(name, None)
        raise
    return sys.modules[name]


def _import_root(name):
    import_module(name)
    return import_module(name.partition(".")[0])


def _import_from(name, field):
    module = import_module(name)
    try:
        return getattr(module, field)
    except AttributeError:
        pass
    child = name + "." + field
    if hasattr(module, "__path__"):
        try:
            return import_module(child)
        except ModuleNotFoundError as error:
            if error.name != child:
                raise
    if child in sys.modules and sys.modules[child] is not None:
        return sys.modules[child]
    error = ImportError("cannot import name '" + field + "' from '" + name + "'")
    error.name = name
    raise error
