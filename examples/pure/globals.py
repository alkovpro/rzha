title = "before"


def read_title() -> str:
    return title


def read_later() -> str:
    return later


print(read_title())
title = "after"
print(read_title())
later = "initialized after function definition"
print(read_later())
