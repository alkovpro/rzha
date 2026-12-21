import sys
from _collections import OrderedDict
from itertools import zip_longest
from time import get_clock_info
from addresses import _interleave_addrinfos


def controls():
    values = OrderedDict([("a", 3), ("b", 4), ("a", 5)])
    copy = values.copy()
    values.move_to_end("a")
    print((repr(values), values == copy, values == dict(copy), values.popitem(False)))
    changed = 2
    gen = (x + changed for x in [1, 2, 3] if x != changed)
    changed = 3
    print(list(gen))
    marker = object()
    z = zip_longest([1], [2, 3], fillvalue=marker)
    print((next(z), next(z)[0] is marker, next(z, None)))
    print((list(zip_longest()), list(zip_longest([], []))))
    for clock in ("time", "monotonic", "perf_counter", "process_time", "thread_time"):
        info = get_clock_info(clock)
        print((info.implementation, info.adjustable, info.monotonic, info.resolution))
    try:
        get_clock_info("unknown")
    except ValueError as err:
        print(str(err))


def run(data):
    for row in data.splitlines():
        n = int(row)
        items = [(2, n), (2, n + 1)]
        for i in range(n % 9):
            family = (10, 2, 1)[(i + n) % 3]
            items.append((family, n + i + 2))
        print(_interleave_addrinfos(items, n % 5))


controls()
run(sys.stdin.read())
