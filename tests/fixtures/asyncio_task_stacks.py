import sys
import linecache
from io import StringIO
from task_stack import _task_print_stack


class Code:
    co_filename = "stack_source.py"

    def __init__(self, name):
        self.co_name = name


class Frame:
    def __init__(self, name, lineno):
        self.f_lineno = lineno
        self.f_code = Code(name)
        self.f_globals = {}


class Task:
    def __init__(self, frames, exc):
        self.frames = frames
        self._exception = exc

    def get_stack(self, limit=None):
        return self.frames[:limit]

    def __repr__(self):
        return "test-task"


def run(text):
    with open("stack_source.py", "w") as fp:
        fp.write("original")
    cached = linecache.getlines("stack_source.py")
    with open("stack_source.py", "w") as fp:
        fp.write("first line\n  second line\nthird line\n")
    linecache.checkcache("unknown.py")
    print((cached, cached is linecache.getlines("stack_source.py")))
    for row in text.splitlines():
        n = int(row)
        frame = Frame("task_" + row, n % 4 + 1)
        exc = ValueError("failure " + row) if n % 3 == 0 else None
        task = Task([frame for _ in range(n % 7)], exc)
        stream = StringIO()
        _task_print_stack(task, n % 8, stream)
        print(repr(stream.getvalue()))
    linecache.checkcache()
    print((linecache.getline("stack_source.py", 2), cached is linecache.getlines("stack_source.py")))


run(sys.stdin.read())
