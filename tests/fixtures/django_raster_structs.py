import binascii
import struct
import sys
from raster import pack, unpack, header


def check(fmt, values):
    data = pack(fmt, values)
    print((data, unpack(fmt, binascii.hexlify(data).decode("ascii"))))


def run(text):
    network = struct.Struct("!I")
    encode = network.pack
    decode = network.unpack
    for row in text.splitlines():
        n = int(row)
        low = n % 128
        check("B", (low,))
        check("H", (n,))
        check("h", (-n,))
        check("L", (n * 10000,))
        check("l", (-n * 10000,))
        check("f", (n + 0.5,))
        check("d", (n + 0.5,))
        check("2H", (n, low))
        check("3xI", (n,))
        check("4sH", (b"xy", n))
        check(header, (1, 0, 1, 1.0, -1.0, 0.5, 0.5, 0.0, 0.0, 4326, n, 3))
        print((network.size, network.format, decode(encode(n * 4096))))


run(sys.stdin.read())
