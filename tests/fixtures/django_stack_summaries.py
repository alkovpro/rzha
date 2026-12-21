from capture import extract_stack
from traceback import StackSummary, walk_stack
import sys


def snapshot(label):
    return StackSummary.extract(walk_stack(sys._getframe()), limit=1,
                                lookup_lines=False, capture_locals=True)[0]


def callback(label):
    sample = snapshot(label)
    f = sys._getframe()
    for limit in (0, 1, 2, -1, -2, None):
        summary = extract_stack(f, limit)
        print((sample.locals["label"], limit, type(summary).__name__,
               [row.name for row in summary]))


def run(data):
    for label in data.splitlines():
        callback(label)


run(sys.stdin.read())
