"""Compare wrapped filter registration and invocation with installed Django."""
import argparse
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django.template.library import Library
from django_catalog_sites import FIXTURES, compile_native


def check(work, opts):
    source = "from inspect import unwrap\nclass Library:\n" + "\n".join(
        inspect.getsource(f) for f in (Library.__init__, Library.filter, Library.filter_function))
    (work / "registry.py").write_text(source)
    fixture = (FIXTURES / "django_filter_wrappers.py").read_text()
    entry = work / "main.py"
    entry.write_text(fixture)
    exe = work / "django-filter-wrappers"
    compile_native(entry, exe, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from registry import Library", "from django.template.library import Library"))
    control = FIXTURES / "unwrap_controls.py"
    controls = work / "unwrap-controls"
    compile_native(control, controls, opts.baseline)
    expected_controls = subprocess.check_output([sys.executable, control])
    assert subprocess.check_output([controls]) == expected_controls
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        for binary in [exe, controls]:
            shutil.copy2(binary, opts.save / binary.name)
        (opts.save / "controls.expected").write_bytes(expected_controls)
        replay.extend(['./unwrap-controls > "$out"', 'cmp controls.expected "$out"'])
    for group in range(15):
        data = "".join(f"filter-{i}-value\n" for i in range(group*1000, (group+1)*1000)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([exe], input=data)
        assert len(expected.splitlines()) == 20_000
        for a, b in zip(expected.splitlines(), actual.splitlines(), strict=True):
            assert a == b, (a, b)
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-filter-wrappers < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django filter registrations and results matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
