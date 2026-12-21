import atexit
from _thread import allocate_lock, LockType
import sys
from sys import exit as leave
from parser_slice import CommandParser, CommandError
from cycle_provider import load_timezone


class SpecialExit(SystemExit):
    pass


def shutdown():
    print("shutdown")


def leave_inner(value):
    try:
        leave(value)
    except Exception:
        print("caught by Exception")


def checked(value):
    try:
        leave_inner(value)
    except BaseException as error:
        print((type(error).__name__, error.args, error.code))


def with_cleanup(value):
    try:
        leave(value)
    finally:
        print("cleanup")


def check_lock():
    lock = allocate_lock()
    other = allocate_lock()
    print((isinstance(lock, LockType), lock is other, lock.locked()))
    for value in (True, "yes", None):
        try:
            got = other.acquire(value)
        except TypeError:
            print("blocking argument type")
        else:
            print(got)
            other.release()
    acquire = lock.acquire
    print((acquire(False), acquire(blocking=False), acquire(timeout=0.001), lock.locked()))
    lock.release()
    try:
        lock.release()
    except RuntimeError:
        print("unlocked release")
    try:
        lock.acquire(False, 0)
    except ValueError:
        print("incompatible timeout")
    try:
        with lock:
            print((lock.locked(), other.locked()))
            sys.exit(9)
    except SystemExit as exc:
        print((exc.code, lock.locked()))
    with lock:
        print(lock.locked())
    print(lock.locked())


def main(mode):
    atexit.register(shutdown)
    if mode == "lock":
        check_lock()
    elif mode == "inspect":
        for value in (None, True, -7, "", (), (3,), (2, 3), [1], SpecialExit("custom")):
            checked(value)
        e = SystemExit(None)
        try:
            leave(e)
        except SystemExit as caught:
            print((caught is e, caught.args, caught.code))
        print(load_timezone().__name__)
        try:
            leave(1, 2)
        except TypeError:
            print("extra arguments")
        try:
            leave(code=2)
        except TypeError:
            print("keyword")
    elif mode == "mutate":
        try:
            with_cleanup(8)
        except SystemExit as exc:
            exc.code = 13
            raise
    elif mode == "bare":
        raise SystemExit
    elif mode == "default":
        sys.exit()
    elif mode == "text":
        raise SpecialExit("diagnostic ✓")
    elif mode == "tuple":
        leave(("one", "two"))
    elif mode == "parser" or mode == "library":
        p = CommandParser()
        p.prog = "manage.py check"
        p.called_from_command_line = mode == "parser"
        try:
            p.error("invalid option")
        except CommandError as exc:
            print(str(exc))
    else:
        sys.exit(int(mode))


main(sys.argv[1])
