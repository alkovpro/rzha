import builtins
import time
import fcntl
import io
import sys


def check(path):
    exc = getattr(builtins, "FileNotFoundError", None)
    print((exc.__name__, issubclass(exc, OSError), getattr(builtins, "MissingChildError", None)))
    start = time.monotonic_ns()
    print((time.sleep(0.001), time.monotonic_ns() - start >= 1000000))
    raw = io.open(path, "w+b")
    flags = fcntl.fcntl(raw, fcntl.F_GETFD)
    fcntl.fcntl(raw, fcntl.F_SETFD, flags ^ fcntl.FD_CLOEXEC)
    print(fcntl.fcntl(raw, fcntl.F_GETFD) == flags ^ fcntl.FD_CLOEXEC)
    fcntl.fcntl(raw, fcntl.F_SETFD, flags)
    out = io.TextIOWrapper(raw, encoding="utf-8", newline=None)
    print((out.buffer is raw, out.encoding, out.errors, out.line_buffering, out.write_through))
    print(out.write("ü\r\na\rb\n"))
    out.seek(0)
    print((out.readline(), out.readline(), out.read(1), out.read()))
    out.close()
    print((out.closed, raw.closed))
    print((sys.__stdin__.fileno(), sys.__stdout__.fileno(), sys.__stderr__.fileno()))
    method = sys.__stdout__.fileno
    print((method(), sys.stdout is sys.__stdout__))


check(sys.argv[1])
