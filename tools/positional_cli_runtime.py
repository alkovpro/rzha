"""Native entry-point template for a single required pathlib.Path argument."""
import sys


class InputPath:
    def __init__(self, path):
        self.path = path

    def read_text(self, encoding=None):
        with open(self.path, encoding=encoding) as stream:
            text = stream.read()
        return text


def usage_error(message):
    sys.stderr.write(USAGE + PROGRAM + ": error: " + message + "\n")
    sys.exit(2)


def argument_path():
    value = None
    extras = []
    options = True
    separated = False
    for token in sys.argv[1:]:
        if options and token == "--":
            options = False
            if separated:
                extras.append(token)
            continue
        if options and (token == "--help" or token.startswith("-h")):
            if token.startswith("-h="):
                usage_error("argument -h/--help: ignored explicit argument " + repr(token[3:]))
            if token.startswith("-h") and not CLUSTERED_HELP:
                tail = token[2:].lstrip("h")
                if tail:
                    usage_error("argument -h/--help: ignored explicit argument " + repr(tail))
            sys.stdout.write(HELP)
            sys.exit(0)
        if options and token.startswith("--help="):
            usage_error("argument -h/--help: ignored explicit argument " + repr(token[7:]))
        if options and token.startswith("-") and len(token) > 1 and " " not in token:
            number = token[1:]
            if not number.isdecimal() and not (number.count(".") == 1 and number.split(".")[1].isdecimal()
                                                and (number.startswith(".") or number.split(".")[0].isdecimal())):
                extras.append(token)
                separated = value is not None
                continue
        if value is None:
            value = token
        else:
            extras.append(token)
    if value is None:
        usage_error("the following arguments are required: " + DEST)
    if extras:
        usage_error("unrecognized arguments: " + " ".join(extras))
    return InputPath(value)
