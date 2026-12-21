"""Compare asyncio's outgoing TLS buffer handling with CPython and OpenSSL."""
import _ssl
import argparse
import inspect
from asyncio.sslproto import SSLProtocol
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from django_tls_messages import openssl_library_dirs


def check(work, opts):
    (work / "protocol.py").write_text("class Protocol:\n" + inspect.getsource(SSLProtocol._process_outgoing))
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_tls_buffers.py", entry)
    binary = work / "django-tls-buffers"
    compile_native(entry, binary, opts.baseline, optimized=True, library_dirs=openssl_library_dirs())
    oracle = work / "oracle.py"
    oracle.write_text(entry.read_text().replace("from protocol import Protocol", "from asyncio.sslproto import SSLProtocol as Protocol"))
    controls = work / "controls.py"
    shutil.copyfile(FIXTURES / "tls_resource_controls.py", controls)
    if hasattr(_ssl, "RAND_pseudo_bytes"):
        with controls.open("a") as f:
            f.write("\nfrom _ssl import RAND_pseudo_bytes\nfor n in (0, 1, 32):\n"
                    "    data, strong = RAND_pseudo_bytes(n)\n    print((len(data), strong))\n")
    control_binary = work / "tls-controls"
    compile_native(controls, control_binary, opts.baseline, library_dirs=openssl_library_dirs())
    expected = subprocess.check_output([sys.executable, controls])
    assert subprocess.check_output([control_binary]) == expected
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT""", './tls-controls > "$out"', 'cmp controls.out "$out"']
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        for exe in (binary, control_binary):
            shutil.copy2(exe, opts.save / exe.name)
        (opts.save / "controls.out").write_bytes(expected)
    for group in range(10):
        data = "".join(f"record-{i:04x}-é\n" for i in range(group*750, (group+1)*750)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 30_000
        assert actual == expected, group
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-tls-buffers < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay)+"\n")
    print("300,000 asyncio outgoing TLS buffer cases and SSL context controls matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
