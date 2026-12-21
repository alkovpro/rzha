import sys
from fd import fdopen
from limited import LimitedStream


def take(stream, operation, size):
    if size == "default":
        if operation == "read":
            return stream.read()
        return stream.readline()
    count = None if size == "None" else int(size)
    if operation == "read":
        return stream.read(count)
    return stream.readline(count)


def run(f, rows):
    for row in rows.splitlines():
        offset, limit, op1, size1, op2, size2 = row.split("\t")
        f.seek(int(offset))
        stream = LimitedStream(f, int(limit))
        first = take(stream, op1, size1)
        second = take(stream, op2, size2)
        print((first, second, stream._pos, f.tell()))


run(fdopen(int(sys.argv[1]), "rb", closefd=False), sys.stdin.read())
