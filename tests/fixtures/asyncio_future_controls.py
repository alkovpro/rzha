import gc
from _weakref import ref
from _asyncio import Future, _get_running_loop, _set_running_loop, get_running_loop


class Loop:
    def get_debug(self):
        return False


async def unwrap(f):
    return await f


def controls():
    loop = Loop()
    _set_running_loop(loop)
    f = Future()
    it = iter(f)
    print((get_running_loop() is loop, next(it) is f, f._asyncio_future_blocking))
    try:
        next(it)
    except RuntimeError as err:
        print(str(err))
    f.set_result(("done", 3))
    try:
        next(it)
    except StopIteration as stop:
        print(stop.value)
    print(next(it, 5))
    coroutine = unwrap(f)
    try:
        coroutine.send(None)
    except StopIteration as stop:
        print(stop.value)
    try:
        f.set_exception(ValueError)
    except Exception as exc:
        print((type(exc).__name__, str(exc)))
    invalid = Future(loop=loop)
    try:
        invalid.set_exception("not an exception")
    except TypeError as err:
        print(str(err))
    try:
        invalid.set_exception(StopIteration("source"))
    except TypeError as err:
        print(str(err))
    else:
        wrapped = invalid.exception()
        print((str(wrapped), str(wrapped.__cause__), wrapped.__cause__ is wrapped.__context__))
    _set_running_loop(None)
    print(_get_running_loop() is None)
    try:
        get_running_loop()
    except RuntimeError as err:
        print(str(err))


controls()

class Owner:
    pass


def keep():
    owner = Owner()
    owner.queue = []
    owner.queue.append((owner,))
    return owner.queue, ref(owner)


def collection():
    queue, link = keep()
    gc.collect()
    print(link() is queue[0][0])
    queue = None
    gc.collect()
    print(link() is None)


collection()
