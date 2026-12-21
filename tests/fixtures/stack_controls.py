from traceback import FrameSummary, StackSummary, walk_stack
import sys


class CustomStack(StackSummary):
    pass


def controls():
    frame = sys._getframe()
    stream = walk_stack(frame)
    result = CustomStack.extract(stream, limit=1, lookup_lines=False)
    row = result[0]
    print((type(result).__name__, isinstance(result, list), row.name, next(stream)[0].f_code.co_name))
    line = FrameSummary("<example>", 2, "custom", line="  x = 1\n")
    filename, lineno, name, text = line
    print((filename, lineno, name, text, line[2], line.locals, tuple(line), list(iter(line))))
    print((row.end_lineno, row.colno, row.end_colno))
    copied = CustomStack([1, 2, 3])
    copied.reverse()
    print((copied, copied[1:], type(copied[:]).__name__))


controls()
