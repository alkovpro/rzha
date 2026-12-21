import re
from filter_source import filters, filterwarnings, simplefilter


def snapshot():
    for action, message, category, module, line in filters:
        print(
            (
                action,
                message and message.pattern,
                message and message.flags,
                category.__name__,
                module and module.pattern,
                line,
            )
        )


simplefilter("always")
filterwarnings("ignore", "[iks]+", UserWarning, r"^django\.", 9)
simplefilter("once", append=True)
filterwarnings("ignore", "[iks]+", UserWarning, r"^django\.", 9, append=True)
snapshot()
simplefilter("always")
snapshot()
for action, message, category, module, line in filters:
    if message:
        for s in ("İ", "ı", "K", "ſ", "ski", "x"):
            print(bool(message.match(s)))
        print((bool(module.match("django.db")), bool(module.match("Django.db"))))

for match in re.compile(r"(a*)|(b)").finditer("éb"):
    print((match.group(), match.groups(), match.span(), match.span(1), match.span(2)))
print(re.compile(r"(a)?(b)").split("ébabb"))
print(re.compile(re.escape("a[é]. #")).fullmatch("a[é]. #").span())

print(re.compile("example", re.ASCII | re.I | re.M | re.X))
print((float("٣.٥"), float(b" 1_2.5 ")))


def nested(groups):
    for group in groups:
        for value in group:
            if value:
                break
        else:
            continue
        break
    else:
        return "exhausted"
    return "found"


print((nested([]), nested([[], [0]]), nested([[], [0, 1]])))

print((True | False, -12345678901234567890123456789012345678901234 | 9))


for pattern in [r"\S*\s*", r"(a)?b", r"(a*)|(b)", r"|é", r"(x)(y)"]:
    print(re.findall(pattern, "éb ab", re.I))
    print(re.compile(pattern).findall(""))

for pattern in [r"([ \t]+)", "(a)?b", "|é"]:
    print(re.split(pattern, "éb ab", maxsplit=2, flags=re.I))
