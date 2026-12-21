import sys
import _imp
from posixpath import abspath, basename, dirname, join, normcase, splitext
from importlib import _find_spec, import_module


def cache_from_source(path, *, optimization=None):
    if optimization is None:
        optimization = sys.flags.optimize or ""
    return cache_path(path, sys.implementation.cache_tag, str(optimization), sys.pycache_prefix)


def resolve_name(name, package):
    if not name.startswith("."):
        return name
    if not package:
        raise ImportError("no package specified for " + repr(name) + " (required for relative module names)")
    suffix = name.lstrip(".")
    level = len(name) - len(suffix)
    parts = package.rsplit(".", level - 1)
    if len(parts) < level:
        raise ImportError("attempted relative import beyond top-level package")
    return parts[0] + "." + suffix if suffix else parts[0]


def find_spec(name, package=None):
    fullname = resolve_name(name, package)
    if fullname in sys.modules:
        module = sys.modules[fullname]
        if module is None:
            return None
        try:
            spec = module.__spec__
        except AttributeError:
            raise ValueError(fullname + ".__spec__ is not set")
        if spec is None:
            raise ValueError(fullname + ".__spec__ is None")
        return spec
    path = None
    parent_name = fullname.rpartition(".")[0]
    if parent_name:
        parent = import_module(parent_name)
        try:
            path = parent.__path__
        except AttributeError:
            error = ModuleNotFoundError("__path__ attribute not found on " + repr(parent_name) + " while trying to find " + repr(fullname))
            error.name = fullname
            raise error
    return _find_spec(fullname, path)

def spec_from_loader(name, loader, *, origin=None, is_package=None):
    if origin is None:
        origin = getattr(loader, "_ORIGIN", None)
    located = not origin and hasattr(loader, "get_filename")
    if located:
        origin = "<unknown>"
        try:
            origin = loader.get_filename(name)
        except ImportError:
            pass
    if is_package is None and hasattr(loader, "is_package"):
        try:
            is_package = loader.is_package(name)
        except ImportError:
            pass
    locations = None
    if is_package:
        locations = [dirname(origin)] if located and origin else []
    return make_spec(name, loader, origin, located, locations)

class _FileLoader:
    def __init__(self, name, path):
        self.name = name
        self.path = path

    def get_filename(self, fullname):
        if fullname != self.name:
            raise ImportError("loader for " + self.name + " cannot handle " + fullname)
        return self.path

    def is_package(self, fullname):
        path = self.get_filename(fullname)
        return splitext(basename(path))[0] == "__init__" and fullname.rpartition(".")[2] != "__init__"

    def create_module(self, spec):
        info = file_info(self.name)
        if info is None or abspath(info[0]) != abspath(self.path):
            raise ImportError("file was not linked into the executable: " + self.path)
        return file_module(self.name)

    def exec_module(self, module):
        if module is not self.create_module(module.__spec__):
            raise ImportError("loader received a different module")
        run_file_module(module)


class SourceFileLoader(_FileLoader):
    pass


class SourcelessFileLoader(_FileLoader):
    pass


class ExtensionFileLoader(_FileLoader):
    def create_module(self, spec):
        return _imp.create_dynamic(spec)

    def exec_module(self, module):
        _imp.exec_dynamic(module)

    def is_package(self, fullname):
        filename = basename(self.path)
        for suffix in _extension_suffixes:
            if filename == "__init__" + suffix:
                return True
        return False


def spec_from_file_location(name, location=None, *, loader=None, **options):
    if location is None:
        location = "<unknown>"
        if hasattr(loader, "get_filename"):
            try:
                location = loader.get_filename(name)
            except ImportError:
                pass
    else:
        location = normcase(location)
        if not location.startswith("/"):
            try:
                location = join(abspath("."), location)
            except OSError:
                pass
    if loader is None:
        if location.endswith(".py"):
            loader = SourceFileLoader(name, location)
        elif location.endswith(".pyc"):
            loader = SourcelessFileLoader(name, location)
        elif location.endswith(tuple(_extension_suffixes)):
            loader = ExtensionFileLoader(name, location)
        else:
            return None
    locations = None
    if "submodule_search_locations" in options:
        locations = options.pop("submodule_search_locations")
    elif hasattr(loader, "is_package"):
        try:
            if loader.is_package(name):
                locations = []
        except ImportError:
            pass
    if options:
        raise TypeError("unexpected keyword argument")
    if locations == [] and location:
        locations.append(dirname(location))
    return make_spec(name, loader, location, True, locations)
