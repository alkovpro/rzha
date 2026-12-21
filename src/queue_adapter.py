from _collections import deque
from _thread import allocate_lock


class Empty(Exception):
    pass


class SimpleQueue:
    def __init__(self):
        self._items = deque()
        self._mutex = allocate_lock()
        self._ready = allocate_lock()
        self._ready.acquire()

    def put(self, item, block=True, timeout=None):
        with self._mutex:
            self._items.append(item)
            if len(self._items) == 1:
                self._ready.release()

    def put_nowait(self, item):
        self.put(item)

    def get(self, block=True, timeout=None):
        if block and timeout is not None and timeout < 0:
            raise ValueError("'timeout' must be a non-negative number")
        if not block:
            acquired = self._ready.acquire(False)
        elif timeout is None:
            acquired = self._ready.acquire()
        else:
            acquired = self._ready.acquire(True, timeout)
        if not acquired:
            raise Empty()
        with self._mutex:
            item = self._items.popleft()
            if len(self._items):
                self._ready.release()
        return item

    def get_nowait(self):
        return self.get(False)

    def empty(self):
        return len(self._items) == 0

    def qsize(self):
        return len(self._items)
