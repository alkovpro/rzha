import sys

events = []


def local(frame, event, arg):
    if event == "exception":
        kind, error, tb = arg
        events.append((event, frame.f_lineno, kind.__name__, tb.tb_lineno, str(error)))
    else:
        events.append((event, frame.f_lineno, arg))
    return None


def dispatch(frame, event, arg):
    events.append((event, frame.f_code.co_name, frame.f_code.co_firstlineno, frame.f_lineno))
    return local


def generate():
    yield 10
    yield 20


def handled(x):
    try:
        raise ValueError(x)
    except ValueError:
        return x


def broken(frame, event, arg):
    raise ValueError("observer")


def check_error():
    sys.settrace(broken)
    try:
        handled("hidden")
    except ValueError as caught:
        assert str(caught) == "observer"
    assert sys.gettrace() is None


def audit(event, args):
    if event in ("sys.settrace", "sys.setprofile"):
        events.append((event, args))


sys.addaudithook(audit)
sys.settrace(dispatch)
assert sys.gettrace() is dispatch
assert handled("test") == "test"
assert list(generate()) == [10, 20]
sys.settrace(None)
check_error()
print(events)


def starts(text, prefix):
    return text.startswith(prefix)


def measure(frame, event, arg):
    if frame.f_code.co_name == "starts":
        if event in ("c_call", "c_return", "c_exception"):
            events.append((event, arg.__name__, arg.__self__))
        else:
            events.append((event, arg))


def bad_prefix():
    try:
        starts("abc", 2)
    except TypeError:
        return True


events.clear()
sys.setprofile(measure)
assert sys.getprofile() is measure
assert starts("abc", "ab") and bad_prefix()
sys.setprofile(None)
assert sys.getprofile() is None
print(events)


def profile_error():
    sys.setprofile(broken)
    try:
        handled("hidden")
    except ValueError as error:
        assert str(error) == "observer"
    assert sys.getprofile() is None


events.clear()
profile_error()
print(events)


def nested_call(value):
    return value + 1


def traced_caller():
    return 3


def observe_nested(frame, event, arg):
    if event == "call":
        name = frame.f_code.co_name
        if name == "traced_caller":
            events.append(sys.call_tracing(nested_call, (4,)))
        if name == "nested_call":
            events.append(name)
    return observe_nested


events.clear()
sys.settrace(observe_nested)
print(sys.call_tracing(traced_caller, ()))
print(sys.call_tracing(nested_call, (8,)))
sys.settrace(None)
print(events)


def check_argument():
    try:
        sys.call_tracing(nested_call, [1])
    except TypeError:
        print("tuple required")


check_argument()
