import sys
import re
from re import Pattern, Match

Alias = type(list[int])


class Forward:
    __slots__ = ("__forward_arg__",)

    def __init__(self, name):
        self.__forward_arg__ = name


def run(text):
    origins = (tuple, list, dict, set, frozenset)
    for line in text.splitlines():
        n = int(line)
        name = Forward("Item" + line).__forward_arg__
        origin = origins[n % 5]
        args = (name, list[int])
        a = origin[args]
        b = Alias(origin, args)
        star = tuple(a)[0]
        print((str(a), a.__origin__ is origin, a.__args__, a.__unpacked__,
               a == b, a is b, star.__unpacked__, star == a, str(star), len(a())))


def regex_controls():
    p = re.compile("abc")
    m = p.search("abc")
    print((type(p) is Pattern, type(m) is Match, isinstance(m, re.Match)))
    print((str(Pattern[str]), str(Match[bytes]), next(iter(Pattern[str])).__unpacked__))
    try:
        Pattern()
    except TypeError as exc:
        print(str(exc))

regex_controls()
run(sys.stdin.read())
