from inspect import isfunction, unwrap
from registry import Library
import sys


def leaf(text):
    return text.upper()


def wrap(target):
    def layer(text):
        return target(text)
    layer.__wrapped__ = target
    return layer


def run(data):
    registry = Library()
    for path in data.splitlines():
        handler = leaf
        for depth in range(4):
            for flags in range(5):
                name = "filtered"
                previous = registry.filter(name, handler, is_safe=flags % 2 == 0,
                                           needs_autoescape=flags > 2, expects_localtime=flags == 4)
                target = unwrap(previous)
                print((path, depth, flags, isfunction(target), target is leaf, target.is_safe,
                       target.needs_autoescape, target.expects_localtime, registry.filters[name](path)))
            handler = wrap(handler)

run(sys.stdin.read())
