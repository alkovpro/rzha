"""Compare the native primitives used by urllib.parse, ipaddress and pathlib."""
import inspect
import ipaddress
from pathlib import Path
import subprocess
import sys
import tempfile
import unicodedata
from urllib.parse import _checknetloc

from django_catalog_sites import compile_native


def check(work):
    entry = work / "main.py"
    entry.write_text("""
from operator import attrgetter
import re
import sys
import unicodedata
""" + inspect.getsource(_checknetloc) + inspect.getsource(ipaddress._count_righthand_zero_bits) + """
class Node:
    def __init__(self, value):
        self.value = value

def controls():
    node = Node(Node(13))
    print(attrgetter("value.value")(node))
    print(attrgetter("value", "value")(node.value))
    for n in [0, 1, -5, 128, 340282366920938463463374607431768211456]:
        print((n.bit_length(), int.bit_length(-n), _count_righthand_zero_bits(n, 128)))
    for name in ["example.org", "é", "example／host", "e℀host", "a？b", "foo:bar"]:
        try:
            _checknetloc(name)
            print("ok")
        except ValueError as error:
            print(str(error))
    for host in ["v1.x", "vF.f", "xv1.x", "v1.", "v1.x\\n"]:
        print(bool(re.match(r"\\Av[a-fA-F0-9]+\\..+\\Z", host)))
    print((b"".isascii(), bytearray(b"\\x80").isascii()))

controls()
for sample in sys.stdin.read().split("\\0"):
    for form in ["NFC", "NFD", "NFKC", "NFKD"]:
        print(unicodedata.normalize(form, sample))
""")
    binary = work / "url-components"
    compile_native(entry, binary, None)
    samples = ["A\u030a\u0301", "a\u0315\u0300", "A\u0305\u030a",
               "\u0315\u0300", "\u1100\u1161\u11a8", "\uac00\u11a8", "x℀²"]
    samples.extend(c for cp in range(sys.maxunicode + 1)
                   if unicodedata.decomposition(c := chr(cp)) or 0xAC00 <= cp < 0xAC00 + 11172)
    data = "\0".join(samples).encode()
    expected = subprocess.check_output([sys.executable, entry], input=data)
    actual = subprocess.check_output([binary], input=data)
    assert actual == expected, "native URL controls or normalization output differs"


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
