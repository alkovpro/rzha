from contextvars import ContextVar, Context, Token, copy_context
var = ContextVar("request", default="unset")
def nested(v):
    print((var.get(), var.name))
    return var.set(v)

def check():
    s = var.set("before")
    copied = copy_context()
    old = var.set("after")
    token = copied.run(nested, "inner")
    print((var.get(), copied[var], old.old_value, s.old_value is Token.MISSING, token.var is var))
    try:
        var.reset(token)
    except ValueError:
        print("wrong context")
    copied.run(var.reset, token)
    var.reset(old)
    var.reset(s)
    print((var.get(), list(copied.values()), len(copied), bool(Context()), copied == copied.copy()))
check()


def exercise(ctx, key):
    try:
        ctx.run(key.get)
    except RuntimeError:
        print("reentry")
    raise ValueError("unwind")


def controls():
    key = ContextVar("empty")
    other = ContextVar("empty")
    token = key.set(None)
    try:
        other.reset(token)
    except ValueError:
        print("wrong variable")
    key.reset(token)
    try:
        key.reset(token)
    except RuntimeError:
        print("consumed token")
    ctx = Context()
    try:
        ctx.run(exercise, ctx, key)
    except ValueError:
        print("unwound")
    print((ctx.run(key.get, 3), key.get(2)))
controls()


class Slotted:
    __slots__ = ("item",)
    def __init__(self):
        self.item = 2


class Extended(Slotted):
    pass


def slots():
    entry = Slotted()
    print((entry.item, hasattr(entry, "__dict__"), entry.__getstate__()))
    try:
        entry.extra = 3
    except AttributeError:
        print("slot layout")
    child = Extended()
    child.extra = 3
    print((child.item, child.extra, child.__getstate__()))
slots()
