"""Compare the GNU Readline state used by cmd.Cmd and pdb on Linux."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


if __name__ == "__main__" and sys.platform == "linux":
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        entry = root / "main.py"
        entry.write_text("""
import readline

def complete(text, index):
    return text

def run():
    print(readline.get_completer())
    readline.set_completer(complete)
    print(readline.get_completer() is complete)
    print(readline.get_completer()("prefix", 0))
    try:
        readline.set_completer(3)
    except TypeError as error:
        print(str(error))
    print(readline.get_completer() is complete)
    readline.set_completer()
    print(readline.get_completer())
    print(repr(readline.get_completer_delims()))
    readline.set_completer_delims(" ,/")
    print(readline.get_completer_delims())
    print(readline.parse_and_bind("tab: complete"))
    print(repr(readline.get_line_buffer()))
    readline.insert_text("one")
    readline.insert_text(" two")
    print(readline.get_line_buffer())

run()
""")
        binary = root / "readline"
        compile_native(entry, binary, None)
        actual = subprocess.check_output([binary])
        expected = subprocess.check_output([sys.executable, entry])
        assert actual == expected, (actual, expected)
