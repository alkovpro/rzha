fallback = "guest"


def trace(value: str) -> str:
    print(value)
    return value


def global_condition() -> str:
    if fallback:
        return fallback
    else:
        return ""


def adjust(value: str) -> str:
    result = "default"
    if value:
        result = value
    else:
        pass
    return result


def greet(name: str) -> str:
    if not name:
        return fallback
    elif name == "admin" or name == "root":
        return "administrator"
    else:
        if name != "blocked" and name < "z":
            result = "Hello, " + name
        else:
            result = "restricted"
        return result


def short_circuit(value: str) -> str:
    if False and trace("must not run"):
        return "bad"
    if True or trace("must not run either"):
        value = value + "!"
    if trace("left") and trace(value):
        return value
    return "empty"


print(greet(""))
print(global_condition())
print(adjust(""))
print(adjust("changed"))
print(greet("admin"))
print(greet("Ada"))
print(greet("blocked"))
print(short_circuit("done"))
