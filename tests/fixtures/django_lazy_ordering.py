import sys
from lazy_text import lazy_text


def run(rows):
    for row in rows.splitlines():
        left, right, mode = row.split("\t")
        a = lazy_text(left)
        b = lazy_text(right) if mode == "2" else right
        if mode == "1":
            a, b = right, a
        print((a < b, a <= b, a > b, a >= b, a == b, a != b))


run(sys.stdin.read())
