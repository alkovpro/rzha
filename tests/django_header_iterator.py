"""Compare Django's real generator for Content-Type parameters with CPython."""
import argparse
import inspect
from itertools import product
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django.utils.http import _parseparam
from django_catalog_sites import FIXTURES, compile_native
from django_command_output import messages


def check(work, opts):
    assert django.get_version() == "5.2.15"
    (work / "parameters.py").write_text(inspect.getsource(_parseparam))
    entry = work / "entry.py"
    fixture = (FIXTURES / "django_header_iterator.py").read_text()
    entry.write_text(fixture)
    exe = work / "django-header-iterator"
    compile_native(entry, exe, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from parameters import", "from django.utils.http import"))
    controls = work / "iterator-controls"
    control = FIXTURES / "iterator_controls.py"
    compile_native(control, controls, opts.baseline)
    expected_controls = subprocess.check_output([sys.executable, control])
    assert subprocess.check_output([controls]) == expected_controls
    types = ["Text/Plain", "text/HTML", "application/JSON", "multipart/form-data", "image/svg+xml"]
    names = ["charset", "boundary", "filename", "profile", "x-mode"]
    catalog = messages()
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        for binary in (exe, controls):
            shutil.copy2(binary, opts.save / binary.name)
        (opts.save / "controls.expected").write_bytes(expected_controls)
        replay.extend(['./iterator-controls > "$out"', 'cmp controls.expected "$out"'])
    for group in range(15):
        rows = []
        for i in range(100 * group, 100 * (group + 1)):
            value = f"{i}-{catalog[i % len(catalog)]}"
            escaped = value.replace("\\", "\\\\").replace('"', '\\"')
            for media, name, field, tail in product(types, names,
                    [value, f'"{escaped};x"', f'"{escaped}\\";y"', f'"{escaped}'],
                    ["", "; duplicate=1; duplicate=2; "]):
                rows.append(f"{media}; {name}={field}{tail}")
        assert len(set(rows)) == 20_000
        data = ("\n".join(rows) + "\n").encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([exe], input=data)
        for row, want, got in zip(rows, expected.splitlines(), actual.splitlines(), strict=True):
            assert want == got, (row, want, got)
        assert expected == actual
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-header-iterator < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django header parameter streams matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch).resolve(), parser.parse_args())
