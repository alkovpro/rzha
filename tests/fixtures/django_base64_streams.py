import sys
import binascii
from decoder import decode


class Reader:
    def __init__(self, line):
        self.line = line

    def readline(self):
        result = self.line
        self.line = b""
        return result


class Writer:
    def __init__(self):
        self.data = b""

    def write(self, data):
        self.data = self.data + data


def strict(line):
    try:
        return binascii.a2b_base64(line, strict_mode=True)
    except binascii.Error as exc:
        return str(exc)


def standard(line):
    output = Writer()
    try:
        decode(Reader(line), output)
    except binascii.Error as exc:
        return str(exc)
    return output.data


def run(text):
    from_bytes = int.from_bytes
    for tag in text.splitlines():
        payload = tag.encode("utf-8")
        encoded = binascii.b2a_base64(payload, newline=False)
        wide = b"\xff" + payload + b"\x80" + payload + b"\xfe"
        for line in (encoded, encoded + b"\n", encoded + b"=", b"=" + encoded,
                     encoded[:1], encoded[:2], encoded[:3],
                     encoded[:2] + b"!" + encoded[2:], encoded[:2] + b"=" + encoded[2:],
                     encoded[:1] + b"===" + encoded[1:], encoded + b"AB", b"!" + encoded):
            order = "big" if len(line) % 2 else "little"
            signed = len(line) % 3 != 0
            number = from_bytes(wide, order, signed=signed)
            print((number, number.to_bytes(len(wide), order, signed=signed), standard(line), strict(line), binascii.hexlify(line, ":", -3),
                   binascii.unhexlify(binascii.hexlify(payload))))


run(sys.stdin.read())
