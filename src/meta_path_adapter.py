class _LinkedSpec:
    def __init__(self, name, loader, origin, package_dir):
        self.name = name
        self.loader = loader
        self.origin = origin
        self.has_location = origin != "built-in" and origin != "linked"
        self.submodule_search_locations = None
        if package_dir is not None:
            self.submodule_search_locations = [package_dir]
        self.loader_state = None


    @property
    def parent(self):
        if self.submodule_search_locations is not None:
            return self.name
        return self.name.rpartition(".")[0]


def _make_spec(name, loader, origin, located, locations):
    spec = _LinkedSpec(name, loader, origin, None)
    spec.has_location = located
    spec.submodule_search_locations = locations
    return spec


class _LinkedLoader:
    def create_module(self, spec):
        return linked_module(spec.name)

    def exec_module(self, module):
        run_module(module)


_loader = _LinkedLoader()


def _static_spec(name):
    info = linked_info(name)
    return _LinkedSpec(name, _loader, info[0], info[1])


class _LinkedDirectory:
    def __init__(self, directory):
        self.directory = directory

    def find_spec(self, fullname, target=None):
        info = linked_info(fullname)
        if info is None or info[2] != self.directory:
            return None
        return _LinkedSpec(fullname, _loader, info[0], info[1])


def _path_hook(directory):
    if linked_directory(directory):
        return _LinkedDirectory(directory)
    raise ImportError("no linked modules in this directory")


path = search_path()
path_importer_cache = {}
path_hooks = [_path_hook]


class _LinkedFinder:
    def find_spec(self, fullname, path=None, target=None):
        info = linked_info(fullname)
        if info is not None and info[2] is None:
            return _LinkedSpec(fullname, _loader, info[0], info[1])
        entries = path if path is not None else _search_entries()
        for entry in entries:
            if not isinstance(entry, str):
                continue
            if entry not in path_importer_cache:
                finder = None
                for hook in path_hooks:
                    accepted = True
                    try:
                        finder = hook(entry)
                    except ImportError:
                        accepted = False
                    if accepted:
                        break
                path_importer_cache[entry] = finder
            finder = path_importer_cache[entry]
            if finder is not None:
                spec = finder.find_spec(fullname, target)
                if spec is not None:
                    return spec
        return None


def _search_entries():
    return path


meta_path = [_LinkedFinder()]
