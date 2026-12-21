def greet(name: str) -> str:
    prefix = "Hello, "
    message = prefix + name
    return message + "!"


def announce(name: str) -> str:
    print("Preparing " + name)
    return greet(name)


person = "world"
person = person + " 🌍"
print(announce(person))
announce("Rust")
