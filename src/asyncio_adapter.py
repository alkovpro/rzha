from _contextvars import copy_context
from asyncio.exceptions import CancelledError, InvalidStateError
import sys
import traceback


def get_running_loop():
    loop = _get_running_loop()
    if loop is None:
        raise RuntimeError("no running event loop")
    return loop


def get_event_loop():
    loop = _get_running_loop()
    if loop is not None:
        return loop
    import asyncio.events as events
    return events.get_event_loop_policy().get_event_loop()


def _get_event_loop(stacklevel=3):
    return get_event_loop()


_context_missing = object()


class FutureIter:
    def __init__(self, future):
        self.future = future

    def __iter__(self):
        return self

    def __next__(self):
        future = self.future
        if future is None:
            raise StopIteration()
        if not future.done():
            if future._asyncio_future_blocking:
                raise RuntimeError("await wasn't used with future")
            future._asyncio_future_blocking = True
            return future
        self.future = None
        raise StopIteration(future.result())

    def send(self, value, /):
        return self.__next__()

    def close(self):
        self.future = None


class Future:
    def __iter__(self):
        return FutureIter(self)

    def __await__(self):
        return FutureIter(self)

    _asyncio_future_blocking = False
    _source_traceback = None
    _context_default = _context_missing

    def __init__(self, *, loop=None):
        self._loop = get_event_loop() if loop is None else loop
        self._state = "PENDING"
        self._result = None
        self._exception = None
        self._cancel_message = None
        self._log_traceback = False
        self.__callbacks = []
        if self._loop.get_debug():
            self._source_traceback = traceback.extract_stack(sys._getframe(1))

    @property
    def _callbacks(self):
        if self.__callbacks:
            return self.__callbacks[:]
        return None

    def get_loop(self):
        return self._loop

    def cancelled(self):
        return self._state == "CANCELLED"

    def done(self):
        return self._state != "PENDING"

    def __schedule(self):
        callbacks = self.__callbacks
        self.__callbacks = []
        for fn, ctx in callbacks:
            self._loop.call_soon(fn, self, context=ctx)

    def add_done_callback(self, fn, /, *, context=_context_default):
        if context is _context_missing:
            context = copy_context()
        if self._state == "PENDING":
            self.__callbacks.append((fn, context))
        else:
            self._loop.call_soon(fn, self, context=context)

    def remove_done_callback(self, fn, /):
        previous = len(self.__callbacks)
        self.__callbacks = [(callback, ctx) for callback, ctx in self.__callbacks if callback != fn]
        return previous - len(self.__callbacks)

    def cancel(self, msg=None):
        self._log_traceback = False
        if self._state != "PENDING":
            return False
        self._state = "CANCELLED"
        self._cancel_message = msg
        self.__schedule()
        return True

    def _make_cancelled_error(self):
        if self._cancel_message is None:
            return CancelledError()
        return CancelledError(self._cancel_message)

    def result(self):
        if self.cancelled():
            raise self._make_cancelled_error()
        if not self.done():
            raise InvalidStateError("Result is not set.")
        self._log_traceback = False
        if self._exception is not None:
            raise self._exception
        return self._result

    def exception(self):
        if self.cancelled():
            raise self._make_cancelled_error()
        if not self.done():
            raise InvalidStateError("Exception is not set.")
        self._log_traceback = False
        return self._exception

    def set_result(self, result, /):
        if self.done():
            raise InvalidStateError("invalid state")
        self._result = result
        self._state = "FINISHED"
        self.__schedule()

    def set_exception(self, exception, /):
        if self.done():
            raise InvalidStateError("invalid state")
        if isinstance(exception, type):
            exception = exception()
        if not isinstance(exception, BaseException):
            raise TypeError("invalid exception object")
        if type(exception) is StopIteration:
            message = "StopIteration interacts badly with generators and cannot be raised into a Future"
            if not convert_stop_iteration:
                raise TypeError(message)
            wrapped = RuntimeError(message)
            wrapped.__cause__ = exception
            wrapped.__context__ = exception
            exception = wrapped
        self._exception = exception
        self._state = "FINISHED"
        self.__schedule()
        self._log_traceback = True


from _weakref import ref
from itertools import count

_task_names = count(1)
_current_tasks = {}


class _ScheduledTasks:
    def __init__(self):
        self.refs = set()

    def _remove(self, reference):
        self.refs.discard(reference)

    def add(self, task):
        self.refs.add(ref(task, self._remove))

    def discard(self, task):
        self.refs.discard(ref(task))

    def __iter__(self):
        for reference in list(self.refs):
            task = reference()
            if task is not None:
                yield task

    def __contains__(self, task):
        return ref(task) in self.refs

    def __len__(self):
        return len(self.refs)


_all_tasks = _ScheduledTasks()


def _register_task(task):
    _all_tasks.add(task)


def _unregister_task(task):
    _all_tasks.discard(task)


def _enter_task(loop, task):
    current = _current_tasks.get(loop)
    if current is not None:
        raise RuntimeError(f"Cannot enter into task {task!r} while another task {current!r} is being executed.")
    _current_tasks[loop] = task


def _leave_task(loop, task):
    current = _current_tasks.get(loop)
    if current is not task:
        raise RuntimeError(f"Leaving task {task!r} does not match the current task {current!r}.")
    del _current_tasks[loop]


class Task(Future):
    _log_destroy_pending = True

    def __init__(self, coro, *, loop=None, name=None, context=None):
        Future.__init__(self, loop=loop)
        if not task_coroutine(coro):
            self._log_destroy_pending = False
            raise TypeError(f"a coroutine was expected, got {coro!r}")
        self._coro = coro
        self._name = f"Task-{next(_task_names)}" if name is None else str(name)
        self._context = copy_context() if context is None else context
        self._num_cancels_requested = 0
        self._must_cancel = False
        self._fut_waiter = None
        self._loop.call_soon(self._step, context=self._context)
        _register_task(self)

    def get_coro(self):
        return self._coro

    def get_name(self):
        return self._name

    def set_name(self, name):
        self._name = str(name)

    def cancelling(self):
        return self._num_cancels_requested

    def uncancel(self):
        if self._num_cancels_requested:
            self._num_cancels_requested = self._num_cancels_requested - 1
        return self._num_cancels_requested

    def set_result(self, result, /):
        raise RuntimeError("Task does not support set_result operation")

    def set_exception(self, exception, /):
        raise RuntimeError("Task does not support set_exception operation")

    def cancel(self, msg=None):
        self._log_traceback = False
        if self.done():
            return False
        self._num_cancels_requested += 1
        if self._fut_waiter is not None and self._fut_waiter.cancel(msg):
            return True
        self._must_cancel = True
        self._cancel_message = msg
        return True

    def _step(self, exc=None):
        if self.done():
            raise InvalidStateError("Task is already done")
        if self._must_cancel:
            if not isinstance(exc, CancelledError):
                exc = self._make_cancelled_error()
            self._must_cancel = False
        self._fut_waiter = None
        _enter_task(self._loop, self)
        try:
            self._advance(exc)
        finally:
            _leave_task(self._loop, self)

    def _advance(self, exc):
        try:
            if exc is None:
                yielded = self._coro.send(None)
            else:
                yielded = self._coro.throw(exc)
        except BaseException as err:
            if isinstance(err, StopIteration):
                if self._must_cancel:
                    self._must_cancel = False
                    Future.cancel(self, self._cancel_message)
                else:
                    Future.set_result(self, err.value)
            elif isinstance(err, CancelledError):
                if err.args:
                    Future.cancel(self, err.args[0])
                else:
                    Future.cancel(self)
            else:
                Future.set_exception(self, err)
                if isinstance(err, SystemExit):
                    raise
        else:
            if yielded is None:
                self._loop.call_soon(self._step, context=self._context)
            elif not getattr(yielded, "_asyncio_future_blocking", False):
                self._loop.call_soon(self._step, RuntimeError(f"Task got bad yield: {yielded!r}"), context=self._context)
            elif yielded is self or yielded.get_loop() is not self._loop:
                self._loop.call_soon(self._step, RuntimeError("invalid future or event loop"), context=self._context)
            else:
                yielded._asyncio_future_blocking = False
                self._fut_waiter = yielded
                yielded.add_done_callback(self._wakeup, context=self._context)
                if self._must_cancel and yielded.cancel(self._cancel_message):
                    self._must_cancel = False

    def _wakeup(self, future):
        try:
            future.result()
        except BaseException as err:
            self._step(err)
        else:
            self._step()
