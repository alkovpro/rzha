import sys
from django.core.exceptions import SuspiciousFileOperation
from django.utils._os import safe_join


def resolve(fields):
    try:
        return safe_join(fields[0], *fields[1:])
    except SuspiciousFileOperation as exc:
        return type(exc).__name__ + ": " + str(exc)


def run(rows):
    for row in rows.splitlines():
        print(resolve(row.split("\t")))


run(sys.stdin.read())
