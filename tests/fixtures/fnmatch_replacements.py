import re
import sys


def bracket(match):
    return "[" + match.group(0) + "]"


def run(data):
    for row in data.splitlines():
        n = int(row)
        s = "ë&" + str(n) + ("~", "|", "&&", "~|")[n % 4]
        escaped = re.sub(r"([&~|])", r"\\\1", s)
        copied = re.sub(r"(~)?(\d+)", r"<\g<1>\g<2>>", s)
        marked = re.sub(r"x*|\d", bracket, s, count=n % 6)
        print((escaped, copied, marked))


print(re.sub("z", r"\101\n\g<0>", "zz", count=1))
run(sys.stdin.read())
