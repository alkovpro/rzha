import sys
import _string
from log_fields import Formatter, ServerFormatter


def inspect_format(parser, server, text):
    server._fmt = text
    fields = []
    for literal, name, spec, conversion in parser.parse(text):
        if name is None:
            fields.append((literal, None))
        else:
            first, rest = _string.formatter_field_name_split(name)
            fields.append((literal, first, list(rest), spec, conversion))
    return (server.uses_server_time(), fields)


def main(rows):
    parser = Formatter()
    server = ServerFormatter()
    for line in rows.splitlines():
        try:
            print(inspect_format(parser, server, line))
        except ValueError as e:
            print(str(e))


main(sys.stdin.read())
