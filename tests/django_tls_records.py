"""Compare certificate validation, native sessions and TLS record transfers."""
import argparse
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from django_tls_messages import openssl_library_dirs


def check(work, opts):
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "tls_handshake.py", entry)
    binary = work / "django-tls-records"
    compile_native(entry, binary, opts.baseline, optimized=True, library_dirs=openssl_library_dirs())
    cert, key = (work / name for name in ("cert.pem", "key.pem"))
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "3650",
                    "-subj", "/CN=localhost", "-addext", "subjectAltName=DNS:localhost",
                    "-keyout", key, "-out", cert], check=True, capture_output=True)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        for f in (cert, key, binary):
            shutil.copy2(f, opts.save / f.name)
    for group in range(10):
        data = "".join(f"record-{i:06x}-é\n" for i in range(group*7500,(group+1)*7500)).encode()
        expected = subprocess.check_output([sys.executable, entry, cert, key], input=data)
        actual = subprocess.check_output([binary, cert, key], input=data)
        assert len(expected.splitlines()) == 30_005
        assert expected == actual, group
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-tls-records cert.pem key.pem < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay)+"\n")
    print("300,000 TLS record transfers, peer verification and session controls matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
