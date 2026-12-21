from builtins import str as builtin_str


def str(number):
    return "[" + builtin_str(number) + "]"


__all__ = ("str", "builtin_str")
