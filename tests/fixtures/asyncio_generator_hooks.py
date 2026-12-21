import sys


def first(value):
    return value + 1


def final(value):
    return value * 2


def run(data):
    for row in data.splitlines():
        n = int(row)
        sys.set_asyncgen_hooks(first, final)
        saved = sys.get_asyncgen_hooks()
        if n % 3 == 0:
            sys.set_asyncgen_hooks(firstiter=None)
        elif n % 3 == 1:
            sys.set_asyncgen_hooks(finalizer=None)
        else:
            try:
                sys.set_asyncgen_hooks(None, n)
            except TypeError as err:
                print(str(err))
        now = sys.get_asyncgen_hooks()
        a = now.firstiter
        b = now.finalizer
        print((a(n) if a else None, b(n) if b else None, len(now), now[0] is a))
        sys.set_asyncgen_hooks(*saved)
        print(sys.get_asyncgen_hooks() == saved)


print(sys.get_asyncgen_hooks())
run(sys.stdin.read())
