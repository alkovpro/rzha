from salutation import wrap

print("greetings initialized")
LABEL = "compiled dependency"
PREFIX = "Hello, "


def greet(name: str) -> str:
    if not name:
        return wrap(PREFIX + "guest")
    return wrap(PREFIX + name)
