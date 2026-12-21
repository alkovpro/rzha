from _ssl import MemoryBIO, SSLError
from protocol import Protocol
import sys


class Transport:
    def __init__(self):
        self.last = None

    def write(self, data):
        self.last = data


class Connection(Protocol):
    def __init__(self, bio, paused):
        self._outgoing = bio
        self._ssl_writing_paused = paused
        self._transport = Transport()
        self.checked = False

    def _control_app_writing(self):
        self.checked = True


def run(text):
    for label in text.splitlines():
        payload = label.encode("utf-8")
        for size in (-2, 0, 1, len(payload) - 1, len(payload) + 5):
            for paused in (False, True):
                for eof in (False, True):
                    for split in (False, True):
                        bio = MemoryBIO()
                        if split:
                            count = bio.write(payload[:1]) + bio.write(bytearray(payload[1:]))
                        else:
                            count = bio.write(payload)
                        if eof:
                            bio.write_eof()
                        part = bio.read(size)
                        before = bio.eof
                        conn = Connection(bio, paused)
                        conn._process_outgoing()
                        print((count, part, before, conn._transport.last, conn.checked,
                               bio.pending, bio.eof, bio.read(), bio.eof))


run(sys.stdin.read())
