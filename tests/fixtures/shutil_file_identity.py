import sys
from posixpath import samestat, samefile, sameopenfile, basename


class Status:
    def __init__(self, ino, dev):
        self.st_ino = ino
        self.st_dev = dev


def run(data):
    for row in data.splitlines():
        n = int(row)
        left = Status(n, n % 7)
        right = Status(n + n % 2, n % 7 + n % 3)
        print((left.st_ino, samestat(left, right)))


print((samefile("/", b"/."), samefile("/dev/null", "/dev/zero"), sameopenfile(1, 1)))
print((basename("/"), basename(b"/dir/file"), basename("name/"), basename("é")))
run(sys.stdin.read())
