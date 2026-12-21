import sys
from parameters import _parseparam


def run(data):
    for header in data.splitlines():
        parts = _parseparam(";" + header)
        advance = parts.__next__
        key = advance().lower()
        parameters = list(advance.__self__)
        print((key, parameters, next(parts, None)))


run(sys.stdin.read())
