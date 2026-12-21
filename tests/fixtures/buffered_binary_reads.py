import io
import sys

class Source(io.RawIOBase):
    def __init__(self, data):
        self.data = data
    def readable(self):
        return True
    def readinto(self, b):
        chunk = self.data[:len(b)]
        b[:len(chunk)] = chunk
        self.data = self.data[len(chunk):]
        return len(chunk)


def run(data):
    for row in data.splitlines():
        n = int(row)
        size = 1 + n % 11
        raw = Source(str(n).encode() + b"-sample-data")
        reader = io.BufferedReader(raw, size)
        initial = reader.peek(n % 5)
        first = reader.read(n % 13)
        second = reader.read1(n % 9)
        buffer = bytearray(n % 8)
        count = reader.readinto(buffer)
        final = reader.read()
        reader.close()
        print((initial, first, second, count, bytes(buffer), final, raw.closed))


run(sys.stdin.read())
