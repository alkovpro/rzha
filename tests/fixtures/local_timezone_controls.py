import time
import errno
import _signal
from _signal import *
import posix
from time import tzname as saved_names, timezone as saved_west
from errno import EAGAIN, errorcode


class Magnitude:
    def __abs__(self):
        return 17


def snapshot():
    from time import tzname
    return tzname


def fields():
    return (time.tzname, time.daylight, time.timezone, time.altzone)


def check():
    before = fields()
    print(before)
    refresh = getattr(time, "tzset")
    for zone in ("EST5EDT,M3.2.0,M11.1.0", "NPT-5:45", "UTC0"):
        old = fields()
        posix.putenv("TZ", zone)
        assert fields() == old
        assert refresh() is None
        assert snapshot() == time.tzname
        assert (saved_names, saved_west) == (before[0], before[2])
        print(fields())
    for size in (9, 10, time._STRUCT_TM_ITEMS):
        fields_in = (2024, 2, 29, 12, 1, 2, 3, 60, 0, "NPT", 20700)
        t = time.struct_time(fields_in[:size])
        print((len(t), t[:], t.tm_zone, t.tm_gmtoff))
    for code in errorcode:
        name = errorcode[code]
        assert getattr(errno, name) == code
    signals = valid_signals()
    assert SIGINT in signals
    signals.clear()
    assert _signal.SIGINT in _signal.valid_signals()
    print((EAGAIN, errno.EWOULDBLOCK, errorcode[EAGAIN], len(errorcode)))
    errorcode[-123] = "test"
    assert errno.errorcode[-123] == "test"
    try:
        time.tzset(1)
    except TypeError:
        print("wrong arity")
    print((abs(Magnitude()), abs(True), abs(-123456789012345678901234567890), abs(-1.5)))


check()
