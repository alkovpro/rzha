"""Compare Django's generated related-model order accessors using an in-memory manager."""
import argparse
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django.db.models.base import make_foreign_order_accessors, method_get_order, method_set_order
from django_catalog_sites import FIXTURES, compile_native


def check(work, opts):
    functions = (method_get_order, method_set_order, make_foreign_order_accessors)
    (work / "accessors.py").write_text(
        "from functools import partialmethod\n" + "\n".join(inspect.getsource(f) for f in functions)
    )
    fixture = (FIXTURES / "django_order_accessors.py").read_text()
    entry = work / "main.py"
    entry.write_text(fixture)
    binary = work / "django-order-accessors"
    compile_native(entry, binary, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from accessors import", "from django.db.models.base import"))
    controls = work / "partialmethod-controls"
    compile_native(FIXTURES / "partialmethod_controls.py", controls, opts.baseline)
    expected_controls = subprocess.check_output([sys.executable, FIXTURES / "partialmethod_controls.py"])
    assert subprocess.check_output([controls]) == expected_controls
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        for exe in (binary, controls):
            shutil.copy2(exe, opts.save / exe.name)
        (opts.save / "controls.out").write_bytes(expected_controls)
        replay.extend(['./partialmethod-controls > "$out"', 'cmp controls.out "$out"'])
    for group in range(15):
        data = "".join(f"parent-{i}\n" for i in range(group * 5000, (group + 1) * 5000)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 20_000
        assert actual == expected
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-order-accessors < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django related-model accessor scenarios matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
