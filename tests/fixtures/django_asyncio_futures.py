from _asyncio import Future, _set_running_loop, get_running_loop
from _contextvars import ContextVar
from helpers import isfuture, _get_loop, _set_result_unless_cancelled
import sys

tag = ContextVar("tag", default="default")


class Loop:
    def __init__(self):
        self.queue = []

    def get_debug(self):
        return False

    def call_soon(self, fn, obj, *, context):
        self.queue.append((fn, obj, context))

    def drain(self):
        events = []
        for fn, obj, ctx in self.queue:
            events.append(ctx.run(fn, obj))
        self.queue = []
        return events


def observe(f):
    return (tag.get(), f._state)


def get_result(f):
    try:
        return ("value", f.result())
    except BaseException as err:
        return (type(err).__name__, err.args)


def run(data):
    loop = Loop()
    _set_running_loop(loop)
    for key in data.splitlines():
        for mode in range(4):
            for remove in (False, True):
                f = Future()
                tag.set(key)
                f.add_done_callback(observe)
                f.add_done_callback(observe)
                count = f.remove_done_callback(observe) if remove else 0
                tag.set("late")
                before = get_result(f)
                if mode == 0:
                    f.set_result(key)
                elif mode == 1:
                    f.set_exception(ValueError(key))
                elif mode == 2:
                    f.cancel(key)
                else:
                    f.cancel()
                    _set_result_unless_cancelled(f, key)
                f.add_done_callback(observe)
                print((key, mode, count, before, get_result(f), isfuture(f), _get_loop(f) is loop, loop.drain()))
    _set_running_loop(None)


run(sys.stdin.read())
