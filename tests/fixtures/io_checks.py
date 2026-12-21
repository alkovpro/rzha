from fd import fdopen
from path_protocol import _fspath
import io
import sys


try:
    from _locale import *
except ImportError:
    LC_TIME = -42

if 'LC_TIME' not in globals():
    LC_TIME = -1


class Path:
    def __fspath__(self):
        return b"asset"


def run(fd):
    print((_fspath("a"), _fspath(b"b"), _fspath(Path())))
    try:
        _fspath(1)
    except TypeError:
        print("non-path rejected")
    try:
        fdopen("invalid", "rb")
    except TypeError:
        print("non-descriptor rejected")
    with fdopen(fd, closefd=False) as text:
        print(text.read(1))
        text.seek(0)
    print(LC_TIME)
    impl = sys.implementation
    print(impl)
    print((sys.implementation.name, sys.implementation.version.minor, impl.cache_tag))
    namespace = type(impl)
    print(namespace)
    another = namespace(x=1)
    alias = another
    another.x = 2
    print((alias.x, alias is another, another == namespace(x=2), another.__dict__))
    print(sys.getdefaultencoding())
    with fdopen(fd, "rb", 0, closefd=False) as shared:
        print(shared.read(1))
        shared.seek(0)
    print(shared.closed)
    owner = fdopen(fd, "rb", 0)
    borrowed = fdopen(fd, "rb", 0, closefd=False)
    print(
        (
            borrowed.fileno() == fd,
            borrowed.seekable(),
            borrowed.readable(),
            borrowed.writable(),
        )
    )
    print((borrowed.read(3), owner.read(2), borrowed.tell()))
    borrowed.close()
    print((borrowed.closed, owner.read(1)))
    owner.close()
    try:
        fdopen(fd, "rb")
    except OSError:
        print("owned descriptor closed")
    try:
        borrowed.read()
    except ValueError:
        print("closed stream rejected")
    f = io.open("scratch", "w+b")
    f.write(b"abcdef")
    f.seek(1)
    print(f.read(2))
    f.write(b"XY")
    f.seek(0)
    print(f.read())
    f.close()
    t = io.open("scratch", "w", encoding="utf-8")
    print(t.write("α\r\nβ\rγ"))
    t.close()
    t = io.open("scratch", "r", encoding="utf-8")
    print((t.read(1), t.readline(), t.readline(), t.read(), t.read()))
    t.close()


run(int(sys.argv[1]))
