DEBUG = True
optional = None
print(DEBUG)
print(optional)
print(not DEBUG)
print(None == False)
print(True != "True")
print(False < True)
print(optional is None)
text = "text"
print(text is not None)


def trace(value):
    print(value)
    return value


def maybe(value):
    if value:
        return value


def nothing():
    return


print(maybe("chosen"))
print(maybe(False))
print(nothing())
print("" or "fallback")
print("left" and "right")
print(None and trace("must not run"))
print(True or trace("must not run either"))
print(False or trace("evaluated"))
if DEBUG and optional is None:
    optional = "configured"
print(optional)
