try:
    import messages
except ImportError:
    messages = None
from _ssl import OPENSSL_VERSION_INFO
import sys


def observe(conn, direction, version, content, message, data):
    print((direction, getattr(version, "name", int(version)),
           getattr(content, "name", int(content)), getattr(message, "name", int(message)), data))


def run(text):
    handler = messages.register(observe)
    for number in text.splitlines():
        msg = int(number)
        for version in (0x300, 0x301, 0x302, 0x303, 0x304, 0x305):
            for content in (20, 21, 22, 23, 24, 25, 255, 256, 257, 511):
                handler(None, "read" if msg % 2 else "write", version, content, msg, b"x")


run(sys.stdin.read())
