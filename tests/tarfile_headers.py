"""Compile tarfile's installed checksum routine and compare it with CPython."""
import inspect
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

from django_catalog_sites import compile_native


def check(work):
    entry = work / "main.py"
    entry.write_text("import struct\nimport binascii\ntry:\n    import zlib\n    crc32 = zlib.crc32\nexcept ImportError:\n    crc32 = binascii.crc32\n" + inspect.getsource(tarfile.calc_chksums) + """
def controls():
    import posixpath
    from io import BytesIO
    stream = BytesIO(b"abc\\nxyz")
    print(stream.readline())
    target = bytearray(5)
    print((stream.readinto(target), bytes(target)))
    stream.seek(9)
    print((stream.read(), stream.tell(), stream.write(b"hi"), stream.getvalue()))
    print((stream.seek(-3, 2), stream.truncate(), stream.read1()))
    stream.close()
    print(stream.closed)
    try:
        stream.tell()
    except ValueError as err:
        print(str(err))
    for name in [".archive", "..hidden.tar.gz", "a.b/", "x.y/...", "é.", b"\\xff.tgz"]:
        print((posixpath.splitext(name), posixpath.splitdrive(name)))
    try:
        import zlib
    except ImportError:
        raise
    first = crc32(b"1234")
    print(binascii.crc32(b"1234") == first)
    print(zlib.crc32(bytearray(b"56789"), first))
    print(zlib.crc32(b"", -1))
    print(zlib.crc32(b"payload", -1267650600228229401496703205393))
    header = b"\\x80\\xff\\x01\\x00" * 128
    print(calc_chksums(header))
    print(calc_chksums(header + b"trailing data"))
    word = struct.Struct(">H")
    print(word.unpack_from(bytearray(b"abcd"), -2))
    print(struct.unpack_from("<H", b"abcd", offset=1))
    for offset in [-5, -1, 3, 5]:
        try:
            word.unpack_from(b"abcd", offset)
        except struct.error as exc:
            print(str(exc))

controls()
""")
    binary = work / "headers"
    compile_native(entry, binary, None)
    assert subprocess.check_output([binary]) == subprocess.check_output([sys.executable, entry])


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
