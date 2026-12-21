print("formatting initialized")
style = "brackets"
if style == "brackets":
    LEFT = "["
    RIGHT = "]"
else:
    LEFT = "<"
    RIGHT = ">"


def wrap(text: str) -> str:
    return LEFT + text + RIGHT
