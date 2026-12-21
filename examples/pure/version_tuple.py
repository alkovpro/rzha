VERSION = (4, 2, 27, "final", 0)


def print_version_slice(start: int) -> None:
    # A runtime bound avoids basedpyright's BigInt crash on literal tuple slices.
    print(VERSION[start:1])


print(VERSION)
print(VERSION[:3])
print(VERSION[-2])
print(VERSION[True])
print_version_slice(-999999999999999999999999)
print(VERSION[3:1])
print(VERSION[:2] >= (4, 2))
print(((True,),) == ((1,),))
print("%s: %d%%" % ("ready", True))
print("release %s" % "候補")
print("%d" % -123456789012345678901234567890)
