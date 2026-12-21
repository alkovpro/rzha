"""Compare native TextIOWrapper buffering and encoded Django management output."""
import argparse
from itertools import product
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django

from django_catalog_sites import FIXTURES, ROOT, class_slice, compile_native
from django_command_output import messages


def check(work, opts):
    assert django.get_version() == "5.2.15"
    (work / "output_slice.py").write_text(class_slice(
        ROOT / "core/management/base.py", "OutputWrapper", {"__init__", "write"}
    ))
    source = (FIXTURES / "django_text_output.py").read_text()
    entry = work / "entry.py"
    entry.write_text(source)
    binary = work / "django-text-output"
    compile_native(entry, binary, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(source.replace("from output_slice import", "from django.core.management.base import"))
    rows = [f"{msg}\t{suffix}\t{ending}\t{style}" for msg, suffix, ending, style
            in product(messages(), range(5), range(5), range(3))]
    assert len(set(rows)) == 15_000
    data = ("\n".join(rows) + "\n").encode()
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
        (opts.save / "input").write_bytes(data)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp -d)', """trap 'rm -rf "$tmp"' EXIT"""]
    controls = FIXTURES / "text_output_controls.py"
    control_bin = work / "text-output-controls"
    compile_native(controls, control_bin, opts.baseline)
    expected = subprocess.check_output([sys.executable, controls, work / "file"], input=b"")
    assert subprocess.check_output([control_bin, work / "file"], input=b"") == expected
    if opts.save:
        shutil.copy2(control_bin, opts.save / control_bin.name)
        (opts.save / "controls.expected").write_bytes(expected)
        replay.extend(['./text-output-controls "$tmp/file" < /dev/null > "$tmp/output"',
                       'cmp controls.expected "$tmp/output"'])
    for mode in range(20):
        args = [work / "file", str(mode)]
        expected = subprocess.check_output([sys.executable, oracle, *args], input=data)
        actual = subprocess.check_output([binary, *args], input=data)
        for row, want, got in zip(rows, expected.splitlines(), actual.splitlines(), strict=True):
            assert want == got, (mode, row, want, got)
        assert expected == actual
        if opts.save:
            (opts.save / f"{mode}.expected").write_bytes(expected)
            replay.extend([f'./django-text-output "$tmp/file" {mode} < input > "$tmp/output"',
                           f'cmp {mode}.expected "$tmp/output"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django text-buffering cases matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--baseline", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch), parser.parse_args())
