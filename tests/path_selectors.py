"""Compare pathlib selector dependencies and symlink resolution with CPython."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    (work / "dir").mkdir()
    (work / "dir" / "file").touch()
    (work / "relative").symlink_to("dir")
    (work / "absolute").symlink_to(work / "relative")
    (work / "loop").symlink_to("loop")
    (work / "dangling").symlink_to("missing")
    entry = work / "main.py"
    entry.write_text("""
import functools
from os.path import commonprefix, isabs
from posixpath import realpath, expanduser, relpath, lexists, exists

def marker(value):
    print("miss", value)
    return value

class AbsolutePath:
    def __fspath__(self):
        return b"/virtual"


def check():
    import os.path as path
    import sys
    print((path is sys.modules["os.path"], path is sys.modules["posixpath"]))
    if path.isabs("/"):
        import os.path as again
        print(again is path)
    for paths in [[], ["résumé", "réseau"], [b"/lib", b"/local"], [[1, 2], [1, 3]],
                  [(1, 2), (1,)], [AbsolutePath(), b"/var"]]:
        print(commonprefix(paths))
    try:
        commonprefix(["/x", b"/y"])
    except TypeError:
        print("mixed path types")
    for p in ["", ".", "/", "//share", "C:/dir", b"../a", b"/x", AbsolutePath()]:
        print(isabs(p))
    try:
        isabs(42)
    except TypeError:
        print("invalid path")
    if hasattr(functools, "lru_cache"):
        cached = functools.lru_cache(maxsize=2)(marker)
        independent = functools.lru_cache(maxsize=2)(marker)
        for n in [1, 2, 1, 3, 2]:
            print(cached(n))
        print((cached.cache_info().hits, cached.cache_info().misses))
        independent(1)
        cached.cache_clear()
        print((cached.cache_info().currsize, independent.cache_info().currsize))
    for p in ["dir/file", "loop", b"dangling", "missing", "x\\0y"]:
        print((lexists(p), exists(p)))
    for p in ["~", "~/x", b"~root/z", "~missing_rzha_user/x", "/~root"]:
        print(expanduser(p))
    for p in ["", "absolute/file", b"relative/../relative/file", "loop/../absolute/file", "missing/../relative"]:
        print(realpath(p))
    print((relpath("dir/file", "./dir"), relpath(b".", b"dir"), relpath("dir", "dir")))
    print(realpath("relative/file", strict=True))
    try:
        realpath("relative/missing", strict=True)
    except OSError:
        print("missing")
    try:
        realpath("loop", strict=True)
    except OSError:
        print("loop")

check()
""")
    binary = work / "path-selectors"
    compile_native(entry, binary, None)
    expected = subprocess.check_output([sys.executable, entry], cwd=work)
    actual = subprocess.check_output([binary], cwd=work)
    assert actual == expected, (actual, expected)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
