import sys
from _asyncio import Future, Task, _current_tasks
from _contextvars import ContextVar
from asyncio.exceptions import CancelledError
from inspect import isawaitable

tag = ContextVar("request", default="unset")


class Loop:
    def __init__(self):
        self.queue = []

    def get_debug(self):
        return False

    def call_soon(self, callback, *args, context=None):
        self.queue.append((callback, args, context))

    def tick(self):
        callback, args, ctx = self.queue.pop(0)
        ctx.run(callback, *args)


async def child(gate, loop, events):
    events.append((tag.get(), _current_tasks[loop].get_name()))
    value = await gate
    return value + 3


async def request(gate, loop, events):
    try:
        x = await child(gate, loop, events)
    except ValueError as err:
        x = len(str(err))
    return x + 7


def observe(task):
    try:
        return task.result()
    except BaseException as exc:
        return (type(exc).__name__, exc.args)


def run(data):
    loop = Loop()
    for row in data.splitlines():
        n = int(row)
        mode = n % 6
        gate = Future(loop=loop)
        events = []
        tag.set(row)
        c = request(gate, loop, events)
        task = Task(c, loop=loop, name="task-" + row)
        tag.set("outside")
        if mode == 0:
            task.cancel("before")
        if mode == 1:
            gate.set_result(n)
        loop.tick()
        waiting = task._fut_waiter is gate
        if mode == 2:
            gate.set_result(n)
        if mode == 3:
            gate.set_exception(ValueError("error " + row))
        if mode == 4:
            task.cancel("during")
        if mode == 5:
            gate.set_exception(RuntimeError(row))
        while loop.queue:
            loop.tick()
        print((events, waiting, task.done(), task.cancelled(), task.cancelling(),
               task.get_loop() is loop, isawaitable(task), isawaitable(gate),
               isawaitable(c), isawaitable(n), observe(task), tag.get(), _current_tasks.get(loop)))


run(sys.stdin.read())
