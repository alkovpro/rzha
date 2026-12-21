from bridge import create, initial, saved
from _asyncio import Future
from helpers import _copy_future_state
import sys


class Loop:
    def get_debug(self):
        return False


def read(f):
    try:
        return ("value", f.result())
    except BaseException as exc:
        return (type(exc).__name__, exc.args)


def run(data):
    loop = Loop()
    for label in data.splitlines():
        for state in range(4):
            for cancelled in (False, True):
                source = create(loop)
                dest = create(loop)
                if state == 0:
                    source.cancel(label)
                elif state == 1:
                    source.set_exception(ValueError(label))
                elif state == 2:
                    source.set_result(label)
                else:
                    source.set_result((label, 42))
                if cancelled:
                    dest.cancel(label)
                _copy_future_state(source, dest)
                print((label, state, cancelled, type(source) is Future,
                       type(initial) is saved, read(source), read(dest)))


run(sys.stdin.read())
