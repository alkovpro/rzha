"""Cross-read native and CPython marshal data on the full-import target."""
import ast
import marshal
import subprocess
import sys
import tempfile
from pathlib import Path

from django_catalog_sites import compile_native


def check(work):
    shared = ["shared"]
    values = [None, True, False, 0, -2147483648, 2147483648,
              -(2**158 + 1), 2**367 + 31, -1.5, "λ雪", b"\0\xff",
              ("tuple", [1, 2]), {"k": shared, "other": shared}, {1, 3},
              frozenset(["a", "b"]), tuple(range(260))]
    entry = work / "main.py"
    records = [marshal.dumps(v, version) for version in (2, 3, 4) for v in values]
    # Every output line is a native encoding of an input produced by CPython.
    entry.write_text("import marshal\n" + f"blobs = {records!r}\n" + """
for data in blobs:
    obj = marshal.loads(data)
    print(list(marshal.dumps(obj)))
def check_refs():
    shared = [1]
    c = marshal.loads(marshal.dumps((shared, shared)))
    print(c[0] is c[1])
    for bad in [b"", b"i", b"?", b"r\\xff\\xff\\xff\\x7f"]:
        try:
            marshal.loads(bad)
        except (EOFError, ValueError) as exc:
            print(type(exc).__name__)
check_refs()
from io import BytesIO
def streams():
    for blob in blobs:
        f = BytesIO(blob + b"Nend")
        first = marshal.load(f)
        print((f.tell() == len(blob), first == marshal.loads(blob), marshal.load(f), f.read()))
    try:
        marshal.load(BytesIO(b"i"))
    except EOFError:
        print("short stream")
streams()
""")
    binary = work / "marshal-data"
    compile_native(entry, binary, None)
    lines = subprocess.check_output([binary], text=True).splitlines()
    assert [marshal.loads(bytes(ast.literal_eval(s))) for s in lines[:len(records)]] == values * 3
    expected = subprocess.check_output([sys.executable, entry], text=True).splitlines()
    assert lines[len(records):] == expected[len(records):]


if __name__ == "__main__" and sys.version_info[:2] == (3, 11):
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
