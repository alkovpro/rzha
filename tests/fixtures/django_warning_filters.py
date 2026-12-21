import sys
from filter_source import filterwarnings, select_action


def configure(filterwarnings):
    filterwarnings(
        "ignore", r"^(call|return)\s", UserWarning, r"^django\.(db|contrib)\."
    )
    filterwarnings("error", r"^(assign|import)", Warning, r"^django\.")
    filterwarnings("always", r"^functiondef", ResourceWarning)
    filterwarnings("ignore", category=Warning, lineno=17)


def run(text):
    for row in text.splitlines():
        module, lineno, kind, message = row.split("\t")
        category = UserWarning if kind == "user" else ResourceWarning
        action = select_action(message, category, module, int(lineno))
        if action == "ignore" or action == "error":
            print(action)
        else:
            print("emit")


configure(filterwarnings)
run(sys.stdin.read())
