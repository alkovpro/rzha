import signal
import _thread as temporary
from enum import IntEnum, Enum
from itertools import islice, count
from time import monotonic, monotonic_ns

saved_lock = temporary.allocate_lock
del temporary


class Code(IntEnum):
    NEGATIVE = -2
    ZERO = 0
    OTHER_ZERO = 0
    ONE = 1


class Limit:
    def __index__(self):
        return 2


def check():
    assert saved_lock().acquire(False)
    a = monotonic_ns()
    b = monotonic()
    c = monotonic_ns()
    assert a <= c
    assert 0.0 <= b <= monotonic()
    m = Code.ZERO
    assert not m and Code(1.0) is Code.ONE
    assert issubclass(Code, int) and issubclass(Code, Enum)
    assert isinstance(m, IntEnum)
    assert {0: 7}[m] == 7
    assert len({m, False, 0}) == 1
    print((str(m), repr(m), Code.OTHER_ZERO is m, list(Code), len(Code)))
    d = signal.Signals.__members__
    for name in d:
        member = d[name]
        assert signal.Signals[name] is member
        assert getattr(signal, name) is member
        assert member in signal.valid_signals()
        print((name, member.name, int(member), repr(member)))
    values = signal.valid_signals()
    for n in range(signal.NSIG):
        if n in values:
            print((n, repr(signal._int_to_enum(n, signal.Signals))))
    assert signal.SIG_DFL is signal.Handlers(0)
    assert signal._int_to_enum(1999, signal.Signals) == 1999
    assert signal._enum_to_int(signal.SIGTERM) == int(signal.SIGTERM)
    assert signal._enum_to_int(None) is None
    assert signal._enum_to_int(-3.75) == -3
    assert signal._enum_to_int(Limit()) == 2
    assert list(islice(count(), Limit())) == [0, 1]
    for bounds in ((5, 2, 1), (2, 6, 9), (1, 7, 2), (None, 0, None), (3, 3, 2)):
        it = count()
        selected = islice(it, *bounds)
        print((list(selected), next(it)))
    it = count(7)
    selected = islice(it, None, None, 2)
    print((next(selected), next(selected), next(it)))
    try:
        islice((), -1)
    except ValueError:
        print("negative stop")
    try:
        islice((), 0, 2, 0)
    except ValueError:
        print("zero step")


check()


from enum import StrEnum

class Verb(StrEnum):
    READ = "read"
    ALIAS = "read"
    EMPTY = ""

def check_verbs():
    value = Verb.READ
    print((Verb("read") is Verb.ALIAS, isinstance(value, str), issubclass(Verb, Enum)))
    print((repr(value), str(value), value.name, value.value, list(Verb)))
    print((value.upper(), len(value), value[1], value[1:3], list(value)))
    print((value + "s", "s" + value, value > "a", {"read": 4}[value], bool(Verb.EMPTY)))
    try:
        Verb(1)
    except ValueError:
        print("invalid verb")

check_verbs()
