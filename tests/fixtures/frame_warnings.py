from warning_source import filterwarnings, warn


def leaf(message, depth):
    warn(message, UserWarning, stacklevel=depth)


def caller(message, depth):
    leaf(message, depth)


def repeated():
    leaf("repeat", 1)


caller("leaf", 1)
caller("caller", 2)
caller("entry", 3)
caller("past entry", 100)
filterwarnings("ignore", "quiet")
caller("Quiet message", 1)
for _ in range(2):
    repeated()
filterwarnings("always", "repeat")
repeated()
repeated()
filterwarnings("error", "reject")


def rejected():
    try:
        leaf("rejected", 1)
    except UserWarning as e:
        print((type(e).__name__, str(e), e.args))


rejected()
