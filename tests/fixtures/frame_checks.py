import sys

marker = 11


def inner():
    f = sys._getframe()
    print((f is sys._getframe(-2), f.f_back is sys._getframe(1)))
    print((f.f_code.co_filename == __file__, f.f_code.co_name, f.f_lineno))
    return sys._getframe(1)


def enclosing(arg):
    frame = inner()
    print((frame is sys._getframe(), frame.f_locals["arg"], frame.f_globals["marker"]))
    frame.f_globals["marker"] = 17
    return frame


returned = enclosing(42)
print((marker, returned.f_lineno, returned.f_code.co_name))
print(sys._getframe().f_back is None)


def deep():
    try:
        f = sys._getframe(100)
    except ValueError:
        return "too deep"
    return f.f_code.co_name


print(deep())


def calling_line():
    return sys._getframe(1).f_lineno


def multiline():
    return (
        calling_line()
    )


def stack_rows(rows):
    if rows:
        import linecache, traceback
        return traceback.format_list(rows)
    return []


class SourceLoader:
    def get_source(self, name):
        return name + "\n  pass"


def virtual_source():
    import linecache
    filename = "django_frame_test_virtual_source.py"
    lines = linecache.getlines(filename, {"__name__": "virtual_source", "__loader__": SourceLoader()})
    print((lines, lines is linecache.getlines(filename), linecache.getline(filename, 2)))
    rows = [(filename, 2, "caller", None)]
    print(stack_rows(rows + rows + rows + rows))
    linecache.clearcache()
    print(linecache.getlines(filename))


print(multiline())
virtual_source()
print(sys.__dict__["argv"] is sys.argv)
print(sys.warnoptions)
print(sys.__dict__["warnoptions"] is sys.warnoptions)

import frame_exports
from frame_exports import builtin_str, str

print((str(23), builtin_str(23)))
print((builtin_str(), builtin_str(b"abc", "utf-8"), builtin_str(object=17)))


def optional_locale():
    try:
        import _locale
        return _locale._getdefaultlocale()
    except (ImportError, AttributeError) as e:
        return (type(e).__name__, str(e), _locale.LC_ALL)


print(optional_locale())
print(sys.builtin_module_names)


def exports(module):
    try:
        return list(module.__all__)
    except AttributeError:
        return None


print((exports(frame_exports), exports(sys)))
