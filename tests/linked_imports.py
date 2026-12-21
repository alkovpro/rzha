"""Check lazy module initialization, registry lookups and target import metadata."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    package = work / "sample"
    package.mkdir()
    (package / "__init__.py").write_text('print("initializing package")\n')
    (package / "item.py").write_text('print("initializing item")\nmarker = 42\n')
    (work / "branch.py").write_text('print("initializing branch")\nmarker = 7\n')
    (package / "broken.py").write_text('raise ImportError("package failed")\n')
    (work / "guard_provider.py").write_text("present = 7\n")
    (work / "publish.py").write_text('value = 8\nglobals().update({"Published": value})\n')
    (package / "context.py").write_text("from . import process\nfrom . import item\n")
    (package / "process.py").write_text("def lookup():\n    from sample.connection import read\n    return read()\n")
    (package / "connection.py").write_text("from sample.context import item\ndef read():\n    return item.marker\n")
    (work / "try_values.py").write_text("def pick(ok):\n    if not ok:\n        raise ValueError()\n    return 41\ntry:\n    success = pick(True)\nexcept ValueError:\n    success = None\ntry:\n    missing = pick(False)\nexcept ValueError:\n    missing = 19\n")
    (work / "fn_provider.py").write_text("def use():\n    from fn_consumer import captured\n    return captured()\ndef published():\n    return 71\n")
    (work / "fn_consumer.py").write_text("from fn_provider import published as captured\n")
    (work / "late_a.py").write_text("class Choice:\n    def get(self):\n        return 42\nimport late_b\ndef read_later():\n    return 3\nanswer = 42\nchoice = Choice()\n")
    (work / "late_b.py").write_text("import late_a\nearly = hasattr(late_a, 'read_later')\ndef answer():\n    return (early, late_a.read_later(), late_a.choice.get() if late_a.answer else 0)\n")
    (package / "catalog.py").write_text("def handler():\n    from sample.plugin import registered\n    return registered\nclass Message:\n    pass\n")
    (package / "plugin.py").write_text("import sample.catalog\nregistered = sample.catalog.Message\n")
    (work / "entry_reader.py").write_text("""
import __main__ as script
print(script.early)
def read():
    import __main__
    import sys
    return (__main__ is sys.modules["__main__"], __main__.__name__, __main__.late)
""")
    (work / "runner_provider.py").write_text('__all__ = ("Runner",)\nclass Runner:\n    pass\n')
    (work / "runner_api.py").write_text("import runner_provider\nimport runner_consumer\nfrom runner_provider import *\n")
    (work / "runner_consumer.py").write_text("""
import runner_api
def lookup():
    try:
        return runner_api.Runner
    except AttributeError:
        return None
print(lookup() is None)
""")
    facade = work / "facade"
    facade.mkdir()
    (facade / "__init__.py").write_text("from .main import main\n")
    (facade / "main.py").write_text("class Entry:\n    pass\nmain = Entry\n")
    lazy = work / "lazy"
    lazy.mkdir()
    (lazy / "__init__.py").write_text('print("initializing lazy")\n')
    (lazy / "child.py").write_text('print("initializing lazy.child")\nvalue = 17\n')
    entry = work / "main.py"
    entry.write_text("""
import fn_provider
import try_values
print(try_values.success, try_values.missing)
import runner_api
import runner_consumer
import runner_provider
print(runner_consumer.lookup() is runner_provider.Runner)
def nested_package(enabled):
    if enabled:
        try:
            import lazy.child
            import lazy.child as specific
        except ImportError:
            return "missing"
        return (lazy.__name__, lazy.child is specific, specific.value)

print(nested_package(False))
print(nested_package(True))
print(nested_package(True))
early = 3
import entry_reader
late = 5
print(entry_reader.read())
import sample.catalog
print(sample.catalog.handler() is sample.catalog.Message)
try:
    import sample.broken as optional
except ImportError as exc:
    if exc.name is not None:
        raise
    optional = None
print(optional)
import late_a
import late_b
print(late_b.answer())
import _imp
from inspect import CO_GENERATOR, CO_COROUTINE, CO_ASYNC_GENERATOR
print(CO_GENERATOR | CO_COROUTINE | CO_ASYNC_GENERATOR)
import atexit
import sys
import io


class TextSource(io.TextIOBase):
    pass


def check_text_streams():
    stream = TextSource()
    for obj in [stream, io.StringIO(), sys.stdout, sys.stdout.buffer, io.BytesIO()]:
        print((isinstance(obj, io.IOBase), isinstance(obj, io.TextIOBase)))
    print((issubclass(io.StringIO, io.TextIOBase), stream.encoding, stream.errors, stream.newlines))
    try:
        stream.read()
    except OSError as err:
        print(str(err))


check_text_streams()

import facade.main as entry_alias
from facade import main as exported
print((entry_alias is exported, sys.modules["facade.main"].Entry is exported))
def late_alias():
    import facade.main as chosen
    return chosen
print(late_alias() is exported)
from publish import Published
print(Published)
from importlib import import_module
from importlib.util import MAGIC_NUMBER, cache_from_source, find_spec, resolve_name, spec_from_file_location, spec_from_loader

try:
    import guard_provider as maybe
    import _imp as transient
except ImportError:
    import sys as transient
import sys as transient
print(transient is sys)
import guard_provider as provider
print(provider.__dict__["present"])
print(provider.__dict__ is provider.__dict__)
if hasattr(provider, "absent"):
    print(provider.absent)
if hasattr(provider, "present"):
    print(provider.present)

def reduce_descriptor(descriptor):
    return getattr(descriptor.__objclass__, descriptor.__name__)

for descriptor in [list.append, int.__add__]:
    print((type(descriptor).__name__, reduce_descriptor(descriptor) is descriptor))
items = []
print(list.append(items, 9), items)
print(int.__add__(True, 9999999999999999999999999999))
print(int.__add__(1, 1.5) is NotImplemented)
print(int.__repr__(True))
print(str.__repr__("abc"))
print(list.__repr__([1, 2]))
print(int.__repr__ is int.__repr__)
print(dict.__repr__ is list.__repr__)

class Frozen:
    def __setattr__(self, key, value):
        raise ValueError("frozen")

def restore():
    obj = Frozen()
    try:
        obj.answer = 0
    except ValueError as e:
        print(str(e))
    object.__setattr__(obj, "answer", 42)
    print(obj.answer)

restore()

def call_later(n):
    return late_callee(n)

def check_early():
    try:
        call_later(1)
    except NameError:
        print("late function unbound")
check_early()
def late_callee(n):
    return n + 1
print(call_later(41))

counter = 30
def increment():
    global counter
    counter += 12
increment()
print(counter)

class Reader(object):
    def read(self):
        return Table.values["answer"]

class LateReader:
    def read(self):
        return late_table.answer

class LaterTable:
    answer = 42

late_table = LaterTable()
print(LateReader().read())

class Table:
    values = {"answer": 42}

print(Reader().read())

class Spec:
    def __init__(self, name):
        self.name = name

class CustomSpec:
    has_location = False
    submodule_search_locations = None
    cached = None
    parent = ""
    origin = None

    def __init__(self, name, loader):
        self.name = name
        self.loader = loader

class FileLoader:
    def get_filename(self, name):
        return "plugins/" + name

    def is_package(self, name):
        return True

def check_specs():
    print(MAGIC_NUMBER)
    loader = FileLoader()
    for spec in [spec_from_loader("pkg.a", loader), spec_from_loader("pkg.a", loader, origin="custom", is_package=False), spec_from_loader("pkg.a", None)]:
        print((spec.name, spec.origin, spec.has_location, spec.submodule_search_locations, spec.parent))

    for path in ["/some/file.py", "/some/__init__.py", "/some/file.pyc", "/some/file.so", "/some/file.dat"]:
        spec = spec_from_file_location("pkg.child", path)
        if spec is None:
            print(None)
        else:
            print((spec.name, spec.origin, type(spec.loader).__name__, spec.submodule_search_locations))
    locations = []
    spec = spec_from_file_location("custom", "/any/file", loader=loader, submodule_search_locations=locations)
    print((spec.has_location, spec.submodule_search_locations is locations, locations))

check_specs()

class CustomFinder:
    def find_spec(self, name, path, target=None):
        if name in ("dynamic_only", "dynamic_fail"):
            return CustomSpec(name, self)
        return None

    def create_module(self, spec):
        return None

    def exec_module(self, mod):
        if mod.__name__ == "dynamic_fail":
            raise ValueError("loader failed")
        mod.marker = import_module(mod.__name__) is mod

def check_factory():
    print(_imp.create_builtin(Spec("missing_builtin")))
    print(_imp.create_builtin(Spec("sys")) is sys)
    a = _imp.create_builtin(Spec("errno"))
    b = _imp.create_builtin(Spec("errno"))
    print((a is b, type(a) is type(sys), a.__name__, hasattr(a, "ENOENT")))
    print((_imp.exec_builtin(a), a.ENOENT, a.errorcode[a.ENOENT]))
    print(hasattr(b, "ENOENT"))
    print(_imp.exec_builtin(b))
    print(a.errorcode is b.errorcode)
    a.marker = 3
    print((a.marker, hasattr(b, "marker")))
    print(_imp.exec_builtin(42))
    import _contextvars
    spec = find_spec("_contextvars")
    if spec.origin != "built-in":
        loader = spec_from_file_location("_contextvars", spec.origin).loader
        a = loader.create_module(spec)
        b = _imp.create_dynamic(spec)
        print((a is b, a.__doc__, hasattr(a, "Context"), a.copy_context.__self__ is a))
        print(type(a.copy_context()).__name__)
        loader.exec_module(a)
        print((a.ContextVar is _contextvars.ContextVar, hasattr(b, "Token")))
        a.Context = 3
        print((_imp.exec_dynamic(a), a.Context, _imp.exec_dynamic(42)))
        try:
            loader.create_module(spec_from_file_location("_contextvars", "/missing/module.so"))
        except ImportError:
            print("unavailable extension")


def outer_source():
    def inner_source():
        return 42
    return inner_source

def check_paths():
    inner = outer_source()
    _imp._fix_co_filename(outer_source.__code__, "relocated.py")
    print((outer_source.__code__.co_filename, inner.__code__.co_filename, outer_source()()))
    _imp._fix_co_filename(inner.__code__, "independent.py")
    _imp._fix_co_filename(outer_source.__code__, "second.py")
    print((outer_source.__code__.co_filename, inner.__code__.co_filename))
    for name in ["posixpath", "os.path"]:
        if _imp.is_frozen(name):
            code = _imp.get_frozen_object(name)
            print(code.co_filename)
            _imp._fix_co_filename(code, "frozen-test.py")
            print(code.co_filename)

def read_global():
    return late_module.marker

class GlobalReader:
    def marker(self):
        return lazy_item.marker

def assign_global(enabled):
    global lazy_item
    if enabled:
        lazy_item = import_module("sample.item")

def publish_global():
    global late_module
    import sample.item as late_module

def optional_field():
    from optional_family.item import marker
    return marker

def optional_root():
    try:
        import optional_family.item
    except ImportError:
        return False
    return optional_family is sys.modules["optional_family"]

def optional_registry():
    try:
        try:
            import optional_primary as registry
        except ImportError:
            import optional_secondary as registry
    except ImportError:
        return "absent"
    else:
        return registry.marker

def guarded(enabled):
    if enabled:
        import branch as local
        print(local.marker)

def check():
    try:
        value = provider.absent
    except AttributeError:
        print("missing attribute")
    else:
        print(value)
    if hasattr(atexit, "unregister"):
        print("unregister available")
    else:
        atexit._exithandlers.append("legacy")
    try:
        tb = sys.last_traceback
    except AttributeError:
        print("no interactive traceback")
    sys.last_traceback = 42
    sys.ps1 = "test> "
    print(sys.ps1)
    import builtins
    original = sys.displayhook
    print(original is sys.__displayhook__)
    original(("display", 42))
    original(None)
    print(builtins._)
    sys.displayhook = read_global
    from sys import displayhook as current
    print(current is read_global)
    sys.displayhook = original
    print(sys.excepthook is sys.__excepthook__)
    sys.excepthook = read_global
    print(sys.excepthook is read_global)
    print(sys.excepthook is sys.__excepthook__)
    print(sys.executable == sys.argv[1])
    if hasattr(sys, "_git"):
        print(sys._git)
    if hasattr(sys, "_mercurial"):
        print(sys._mercurial)
    for key in ["_framework", "prefix", "base_prefix", "exec_prefix", "base_exec_prefix",
                "_home", "abiflags", "platlibdir", "_vpath", "winver"]:
        print((key, getattr(sys, key, None)))
    try:
        sys_version_digits = sys.winver.replace(".", "")
    except AttributeError:
        sys_version_digits = ""
    print(sys_version_digits)
    print(sys.version)
    print(sys.last_traceback)
    print(_imp.lock_held())
    _imp.acquire_lock()
    _imp.acquire_lock()
    _imp.release_lock()
    print(_imp.lock_held())
    _imp.release_lock()
    print(_imp.lock_held())
    try:
        _imp.release_lock()
    except RuntimeError as error:
        print(str(error))
    print("start")
    guarded(False)
    print("branch" in sys.modules)
    guarded(True)
    guarded(True)
    from sample import item as child
    try:
        read_global()
    except NameError:
        print("alias unbound before import")
    print(optional_root())
    try:
        optional_field()
    except ModuleNotFoundError as error:
        print(error.name)
    sys.modules["optional_family"] = import_module("sample")
    sys.modules["optional_family.item"] = import_module("sample.item")
    print((optional_root(), optional_field()))
    print(optional_registry())
    sys.modules["optional_secondary"] = import_module("sample.item")
    print(optional_registry())
    del sys.modules["optional_secondary"]
    reader = GlobalReader()
    assign_global(False)
    try:
        reader.marker()
    except NameError:
        print("lazy global is absent")
    assign_global(True)
    print(reader.marker())
    publish_global()
    print(read_global())
    item = import_module(".item", package="sample")
    print(child is item)
    from sample import context
    print(context.process.lookup())
    print(fn_provider.use())
    if sys.platform == "win32":
        print(fn_provider.windows_only())
    if sys.platform == "linux":
        try:
            fn_provider.missing_on_linux()
        except AttributeError:
            print("checked on entry")
    print((item.marker, import_module("sample.item") is item))
    print(import_module("sample").item is item)
    print(find_spec(".item", "sample").name)
    print(find_spec("sample").name)
    print(find_spec("sample") is find_spec("sample"))
    print(find_spec("sample.absent"))
    try:
        find_spec("sample.item.not_a_package")
    except ModuleNotFoundError as e:
        print((str(e), e.name))
    for name in ["sys", "builtins", "_imp", "unavailable_module"]:
        print(_imp.is_builtin(name))
    print((_imp.is_frozen("os"), _imp.is_frozen("unknown"), _imp.extension_suffixes()))
    print(_imp._frozen_module_names())
    for module in ["os", "__phello__", "__hello_alias__", "__phello__.__init__", "__hello_only__", "missing_frozen"]:
        print(_imp.find_frozen(module))
        try:
            print(_imp.is_frozen_package(module))
        except ImportError as err:
            print(str(err))
    for name in _imp._frozen_module_names():
        if _imp.is_frozen(name):
            code = _imp.get_frozen_object(name)
            print((code.co_name, code.co_filename, code.co_flags, code.co_firstlineno, code.co_freevars))
    try:
        _imp.get_frozen_object("missing_frozen")
    except ImportError as error:
        print(str(error))
    check_factory()
    check_paths()
    if sys.version_info[:2] == (3, 11):
        for seed in [-1, 0, 1, 9223372036854775807]:
            for size in range(26):
                print(_imp.source_hash(seed, b"x" * size))

    print(sys._stdlib_dir)
    print((sys.dont_write_bytecode, type(sys.dont_write_bytecode).__name__))
    finder = CustomFinder()
    sys.meta_path.insert(0, finder)
    try:
        print(resolve_name("..item", "sample.child"))
        print(find_spec("no_such_top_level_module"))
        print((find_spec("dynamic_only").loader is finder, "dynamic_only" in sys.modules))
        mod = import_module("dynamic_only")
        print(find_spec("dynamic_only") is mod.__spec__)
        sys.modules["negative_cache"] = None
        print(find_spec("negative_cache"))
        del sys.modules["negative_cache"]
        print((mod.marker, mod.__name__, mod.__spec__.name, mod.__loader__ is finder))
        print(import_module("dynamic_only") is mod)
        try:
            import_module("dynamic_fail")
        except ValueError as error:
            print((str(error), "dynamic_fail" in sys.modules))
    finally:
        sys.meta_path.remove(finder)
    for path in ["archive.py", ".config", "/a.py", "dir//m.py", "archive"]:
        print(cache_from_source(path))
        print(cache_from_source(path, optimization=2))
    try:
        cache_from_source("x.py", optimization="bad.tag")
    except ValueError as error:
        print(str(error))
    try:
        import_module("missing_package_for_this_test")
    except ImportError as error:
        print(str(error))
    try:
        import_module("..item", "sample")
    except ImportError as error:
        print(str(error))

check()
""")
    binary = work / "linked-imports"
    compile_native(entry, binary, None)
    expected = subprocess.check_output([sys.executable, entry, sys.executable])
    actual = subprocess.check_output([binary, binary.resolve()])
    assert actual == expected, (actual, expected)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
