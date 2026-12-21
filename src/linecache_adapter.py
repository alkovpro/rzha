_lines = {}


def clearcache():
    _lines.clear()


def checkcache(filename=None):
    names = list(_lines) if filename is None else [filename]
    for name in names:
        cached = _lines.get(name)
        if cached is not None:
            stamp, path, lines = cached
            if path is not None and source_stamp(path) != stamp:
                _lines.pop(name)


def getlines(filename, module_globals=None):
    cached = _lines.get(filename)
    if cached is not None:
        return cached[2]
    if not filename or (filename.startswith("<") and filename.endswith(">")):
        return []
    entry = read_source_entry(filename, False)
    if entry is None:
        if module_globals and "__name__" in module_globals:
            loader = module_globals.get("__loader__")
            if loader is None:
                spec = module_globals.get("__spec__")
                loader = getattr(spec, "loader", None)
            if loader is not None and hasattr(loader, "get_source"):
                try:
                    source = loader.get_source(module_globals["__name__"])
                except (ImportError, OSError):
                    pass
                else:
                    if source is None:
                        return []
                    entry = (None, None, [line + "\n" for line in source.splitlines()])
        if entry is None:
            entry = read_source_entry(filename, True)
    if entry is None:
        return []
    _lines[filename] = entry
    return entry[2]


def getline(filename, lineno, module_globals=None):
    lines = getlines(filename, module_globals)
    if 1 <= lineno <= len(lines):
        return lines[lineno - 1]
    return ""


def _has_cached_source(filename):
    return filename in _lines
