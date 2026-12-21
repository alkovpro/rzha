import sys
from reducer_slice import _reduce_ex, _reconstructor
from django_slice import ContentNotRenderedError, SimpleTemplateResponse, RemoteTestResult


KEYS = ("template_name", "context_data", "_post_render_callbacks", "_stdout_buffer",
        "_stderr_buffer", "_original_stdout", "_original_stderr", "status_code", "events", "extra")
VALUES = (None, "", "value")


def snapshot(digits, kind, proto):
    if kind == "R":
        cls = SimpleTemplateResponse
    else:
        cls = RemoteTestResult
    obj = object.__new__(cls)
    for i in range(len(KEYS)):
        choice = int(digits[i])
        if choice:
            setattr(obj, KEYS[i], VALUES[choice - 1])
    if kind == "R":
        obj._is_rendered = digits[0] != "0"
    before = obj.__dict__.copy()
    try:
        reduced = _reduce_ex(obj, proto)
    except ContentNotRenderedError as exc:
        return (str(exc), before == obj.__dict__)
    factory, args = reduced[:2]
    new = factory(*args)
    assert factory is _reconstructor and type(new) is cls and new is not obj
    assert args[1] is object and args[2] is None and new.__dict__ == {}
    assert before == obj.__dict__
    if len(reduced) == 3:
        assert reduced[2] is not obj.__dict__
        return reduced[2]
    return None


def run(text):
    for line in text.splitlines():
        digits, kind, proto = line.split("\t")
        print(snapshot(digits, kind, int(proto)))


run(sys.stdin.read())
