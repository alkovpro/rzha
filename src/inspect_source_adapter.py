def findsource(object):
    import linecache
    file, lineno = source_location(object)
    linecache.checkcache(file)
    lines = linecache.getlines(file)
    if not lines:
        raise OSError("could not get source code")
    if lineno >= len(lines):
        raise OSError("lineno is out of bounds")
    return lines, lineno


def isclass(object):
    return isinstance(object, type)


_builtin_function_type = type(print)


def isbuiltin(object):
    return isinstance(object, _builtin_function_type)


def ismethoddescriptor(object):
    if isclass(object) or ismethod(object) or isfunction(object):
        return False
    tp = type(object)
    if tp in (_method_descriptor_type, _wrapper_descriptor_type, _classmethod_descriptor_type):
        return True
    return hasattr(tp, "__get__") and not hasattr(tp, "__set__") and (
        not _exclude_delete or not hasattr(tp, "__delete__"))


def isdatadescriptor(object):
    if isclass(object) or ismethod(object) or isfunction(object):
        return False
    tp = type(object)
    if tp in (_getset_descriptor_type, _member_descriptor_type, _property_type):
        return True
    return hasattr(tp, "__set__") or hasattr(tp, "__delete__")


def isgetsetdescriptor(object):
    return isinstance(object, _getset_descriptor_type)


def ismemberdescriptor(object):
    return isinstance(object, _member_descriptor_type)


def cleandoc(doc):
    try:
        lines = doc.expandtabs().split("\n")
    except UnicodeError:
        return None
    margin = None
    for line in lines[1:]:
        content = line.lstrip()
        if content:
            indent = len(line) - len(content)
            if margin is None or indent < margin:
                margin = indent
    lines[0] = lines[0].lstrip()
    if margin is not None:
        for i in range(1, len(lines)):
            lines[i] = lines[i][margin:]
    start = 0
    end = len(lines)
    while start < end and not lines[start]:
        start += 1
    while end > start and not lines[end - 1]:
        end -= 1
    return "\n".join(lines[start:end])


def _indent_size(line):
    expanded = line.expandtabs()
    return len(expanded) - len(expanded.lstrip())


def getcomments(object):
    try:
        lines, line = findsource(object)
    except (OSError, TypeError):
        return None
    if ismodule(object):
        start = 0
        if lines and lines[0][:2] == "#!":
            start = 1
        while start < len(lines) and lines[start].strip() in ("", "#"):
            start += 1
        end = start
        while end < len(lines) and lines[end][:1] == "#":
            end += 1
        if start == end:
            return None
        comments = []
        for i in range(start, end):
            comments.append(lines[i].expandtabs())
        return "".join(comments)
    if line == 0:
        return None
    indent = _indent_size(lines[line])
    start = line
    while start > 0:
        previous = lines[start - 1]
        if previous.lstrip()[:1] != "#" or _indent_size(previous) != indent:
            break
        start -= 1
    if start == line:
        return None
    end = line
    while start < end and lines[start].strip() == "#":
        start += 1
    while end > start and lines[end - 1].strip() == "#":
        end -= 1
    comments = []
    for i in range(start, end):
        comments.append(lines[i].expandtabs().lstrip())
    return "".join(comments)


def _isroutine(object):
    return isbuiltin(object) or isfunction(object) or ismethod(object) or ismethoddescriptor(object)


def istraceback(object):
    return isinstance(object, _traceback_type)


def iscode(object):
    return isinstance(object, _code_type)


def getmro(cls):
    return cls.__mro__


def getmembers(object, predicate=None):
    return collect_members(object, predicate)


def classify_class_attrs(cls):
    return classify_members(cls, isroutine)


def _class_order_key(cls):
    return cls.__module__, cls.__name__


def walktree(classes, children, parent):
    result = []
    classes.sort(key=_class_order_key)
    for cls in classes:
        result.append((cls, cls.__bases__))
        if cls in children:
            result.append(walktree(children[cls], children, cls))
    return result


def getclasstree(classes, unique=False):
    children = {}
    roots = []
    for cls in classes:
        if cls.__bases__:
            for base in cls.__bases__:
                if base not in children:
                    children[base] = []
                if cls not in children[base]:
                    children[base].append(cls)
                if unique and base in classes:
                    break
        elif cls not in roots:
            roots.append(cls)
    for base in children:
        if base not in classes:
            roots.append(base)
    return walktree(roots, children, None)


def getouterframes(frame, context=1):
    import linecache
    result = []
    while frame:
        filename = getsourcefile(frame) or getfile(frame)
        lineno = frame.f_lineno
        lines = None
        index = None
        if context > 0:
            linecache.checkcache(filename)
            source = linecache.getlines(filename)
            if source:
                start = max(0, min(lineno - 1 - context // 2, len(source) - context))
                lines = source[start:start + context]
                index = lineno - 1 - start
        result.append(frame_info(frame, filename, lines, index))
        frame = frame.f_back
    return result


def stack(context=1):
    return getouterframes(caller_frame(1), context)
