"""Exercise the actual enum conversions in Django's socket dependency."""
import argparse
import ast
import inspect
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile

from django_catalog_sites import FIXTURES, compile_native


def check(work, opts):
    source = Path(socket.__file__).read_text()
    calls = [ast.get_source_segment(source, n) for n in ast.parse(source).body
             if isinstance(n, ast.Expr) and isinstance(n.value, ast.Call)
             and isinstance(n.value.func, ast.Attribute) and n.value.func.attr == "_convert_"]
    assert len(calls) == 4
    (work / "constants.py").write_text("from enum import IntEnum, IntFlag\nfrom _socket import *\n"
                                       + "\n".join(calls) + "\n")
    (work / "converter.py").write_text(inspect.getsource(socket._intenum_converter))
    fixture = (FIXTURES / "socket_enum_values.py").read_text()
    entry = work / "entry.py"
    entry.write_text(fixture)
    binary = work / "socket-enums"
    compile_native(entry, binary, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from constants import", "from socket import")
                      .replace("from converter import", "from socket import"))
    controls = work / "intflag-controls"
    control = FIXTURES / "intflag_controls.py"
    compile_native(control, controls, opts.baseline)
    expected_controls = subprocess.check_output([sys.executable, control])
    assert subprocess.check_output([controls]) == expected_controls
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        for exe in (binary, controls):
            shutil.copy2(exe, opts.save / exe.name)
        (opts.save / "controls.expected").write_bytes(expected_controls)
        replay.extend(['./intflag-controls > "$out"', 'cmp controls.expected "$out"'])
    for group in range(15):
        numbers = range(-5000 + group * 5000, group * 5000)
        data = "".join(f"{i}\n" for i in numbers).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 20_000
        for i, (got, want) in enumerate(zip(actual.splitlines(), expected.splitlines(), strict=True)):
            assert got == want, (numbers[i // 4], i % 4, want, got)
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./socket-enums < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 installed socket enum conversions matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch).resolve(), parser.parse_args())
