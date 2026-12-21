import inspect
from functools import partial

async def count(seq, n=3):
    seq.append(n)
    return (len(seq), n)

async def twice(seq):
    a = await count(seq)
    b = await count(seq, 8)
    return (a, b)

def sync():
    return None

def run():
    seq = []
    obj = twice(seq)
    print((inspect.iscoroutinefunction(count), inspect.iscoroutinefunction(partial(count)), inspect.iscoroutinefunction(sync), inspect.iscoroutine(obj), seq))
    try:
        obj.send(None)
    except StopIteration as e:
        print((e.value, seq))
    try:
        obj.send(None)
    except RuntimeError:
        print("consumed")
    close = count(seq)
    close.close()
    print(seq)
run()


class Receiver:
    async def value(self, x):
        return await count([], x)


def check_method():
    obj = Receiver()
    print((inspect.iscoroutinefunction(obj.value), inspect.iscoroutinefunction(Receiver.value)))
    pending = obj.value(11)
    try:
        pending.send("early")
    except TypeError:
        print("deferred")
    try:
        pending.send(None)
    except StopIteration as e:
        print(e.value)
check_method()
