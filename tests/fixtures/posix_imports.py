import sys
import os.path as paths
from os.path import abspath, dirname, exists, isdir, islink, join, normpath, split

if "posix" in sys.builtin_module_names:
    import posix

    saved = posix
    del posix

import posix as reimported

print((saved.__name__, saved.O_RDONLY, saved is sys.modules["posix"]))
print((saved is reimported, reimported.__name__, reimported.O_RDONLY))
print((paths is sys.modules["os.path"], paths is sys.modules["posixpath"]))
sys.modules["fixture.alias"] = saved
print(sys.modules["fixture.alias"] is saved)
del sys.modules["fixture.alias"]
print("fixture.alias" in sys.modules)
print((sys.getfilesystemencoding(), sys.getfilesystemencodeerrors()))


class TextPath:
    def __fspath__(self):
        return "one//two/../three"


def mixed():
    try:
        return join("text", b"bytes")
    except TypeError as e:
        return str(e)


print(
    (
        normpath(TextPath()),
        split(b"///a//b"),
        dirname(b"////"),
        join(b"/a", b"", b"b", b""),
    )
)
print(
    (
        abspath("").startswith("/"),
        normpath("../../a/.."),
        normpath("//a//b"),
        normpath("////a//b"),
    )
)
print(
    (
        exists("file"),
        exists("broken"),
        isdir("dirlink"),
        islink("dirlink"),
        islink("broken"),
        islink("file"),
    )
)
print(mixed())


def first(event, args):
    print((event, args))
    if event == "reject":
        raise ValueError("rejected")


def second(event, args):
    print(event)


def events():
    try:
        sys.audit("reject", 5)
    except ValueError as exc:
        print(exc.args)


sys.audit("early")
sys.addaudithook(first)
sys.addaudithook(second)
sys.audit("os.walk", "root", True, None, False)
events()
