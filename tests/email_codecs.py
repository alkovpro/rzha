"""Compare binary and text operations used by email.message and email.header."""
import binascii
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    entry = work / "main.py"
    lines = [binascii.b2a_uu(bytes(range(n)), backtick=backtick)
             for n in range(46) for backtick in (False, True)]
    lines.extend([b"", b"!", b"!\xff", b"!   !", b" \n", b"!\r!", b"~`"])
    entry.write_text("import binascii\nimport re\n" + """
def decode(line):
    try:
        print(binascii.a2b_uu(line))
    except binascii.Error as e:
        print(str(e))
""" + f"for line in {lines!r}:\n    decode(line)\n" + r'''
for pattern in [r"([ \t]+)", "(a)?b", "|é"]:
    print(re.split(pattern, "éb ab", maxsplit=2, flags=re.I))
''')
    payloads = [bytes(range(256)), b".", b".\n.\r\n", b"a \t\r\n", b"_=20=3d==", b"=\rignore\n=Q="]
    payloads += [b"x" * n + tail for n in range(72, 78) for tail in (b"", b" ", b"\r\n", b"\xff")]
    entry.write_text(entry.read_text() + f"for raw in {payloads!r}:\n" + """
    for header in [False, True]:
        print(binascii.a2b_qp(raw, header=header))
        for text in [True, False]:
            for tabs in [True, False]:
                print(binascii.b2a_qp(raw, istext=text, header=header, quotetabs=tabs))
""")
    binary = work / "email-codecs"
    compile_native(entry, binary, None)
    assert subprocess.check_output([binary]) == subprocess.check_output([sys.executable, entry])


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
