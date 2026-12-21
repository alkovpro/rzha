import io
import sys
import traceback


def fail():
    raise ValueError("two\nlines")


class Job:
    def __init__(self):
        self._condition = "ready"


def cleanup(jobs):
    try:
        pass
    finally:
        for job in jobs:
            print(job._condition)


def check():
    cleanup([Job()])
    output = io.StringIO()
    try:
        fail()
    except ValueError as error:
        traceback.print_exc(limit=-1, file=output)
        print(traceback.format_exc(limit=0, chain=False))
        for limit in (-1, 0, 1, 2):
            traceback.print_exception(error, limit=limit, file=output)
        traceback.print_exception(type(error), error, None, None, output)
        print(traceback.format_exception(type(error), error, None))
        print(traceback.format_exception(error, limit=-1))
        nested = RuntimeError("outer")
        nested.__cause__ = error
        print(traceback.format_exception(nested, limit=0))
        print(traceback.format_exception(nested, limit=0, chain=False))
    traceback.print_exc(file=output)
    traceback.print_stack(sys._getframe(), limit=2, file=output)
    print(output.getvalue())
    output.close()
    print(output.closed)
    for nl in (None, "", "\n", "\r", "\r\n"):
        with io.StringIO("é\r\n💛\ra\n", newline=nl) as f:
            print((f.newlines, f.readline(2), f.tell(), f.readline(), f.read()))
            f.seek(9)
            print((f.write("x"), f.truncate(5), f.tell(), f.getvalue()))
        print(f.closed)


check()


def snapshot():
    local = "saved"
    try:
        raise ValueError(local)
    except ValueError as exc:
        return traceback.TracebackException.from_exception(exc, limit=-1, compact=True,
                                                          capture_locals=True)

saved = snapshot()
print(saved.exc_type.__name__, str(saved))
print(list(saved.format()))
print(list(saved.format_exception_only()))


def inner_with_local():
    label = "retained"
    raise RuntimeError(label)

def clear_check():
    try:
        inner_with_local()
    except RuntimeError as exc:
        tb = exc.__traceback__
        saved = tb.tb_next.tb_frame
        print(saved.f_locals["label"])
        traceback.clear_frames(tb)
        print(("tb" in tb.tb_frame.f_locals, "label" in saved.f_locals))

clear_check()
