import io
import sys
from email_log import AdminEmailHandler, Formatter


def error_value(kind, msg):
    try:
        if kind == "0":
            raise ValueError(msg)
        if kind == "1":
            raise KeyError(msg)
        if kind == "2":
            raise RuntimeError(msg)
        raise TypeError(msg)
    except Exception as exc:
        return exc


ENDINGS = ("", "\n", "\r", "\r\n", "é")
PREFIXES = ("", "400 ", "403 ", "404 ", "500 ")
NEWLINES = (None, "", "\n", "\r", "\r\n")


def run(rows):
    logger = Formatter()
    mailer = AdminEmailHandler()
    for row in rows.splitlines():
        message, suf, prefix, kind, nl, mode = row.split("\t")
        value = error_value(kind, PREFIXES[int(prefix)] + message + ENDINGS[int(suf)])
        description = logger.formatException((type(value), value, None))
        with io.StringIO("log ", newline=NEWLINES[int(nl)]) as stream:
            if mode == "1":
                stream.seek(0, 2)
            if mode == "2":
                stream.seek(6)
            size = stream.write(description)
            print((size, stream.tell(), mailer.format_subject(stream.getvalue())))


run(sys.stdin.read())
