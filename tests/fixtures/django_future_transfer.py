from bridge import _set_concurrent_future_state
from concurrent.futures import CancelledError, InvalidStateError, TimeoutError
import sys


class Source:
    def done(self):
        return self.ready

    def cancelled(self):
        return self.stopped

    def exception(self):
        return self.error

    def result(self):
        return self.value


class Destination:
    def __init__(self, key, stopped):
        self.key = key
        self.stopped = stopped
        self.calls = []

    def cancel(self):
        self.calls.append(("cancel", self.key))
        self.stopped = True

    def set_running_or_notify_cancel(self):
        self.calls.append(("start", self.key))
        return not self.stopped

    def set_exception(self, error):
        self.calls.append(("error", type(error).__name__, str(error)))

    def set_result(self, value):
        self.calls.append(("result", value))


def run(data):
    for key in data.splitlines():
        source = Source()
        source.value = key
        for state in range(6):
            source.ready = True
            source.stopped = state == 0
            source.error = None
            if state == 2:
                source.error = CancelledError(key)
            if state == 3:
                source.error = InvalidStateError(key)
            if state == 4:
                source.error = TimeoutError(key)
            if state == 5:
                source.error = ValueError(key)
            for stopped in (False, True):
                destination = Destination(key, stopped)
                _set_concurrent_future_state(destination, source)
                print((state, stopped, destination.calls))


run(sys.stdin.read())
