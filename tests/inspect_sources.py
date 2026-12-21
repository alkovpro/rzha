"""Compare pdb's source inspection operations to the target interpreter."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    (work / "sample.py").write_text("""#!/usr/bin/env python3
#
# Sample module
#   header

# Group docs
class Group:
    # Method docs
    #
    def text(self):
        return "Hi"
        # part of text()

def foo():
    return 4
""")
    entry = work / "main.py"
    entry.write_text("""
import sample
import sys
import inspect

for obj in [sample, sample.Group, sample.Group().text, sample.foo, sample.foo.__code__, sys._getframe()]:
    print(inspect.getabsfile(obj))
    print(inspect.getmodule(obj).__name__)
    print(repr(inspect.getcomments(obj)))
    print(inspect.isclass(object=obj))
    lines, first = inspect.findsource(obj)
    print((inspect.ismodule(obj), inspect.isframe(obj), first, lines[first]))
    print(inspect.getblock(lines[first:]))
print(inspect.getcomments(7))
class Documented:
    "Native doc test"
    value = 7

async def ordinary():
    return 7

async def numbers():
    value = await ordinary()
    yield value
    yield 9

def check_async():
    print((inspect.isasyncgenfunction(numbers), inspect.iscoroutinefunction(numbers),
           inspect.isasyncgenfunction(ordinary), inspect.isasyncgenfunction(check_async)))
    stream = numbers()
    for i in range(3):
        try:
            stream.__anext__().send(None)
        except (StopIteration, StopAsyncIteration) as error:
            if isinstance(error, StopIteration):
                print(error.value)
            else:
                print("done")

check_async()

def check_docs():
    try:
        raise ValueError("trace")
    except ValueError as error:
        for obj in [error, error.__traceback__, check_docs, check_docs.__code__]:
            print((inspect.istraceback(obj), inspect.iscode(obj)))
    docobj = Documented()
    print(object.__getattribute__(docobj, "__doc__"))
    print(object.__getattribute__(docobj, "value"))
    try:
        object.__getattribute__(docobj, "unknown")
    except AttributeError:
        print("no attribute")
check_docs()

class Directory:
    def __dir__(self):
        return ["z", "unassigned", "a", "a"]

    @property
    def a(self):
        return 3

    z = 5

class Formatter:
    def render(self, text):
        return text.upper()

class Presenter:
    formatter = Formatter()
    render = formatter.render

print(Presenter().render("bound"))

class Classified(Directory):
    @classmethod
    def build(cls):
        return cls()

    @staticmethod
    def parse():
        return 7

def only_int(value):
    return isinstance(value, int)

def test_members():
    print(inspect.getmembers(Directory(), only_int))
    print(inspect.getmembers(Documented, only_int))
    print(inspect.getmembers(sample, inspect.isclass)[0][0])
    print(inspect.getmro(Documented)[1] is object)
    for row in inspect.classify_class_attrs(Classified):
        if row[0] in ["a", "z", "build", "parse"]:
            name, kind, owner, obj = row
            print((name, kind, owner.__name__, type(row.object).__name__))

test_members()

class StaticBase:
    @property
    def prop(self):
        raise ValueError("property executed")

    @staticmethod
    def method():
        return 7

class StaticChild(StaticBase):
    def __getattr__(self, name):
        raise ValueError("dynamic lookup executed")

def check_static():
    c = StaticChild()
    c.label = 9
    print(inspect.getattr_static(c, "label"))
    for obj in [c, StaticChild]:
        for key in ["prop", "method"]:
            print(type(inspect.getattr_static(obj, key)).__name__)
        print(inspect.getattr_static(obj, "unknown", None))
    try:
        inspect.getattr_static(c, "unknown")
    except AttributeError as e:
        print(e.args)
    print(inspect.getattr_static(sample, "foo") is sample.foo)

check_static()

def capture(context):
    return inspect.stack(context=context)

def outer():
    for context in [0, 1, 3]:
        rows = capture(
            context
        )
        for row in rows:
            print((len(row), row[3], row.frame.f_code.co_name, row.function, row.lineno,
                   row.code_context, row.index, row.filename == __file__, tuple(row.positions)))

outer()

from functools import cmp_to_key

def descending(a, b):
    return b - a

def comparison_keys():
    factory = cmp_to_key(descending)
    a = factory(obj=3)
    b = factory(1)
    print((a.obj, a < b, a <= b, a > b, a >= b, a == b, a != b))
    b.obj = 3
    print((a == b, factory.obj))
    vals = [2, 1, 7, 1]
    vals.sort(key=factory)
    print(vals)
    try:
        a < 4
    except TypeError:
        print("wrapper required")

comparison_keys()
words = ["Zulu", "á", "A", "a"]
words.sort(key=str.lower)
print(words)

class Other:
    pass

class Both(Classified, Other):
    pass

def tree_names(tree):
    rows = []
    for row in tree:
        if isinstance(row, list):
            rows.append(tree_names(row))
        else:
            rows.append(row[0].__name__)
    return rows

for cls in [Directory, Classified, Other, Both, bool]:
    print([sub.__name__ for sub in cls.__subclasses__()])
print(bool in type.__subclasses__(int))
print([cls.__name__ for cls in type.__subclasses__(object) if cls.__module__ == "builtins"])
for unique in [True, False]:
    print(tree_names(inspect.getclasstree([Other, Both, Directory, Classified, Both], unique)))

class Getter:
    def __get__(self, instance, owner):
        return 3

class Deleter(Getter):
    def __delete__(self, instance):
        pass

class Slots:
    __slots__ = ("value",)

for obj in [Getter(), Deleter(), Slots.value, str.strip, int.__repr__, sample.foo, 1]:
    print((inspect.ismethoddescriptor(obj), inspect.isdatadescriptor(obj),
           inspect.isgetsetdescriptor(obj), inspect.ismemberdescriptor(obj)))

for obj in [print, [].append, str, sample.foo, sample.Group().text, sys.exit]:
    print((inspect.isbuiltin(obj), inspect.isroutine(obj)))
for obj in [str.strip, object().__str__, Getter(), 3]:
    print((inspect.ismethodwrapper(obj), inspect.isroutine(obj)))
for obj in [type, str, True, 7]:
    print(inspect.isclass(obj))
for src in ["@decorator(a,\\n b)\\ndef f(): pass\\nnext()\\n", "x = lambda a: (a +\\n 1)\\nnext()\\n", "def f():\\n    return 42\\n    # tail\\n\\n# out\\nnext()\\n"]:
    print(inspect.getblock(src.splitlines(True)))
""")
    import importlib.machinery
    paths = ["some/path/pkg.name" + suffix for suffix in importlib.machinery.all_suffixes()]
    paths += ["dir/.py", "file.py.backup", "", "dir.py/file", "test.PY"]
    entry.write_text(entry.read_text() + f"for path in {paths!r}:\n    print(inspect.getmodulename(path))\n")
    docs = ["", " ", "\n\n", "  one", "   first\n\t雪\n\t  x\n", "\n   a\n     \n  b\n ", "a\r\tfoo"]
    entry.write_text(entry.read_text() + f"for doc in {docs!r}:\n    print(repr(inspect.cleandoc(doc)))\n")
    binary = work / "inspect-sources"
    compile_native(entry, binary, None)
    reference = subprocess.check_output([sys.executable, entry])
    actual = subprocess.check_output([binary])
    assert actual == reference, (actual, reference)


if __name__ == "__main__" and sys.platform == "linux" and sys.version_info[:2] == (3, 11):
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
