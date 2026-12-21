from proxy import empty, new_method_proxy
import sys


class Wrapped:
    def __init__(self, text, lazy):
        self.text = text
        self._wrapped = empty if lazy else text
        self.setups = 0

    def _setup(self):
        self.setups += 1
        self._wrapped = self.text


def contains(text, key):
    return key in text


def run(rows):
    proxy = new_method_proxy(contains)
    for row in rows.splitlines():
        text, key, mode = row.split("\t")
        wrapped = Wrapped(text, mode == "lazy")
        first = proxy(wrapped, key)
        second = proxy(wrapped, key)
        print((first, second, wrapped.setups))


run(sys.stdin.read())
