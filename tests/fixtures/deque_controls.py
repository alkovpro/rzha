from deque_export import deque
from stack_slice import _BaseExitStack


class Manager:
    def __enter__(self):
        return "entered"

    def __exit__(self, kind, value, tb):
        return value


class Child(Manager):
    pass


def chunks(seen):
    seen.append(1)
    yield "first"
    seen.append(2)
    yield "second"


def check():
    cm = Child()
    cls = type(cm)
    enter = cls.__enter__
    leave = cls.__exit__
    stack = _BaseExitStack()
    stack._push_exit_callback(leave)
    stack._push_exit_callback(enter, False)
    flag, callback = stack._exit_callbacks.pop()
    print((flag, callback(cm)))
    flag, callback = stack._exit_callbacks.pop()
    print((flag, callback(cm, None, "left", None)))
    q = deque(iterable=[0, 1], maxlen=3)
    add = q.appendleft
    add(2)
    q.extend(q)
    q.extendleft(q)
    clone = q.copy()
    clone.append(3)
    print((list(q), q[-1], q.maxlen, q is clone, list(clone), type(q) is deque))
    seen = []
    drained = deque(chunks(seen), maxlen=0)
    print((list(drained), seen))
    q = deque([1, 2, 3], maxlen=3)
    clone = q.copy()
    print((q == clone, q == [1, 2, 3], clone is q))
    try:
        deque(maxlen=-1)
    except ValueError:
        print("negative bound")
    try:
        deque(maxlen="1")
    except TypeError:
        print("noninteger bound")
    try:
        deque().popleft()
    except IndexError:
        print("empty pop")
    try:
        for v in q:
            q.rotate(0)
    except RuntimeError:
        print("iterator invalidated")


check()
