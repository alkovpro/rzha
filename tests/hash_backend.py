"""Compare compiled calls to the target's OpenSSL-backed hashing API."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    import _hashlib
    import _md5, _sha1, _sha256, _sha512, _sha3

    entry = work / "main.py"
    entry.write_text("""
import _hashlib as _hashopenssl

def compare(a, b):
    try:
        print(_hashopenssl.compare_digest(a, b))
    except TypeError as err:
        print(str(err))

def check(h, xof):
    print((h.name, h.block_size, h.digest_size))
    copy = h.copy()
    h.update(bytearray(b"abc"))
    if xof:
        print((copy.hexdigest(0), copy.digest(27), h.hexdigest(61)))
    else:
        print((copy.hexdigest(), copy.digest(), h.hexdigest()))
    copy.update(b"other")
    h.update(b"more")
    if xof:
        print((copy.hexdigest(7), h.digest(50)))
    else:
        print((copy.hexdigest(), h.digest()))

for a in [b"", b"abc", bytearray(b"ab"), "", "abc", "é", 42]:
    for b in [b"", b"abc", bytearray(b"ab"), "", "abc", "é", 42]:
        compare(a, b)

print(type(_hashopenssl.openssl_sha256).__name__)
for algo in ["sha256", "md5", "sha3_512", _hashopenssl.openssl_sha256]:
    for key in [b"", b"k", b"A" * 200]:
        check(_hashopenssl.hmac_new(key, None, algo), False)
        print(_hashopenssl.hmac_digest(key, bytearray(b"abc"), algo))
for size in [1, 16, 31, 32, 100]:
    print(_hashopenssl.pbkdf2_hmac("sha256", b"a\\x00b", b"salt", 7, size))
    print(_hashopenssl.scrypt(b"pw", salt=b"salt", n=16, r=8, p=1, dklen=size))

""" + "".join(
        f"check(_hashopenssl.{key}(string=b'input', usedforsecurity=False), {key.startswith('openssl_shake')})\n"
        for key in sorted(dir(_hashlib))
        if key.startswith("openssl_") and callable(getattr(_hashlib, key))
    ) + "".join(
        f"check(_hashopenssl.new({name!r}), {name.startswith('shake')})\n"
        for name in sorted(_hashlib.openssl_md_meth_names)
    ))
    with entry.open("a") as f:
        for module in [_md5, _sha1, _sha256, _sha512, _sha3]:
            f.write(f"import {module.__name__}\n")
            for alg in sorted(dir(module)):
                if alg.islower() and not alg.startswith("_") and callable(getattr(module, alg)):
                    f.write(f"check({module.__name__}.{alg}(b'input'), {alg.startswith('shake')})\n")
        f.write("from _blake2 import blake2b, blake2s\n")
        for alg in ["blake2b", "blake2s"]:
            for size in [1, 16, 18, 32]:
                for n in [0, 63, 64, 127, 128, 129, 1025]:
                    f.write(f"check({alg}(b'A' * {n}, digest_size={size}, key=b'key', salt=b'salt', person=b'person', fanout=2, depth=3, leaf_size=12345678, node_offset=281474976710654, node_depth=1, inner_size=16, last_node=True), False)\n")
    binary = work / "hash-backend"
    compile_native(entry, binary, None)
    reference = subprocess.check_output([sys.executable, entry])
    generated = subprocess.check_output([binary])
    assert generated == reference, next(
        ((a, b) for a, b in zip(generated.splitlines(), reference.splitlines()) if a != b),
        (len(generated), len(reference)),
    )


if __name__ == "__main__" and sys.platform == "linux":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
