from inspect import unwrap, isfunction
from functools import partial

def leaf():
    return 0
def mid():
    return leaf()
def outer():
    return mid()
def stop(func):
    return func is mid

def check():
    mid.__wrapped__ = leaf
    outer.__wrapped__ = mid
    print((unwrap(outer) is leaf, unwrap(outer, stop=stop) is mid, isfunction(partial(leaf))))
    leaf.__wrapped__ = outer
    try:
        unwrap(outer)
    except ValueError:
        print("cycle")

check()
