import sys
from posix import register_at_fork, fork, waitpid, _exit, environ, putenv, fspath
from operator import eq, itemgetter
from _thread import get_ident

events = []


def first():
    events.append("first")


def later():
    events.append("later")


def second():
    events.append("second")
    register_at_fork(before=later, after_in_child=later, after_in_parent=later)


def after():
    events.append("after")


def fail():
    events.append("fail")
    raise ValueError("fork callback failed")


def never():
    events.append("invalid registration ran")


def validate():
    try:
        register_at_fork(before=never, after_in_child=None)
    except TypeError:
        return True


class Path:
    def __fspath__(self):
        return b"native"


class Indexed:
    def __getitem__(self, key):
        events.append(key)
        return key + 1


class Index:
    def __index__(self):
        return 0


def denied(event, args):
    if event == "os.fork":
        raise ValueError("audit denied fork")


def audit_check():
    sys.addaudithook(denied)
    try:
        fork()
    except ValueError as error:
        return str(error)


def control():
    thread = get_ident()
    assert thread > 0 and thread == get_ident()
    assert validate()
    register_at_fork(before=first, after_in_parent=after, after_in_child=after)
    register_at_fork(before=second, after_in_parent=first, after_in_child=second)
    register_at_fork(before=fail)
    pid = fork()
    if pid == 0:
        print(("child", events, get_ident() == thread))
        sys.stdout.flush()
        _exit(status=13)
    assert waitpid(pid, Index()) == (pid, 13 * 256)
    try:
        waitpid(pid, 0)
    except ChildProcessError as error:
        events.append(type(error).__name__)
    print(("parent", events, get_ident() == thread))
    assert audit_check() == "audit denied fork"


assert eq("one", "one") and not eq(1, 2)
assert eq([True, 2], [1, 2])
assert itemgetter(-1)([1, 2, 3]) == 3
select = itemgetter("b", "a", "b")
assert select({"a": 1, "b": 2}) == (2, 1, 2)
assert select is select and select != itemgetter("b", "a", "b")
assert itemgetter(2, 0)(Indexed()) == (3, 1)
assert events == [2, 0]
events.clear()
assert fspath(Path()) == b"native" and fspath("plain") == "plain"
key = b"RZHA_FORK_ENV_TEST"
assert key not in environ
putenv(key, b"value")
assert key not in environ
control()
