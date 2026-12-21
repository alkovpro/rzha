from posixpath import basename as _basename


def getmodulename(path):
    filename = _basename(path)
    for suffix in _module_suffixes:
        if filename.endswith(suffix):
            return filename[:-len(suffix)]
    return None


from posixpath import abspath, exists, normcase, realpath, splitext
import sys


def getfile(object):
    if ismodule(object):
        path = getattr(object, "__file__", None)
        if path:
            return path
        raise TypeError("built-in module")
    if isclass(object):
        module = getattr(object, "__module__", None)
        path = getattr(sys.modules.get(module), "__file__", None)
        if path:
            return path
        if module == "__main__":
            raise OSError("source code not available")
        raise TypeError("built-in class")
    return source_location(object)[0]


def _source_name(path):
    if path.endswith(".pyc"):
        return splitext(path)[0] + ".py"
    return path


def getmodule(object, _filename=None):
    if ismodule(object):
        return object
    if hasattr(object, "__module__"):
        return sys.modules.get(object.__module__)
    if _filename is None:
        try:
            _filename = getfile(object)
        except (TypeError, OSError):
            return None
    target = abspath(_filename)
    for module in list(sys.modules.values()):
        if ismodule(module):
            path = getattr(module, "__file__", None)
            if path:
                absolute = abspath(_source_name(path))
                if target == absolute or target == realpath(absolute):
                    return sys.modules.get(module.__name__)
    name = getattr(object, "__name__", None)
    if name is not None:
        for key in ["__main__", "builtins"]:
            module = sys.modules.get(key)
            if getattr(module, name, None) is object:
                return module
    return None


def getsourcefile(object):
    from linecache import _has_cached_source
    path = getfile(object)
    if path.endswith(tuple(_extension_suffixes)):
        return None
    source = _source_name(path)
    if exists(source) or _has_cached_source(source):
        return source
    module = getmodule(object, source)
    if getattr(module, "__loader__", None) is not None:
        return source
    if getattr(getattr(module, "__spec__", None), "loader", None) is not None:
        return source
    return None


def getabsfile(object, _filename=None):
    if _filename is None:
        _filename = getsourcefile(object) or getfile(object)
    return normcase(abspath(_filename))
