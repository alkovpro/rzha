import sys
from output_slice import OutputWrapper


def identity(msg):
    return msg


def emphasize(msg):
    return "[" + msg + "]"


def indent(msg):
    return "  " + msg


ENDINGS = ("", "\n", "\r\n", ".", "✓")
OVERRIDES = (None, "", "\r\n", ".", "✓")
STYLES = (None, emphasize, indent)


class Sink:
    def write(self, msg):
        # Frame each result on the same stream and in the same mode as its payload.
        msg += "\x00"
        if self.binary:
            data = msg.encode("utf-8")
            assert self.writer(data) == len(data)
        else:
            assert self.writer(msg) == len(msg)


def run(text, route):
    sink = Sink()
    sink.binary = route[1] == "b"
    if route[0] == "o":
        sink.writer = sys.stdout.buffer.write if sink.binary else sys.stdout.write
    else:
        sink.writer = sys.stderr.buffer.write if sink.binary else sys.stderr.write
    out = OutputWrapper(sink)
    out.style_func = identity
    for line in text.splitlines():
        msg, suffix, default, override, style = line.split("\t")
        out.ending = ENDINGS[int(default)]
        out.write(msg + ENDINGS[int(suffix)], STYLES[int(style)], OVERRIDES[int(override)])


run(sys.stdin.read(), sys.argv[1])
