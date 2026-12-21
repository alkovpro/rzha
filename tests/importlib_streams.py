"""Native raw streams and newline decoding used by importlib's Linux loader."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    entry = work / "main.py"
    entry.write_text("""
import _io
import _thread
import sys

def check(path):
    stream = _io.FileIO(path, "w+")
    print((type(stream) is _io.FileIO, stream.mode, stream.closefd))
    print(stream.write(b"payload"))
    print(stream.seek(0))
    with _io.FileIO(stream.fileno(), "rb", closefd=False) as shared:
        print((shared.read(), shared.closefd))
    print((stream.closed, stream.tell()))
    stream.close()
    with _io.open_code(path) as handle:
        print((handle.mode, handle.read()))
    for translate in [True, False]:
        d = _io.IncrementalNewlineDecoder(None, translate)
        for part in ["abc\\r", "", "\\ntext\\n", "\\r", "tail\\r"]:
            print((d.decode(part), d.getstate(), d.newlines))
        print((d.decode("", True), d.newlines))
        d.reset()
        d.setstate((b"", 1))
        print((d.decode("x"), d.newlines))
    print(_thread.get_native_id() > 0)
    print(_thread.get_native_id() == _thread.get_native_id())
check(sys.argv[1])
""")
    binary = work / "streams"
    compile_native(entry, binary, None)
    path = work / "stream.bin"
    expected = subprocess.check_output([sys.executable, entry, path])
    actual = subprocess.check_output([binary, path])
    assert actual == expected, (actual, expected)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
