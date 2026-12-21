import sys
from binding import SSLContext
from _ssl import _SSLContext


def run(text):
    context = SSLContext(16)
    initial = int(context.options)
    for line in text.splitlines():
        mask = initial ^ int(line)
        context.options = mask
        current = context.options
        old = _SSLContext.options.__get__(context, SSLContext)
        _SSLContext.options.__set__(context, initial)
        print((type(current).__name__, int(current), old, int(context.options)))


run(sys.stdin.read())
