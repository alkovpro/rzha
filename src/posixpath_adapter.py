# POSIX lexical operations used by linked Django file lookups.
curdir = "."
pardir = ".."
sep = "/"
pathsep = ":"
defpath = "/bin:/usr/bin"
extsep = "."
altsep = None
devnull = "/dev/null"


def join(a, *p):
    return path_join(a, p)


def dirname(p):
    return path_dirname(p)


def normcase(s):
    return path_normcase(s)


def normpath(path):
    return path_normpath(path)


def isabs(s):
    return path_isabs(s)


def abspath(path):
    return path_abspath(path)


def exists(path):
    return path_exists(path)


def isdir(s):
    return path_isdir(s)


def isfile(path):
    return path_isfile(path)


def lexists(path):
    return path_lexists(path)


def islink(path):
    return path_islink(path)


def split(p):
    return path_split(p)


def splitext(p):
    return path_splitext(p)


def samestat(s1, s2):
    return s1.st_ino == s2.st_ino and s1.st_dev == s2.st_dev


def samefile(f1, f2):
    return path_identity(f1) == path_identity(f2)


def sameopenfile(fp1, fp2):
    return path_fd_identity(fp1) == path_fd_identity(fp2)


def basename(p):
    return split(p)[1]


def realpath(filename, *, strict=False):
    return path_realpath(filename, strict)


def expanduser(path):
    return path_expanduser(path)


def splitdrive(p):
    path = path_normcase(p)
    return path[:0], path


def relpath(path, start=None):
    if not path:
        raise ValueError("no path specified")
    return path_relpath(path, start)


def commonprefix(m):
    if not m:
        return ""
    if not isinstance(m[0], (list, tuple)):
        m = tuple(path_normcase(p) for p in m)
    first = min(m)
    last = max(m)
    for i, item in enumerate(first):
        if item != last[i]:
            return first[:i]
    return first
