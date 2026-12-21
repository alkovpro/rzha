import io
import sys
from output_slice import OutputWrapper


def identity(msg):
    return msg


def surround(msg):
    return "[" + msg + "]"


def indent(msg):
    return "  " + msg


ENDINGS = ("", "\n", "\r\n", ".", "✓")
STYLES = (None, surround, indent)
NEWLINES = (None, "", "\n", "\r", "\r\n")


def run(rows, path, mode):
    raw = io.open(path, "w+b")
    text = io.TextIOWrapper(raw, encoding="utf-8", newline=NEWLINES[mode // 4],
                            line_buffering=bool(mode & 1), write_through=bool(mode & 2))
    out = OutputWrapper(text)
    out.style_func = identity
    for row in rows.splitlines():
        msg, suffix, ending, style = row.split("\t")
        text.seek(0)
        out.ending = ENDINGS[int(ending)]
        out.write(msg + ENDINGS[int(suffix)], STYLES[int(style)])
        before = raw.tell()
        text.flush()
        after = raw.tell()
        raw.seek(0)
        print((before, after, raw.read(after)))
    text.close()
    assert raw.closed


run(sys.stdin.read(), sys.argv[1], int(sys.argv[2]))
