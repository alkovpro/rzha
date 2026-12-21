from _lzma import LZMACompressor, LZMADecompressor, FILTER_LZMA2, LZMAError
from io import DEFAULT_BUFFER_SIZE
import sys


def controls():
    print(DEFAULT_BUFFER_SIZE)
    c = LZMACompressor(preset=0)
    c.flush()
    try:
        c.flush()
    except ValueError as error:
        print(str(error))
    d = LZMADecompressor()
    try:
        d.decompress(b"an invalid stream header and body")
    except LZMAError as error:
        print(str(error))


def run(data):
    for row in data.splitlines():
        n = int(row)
        text = str(n).encode() + b"ab" * (n % 27)
        fmt = n % 3 + 1
        filters = [{"id": FILTER_LZMA2, "preset": 0}] if fmt == 3 else None
        c = LZMACompressor(format=fmt, filters=filters, preset=None if fmt == 3 else 0)
        part = n % (len(text) + 1)
        compressed = c.compress(text[:part]) + c.compress(text[part:]) + c.flush()
        d = LZMADecompressor(format=fmt, filters=filters)
        part = n % (len(compressed) + 1)
        a = d.decompress(compressed[:part], n % 8)
        state = (d.eof, d.needs_input)
        if d.eof:
            b = b""
        else:
            b = d.decompress(compressed[part:] + b"tail")
        print((compressed, a, state, b, d.eof, d.needs_input, d.check, d.unused_data))
        try:
            d.decompress(b"")
        except EOFError as error:
            print(str(error))


controls()
run(sys.stdin.read())
