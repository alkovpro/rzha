VERSION_MAJOR = 4
VERSION_MINOR = 2
huge = 9999999999999999999999999999999999999999


def next_version(major: int) -> int:
    return major + 1


print(next_version(VERSION_MAJOR))
print(huge + 1)
print(-huge - 1)
print(huge - huge)
print(True + True)
print(False == 0)
if VERSION_MAJOR >= 4 and VERSION_MINOR >= 2:
    print("supported version")
