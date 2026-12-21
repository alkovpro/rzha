import sys
from functools import partial
from middleware import Middleware, iscoroutinefunction
from inspect import iscoroutine


def plain(path):
    return "plain:" + path


async def deferred(path):
    return "async:" + path


class Endpoint:
    def ordinary(self, path):
        return plain(path)

    async def async_method(self, path):
        return await deferred(path)


def run(data):
    endpoint = Endpoint()
    calls = (plain, deferred, endpoint.ordinary, endpoint.async_method,
             partial(plain), partial(deferred), partial(endpoint.ordinary),
             partial(endpoint.async_method), partial(plain, "/fixed"), partial(deferred, "/fixed"))
    for path in data.splitlines():
        for index, handler in enumerate(calls):
            layer = Middleware(handler)
            if index < 8:
                result = handler(path)
            else:
                result = handler()
            if iscoroutine(result):
                try:
                    result.send(None)
                except StopIteration as finished:
                    result = finished.value
            print((path, index, iscoroutinefunction(handler), iscoroutinefunction(layer), result))

run(sys.stdin.read())
