from _bz2 import BZ2Compressor, BZ2Decompressor
from io import DEFAULT_BUFFER_SIZE
import sys


def controls():
    print(DEFAULT_BUFFER_SIZE)
    c = BZ2Compressor()
    c.flush()
    try:
        c.flush()
    except ValueError as error:
        print(str(error))
    d = BZ2Decompressor()
    try:
        d.decompress(b"invalid input")
    except OSError as error:
        print(str(error))


def run(data):
    for row in data.splitlines():
        n = int(row)
        text = str(n).encode() + b"ab" * (n % 27)
        c = BZ2Compressor(1 + n % 9)
        part = n % (len(text) + 1)
        compressed = c.compress(text[:part]) + c.compress(text[part:]) + c.flush()
        d = BZ2Decompressor()
        part = n % (len(compressed) + 1)
        a = d.decompress(compressed[:part], n % 8)
        state = (d.eof, d.needs_input)
        if d.eof:
            b = b""
        else:
            b = d.decompress(compressed[part:] + b"tail")
        print((compressed, a, state, b, d.eof, d.needs_input, d.unused_data))
        try:
            d.decompress(b"")
        except EOFError as error:
            print(str(error))


controls()
run(sys.stdin.read())
