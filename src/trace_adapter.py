def start(nframe=1, /):
    return begin_trace(nframe)


def stop():
    return end_trace()


def clear_traces():
    return clear_trace_records()


def get_traceback_limit():
    return trace_limit()


def is_tracing():
    return trace_active()


def get_object_traceback(obj):
    return allocation_trace(obj)
