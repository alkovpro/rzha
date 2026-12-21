Pattern = regex_Pattern
Match = regex_Match
I = IGNORECASE = 2
M = MULTILINE = 8
S = DOTALL = 16
U = UNICODE = 32
X = VERBOSE = 64
A = ASCII = 256


def compile(pattern, flags=0):
    return regex_compile(pattern, flags)


def match(pattern, string, flags=0):
    return compile(pattern, flags).match(string)


def search(pattern, string, flags=0):
    return regex_search(pattern, string, flags)


def escape(pattern):
    return regex_escape(pattern)


def sub(pattern, repl, string, count=0, flags=0):
    return regex_sub(pattern, repl, string, count, flags)


def findall(pattern, string, flags=0):
    return compile(pattern, flags).findall(string)


def split(pattern, string, maxsplit=0, flags=0):
    return compile(pattern, flags).split(string, maxsplit)
