"""Compare base64 stream decoding and strict decoding with the target stdlib."""
import argparse
import base64
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django_catalog_sites import FIXTURES, compile_native


def check(work, opts):
    (work / "decoder.py").write_text("import binascii\n" + inspect.getsource(base64.decode))
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_base64_streams.py", entry)
    binary = work / "django-base64-streams"
    compile_native(entry, binary, opts.baseline, optimized=True)
    oracle = work / "oracle.py"
    oracle.write_text(entry.read_text().replace("from decoder import decode", "from base64 import decode"))
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
    for group in range(10):
        # Vary the leading digits as well as the trailing payload so truncated
        # messages cover every base64 alignment.
        data = "".join(f"{i:05x}"[::-1] + "a" * (i % 3) + "\n" for i in range(group*2500, (group+1)*2500)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 30_000
        assert actual == expected, group
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-base64-streams < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay)+"\n")
    print("300,000 base64 stream and strict-decoding cases matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
