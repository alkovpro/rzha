class SemLock:
    SEM_VALUE_MAX = target_max

    def __init__(self, kind, value, maxvalue, name, unlink):
        operation(self, "init", kind, value, maxvalue, name, unlink)

    @classmethod
    def _rebuild(cls, handle, kind, maxvalue, name, /):
        return operation(cls, "rebuild", handle, kind, maxvalue, name)

    @property
    def handle(self):
        return operation(self, "handle")

    @property
    def kind(self):
        return operation(self, "kind")

    @property
    def maxvalue(self):
        return operation(self, "max")

    @property
    def name(self):
        return operation(self, "name")

    def acquire(self, block=True, timeout=None):
        return operation(self, "acquire", block, timeout)

    def release(self):
        operation(self, "release")

    def __enter__(self):
        return self.acquire()

    def __exit__(self, *args):
        self.release()

    def _get_value(self):
        return operation(self, "value")

    def _is_zero(self):
        return self._get_value() == 0

    def _count(self):
        return operation(self, "count")

    def _is_mine(self):
        return operation(self, "mine")

    def _after_fork(self):
        operation(self, "reset")
