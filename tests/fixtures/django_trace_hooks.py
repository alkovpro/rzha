import sys
from cache_slice import _if_match_passes

events = []
mode = sys.argv[1]


def local(frame, event, arg):
    events.append(("trace", event, frame.f_lineno, arg))
    return None


def observe(frame, event, arg):
    if frame.f_code.co_name == "_if_match_passes":
        events.append(("trace", event, frame.f_lineno, arg))
        if mode == "calls":
            return None
        if mode == "quiet":
            frame.f_trace_lines = False
        return local


def profile(frame, event, arg):
    if frame.f_code.co_name == "_if_match_passes":
        if event in ("c_call", "c_return", "c_exception"):
            arg = arg.__name__
        events.append(("profile", event, frame.f_lineno, arg))


def run(data):
    if mode in ("profile", "both"):
        sys.setprofile(profile)
    if mode != "profile" and mode != "plain":
        sys.settrace(observe)
    for row in data.splitlines():
        target, raw = row.split("\t")
        events.clear()
        candidates = raw.split("|") if raw else []
        result = _if_match_passes(target, candidates)
        print((result, tuple(events)))
    sys.settrace(None)
    sys.setprofile(None)


run(sys.stdin.read())
