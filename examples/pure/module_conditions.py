mode = "development"
if mode == "development":
    prefix = "debug"
else:
    prefix = "release"


def read_prefix() -> str:
    return prefix


print(read_prefix())
if prefix:
    prefix = prefix + " enabled"
    if not mode:
        print("must not run")
    else:
        print(prefix)
else:
    pass
print(read_prefix())
