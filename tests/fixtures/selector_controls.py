import grp
import math
import pwd
from posix import getuid
import select
import sys


class Fd:
    def __init__(self, n):
        self.n = n

    def fileno(self):
        return self.n


def run():
    file = Fd(0)
    r, w, x = select.select([file, file, 0], [], [], 0.01)
    print((len(r), r[0] is file, r[1] is file, r[2], w, x))
    p = select.poll()
    register = p.register
    register(file, select.POLLIN)
    print(p.poll(0))
    p.modify(file, 0)
    print(p.poll(0))
    p.unregister(file)
    try:
        p.unregister(file)
    except KeyError:
        print("unregistered descriptor")
    try:
        select.select([-1], [], [], 0)
    except ValueError:
        print("negative descriptor")
    try:
        select.select([1024], [], [], 0)
    except ValueError:
        print("large descriptor")
    try:
        select.select([], [], [], -1)
    except ValueError:
        print("negative select timeout")
    print((math.ceil(-0.5), math.ceil(1.01), math.ceil(1000000000000000001)))
    print((~True, ~0, ~-7, ~123456789123456789123456789123456789123456789))
    print((sys.flags.optimize, sys.flags.isolated, tuple(sys.flags), repr(sys.flags)))
    # Lookup checks also run in the Python-free image; isolate them from its
    # account names and home directories using numeric identity properties.
    group = grp.getgrnam("wheel" if sys.platform == "darwin" else "root")
    print((group.gr_gid, len(group), group.gr_name == group[0]))
    current = pwd.getpwuid(getuid())
    print(current.pw_uid == getuid())
    print(pwd.getpwuid(0) == pwd.getpwnam("root"))
    for uid in [-1, 4294967296]:
        try:
            pwd.getpwuid(uid)
        except KeyError as e:
            print(e.args)
    user = pwd.getpwnam("root")
    print((user.pw_uid, len(user), user.pw_name == user[0]))
    try:
        grp.getgrnam("__rzha_missing_group__")
    except KeyError:
        print("group lookup missed")
    try:
        pwd.getpwnam("__rzha_missing_user__")
    except KeyError:
        print("user lookup missed")


run()
