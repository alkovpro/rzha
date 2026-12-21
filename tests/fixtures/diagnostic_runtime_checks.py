import linecache
import re
import sys
import tracemalloc
from diagnostic_warnings import WarningMessage, _formatwarnmsg_impl
from django.views.debug import ExceptionReporter


class Allocation:
    pass


class Loader:
    def get_source(self, name):
        return "one\ntwo\nthree\n"


def make():
    return object(), Allocation()


def lookup(path):
    try:
        import linecache as lines

        first = lines.getline(path, 1)
        second = lines.getline(path, 2)
    except Exception:
        return None
    else:
        return first, second


before = object()
print((tracemalloc.is_tracing(), tracemalloc.get_object_traceback(before)))
tracemalloc.start(2)
tracemalloc.start(1)
a, b = make()
for obj in (a, b):
    trace = tracemalloc.get_object_traceback(obj)
    if trace is None:
        print(None)
    else:
        print((len(trace), trace.total_nframe, trace[-1].filename == __file__))
        print([frame.lineno for frame in trace])
print((tracemalloc.is_tracing(), tracemalloc.get_traceback_limit()))
print(tracemalloc.get_object_traceback(before))
# Keep the path stable for replay in a container without the compiler's tree.
message = WarningMessage(
    "allocated", ResourceWarning, "test.py", 10, line="  pass", source=a
)
print(_formatwarnmsg_impl(message).replace(__file__, "runtime_checks.py"))
tracemalloc.clear_traces()
print((tracemalloc.is_tracing(), tracemalloc.get_object_traceback(a)))
tracemalloc.stop()
print((tracemalloc.is_tracing(), tracemalloc.get_traceback_limit()))


def invalid_limit():
    try:
        bad = tracemalloc.start(0)
    except ValueError:
        print("invalid frame limit")


invalid_limit()
tracemalloc.start()
print(tracemalloc.get_object_traceback(before))
tracemalloc.stop()
reporter = ExceptionReporter()
print(reporter._get_lines_from_file("absent.py", 9, 3))
print(reporter._get_lines_from_file("absent.py", 1, 3, Loader(), "sample"))
for path in sys.argv[1:]:
    print(lookup(path))
    print(reporter._get_lines_from_file(path, 1, 3))
    print(reporter._get_lines_from_file(path, 70, 3))
linecache.clearcache()
m = re.search(rb"coding[:=]\s*([-\w.]+)", b"\xff coding:! coding= \tUTf-8")
print((m[0], m[1], m.span(), m.span(1)))
print(b"a\rb\r\nc\nd\x0b".splitlines())
with_input = sys.argv[1]


def closed(path):
    with open(path, "rb") as fp:
        data = fp.read()
        assert fp.read() == b""
    try:
        unused = fp.read()
    except ValueError:
        return fp.closed
    return False


print(closed(with_input))
