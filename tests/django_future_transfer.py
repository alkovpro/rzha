"""Compare asyncio's propagation of completion into a concurrent future."""
import argparse
import asyncio.futures
import concurrent.futures
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django_catalog_sites import FIXTURES, compile_native


def check(work, opts):
    native = work / "native"
    native.mkdir()
    pkg = native / "concurrent"
    pkg.mkdir()
    (pkg / "__init__.py").touch()
    base = concurrent.futures._base
    (pkg / "futures.py").write_text("from builtins import TimeoutError\n" + "\n".join(
        inspect.getsource(cls) for cls in (base.Error, base.CancelledError, base.InvalidStateError)))
    (native / "exceptions.py").write_text("from builtins import TimeoutError\n" + "\n".join(
        inspect.getsource(cls) for cls in (asyncio.CancelledError, asyncio.InvalidStateError)))
    (native / "bridge.py").write_text(
        "import concurrent.futures\nimport exceptions\n" + "\n".join(
            inspect.getsource(f) for f in (asyncio.futures._convert_future_exc,
                                           asyncio.futures._set_concurrent_future_state))
    )
    fixture = (FIXTURES / "django_future_transfer.py").read_text()
    entry = native / "main.py"
    entry.write_text(fixture)
    binary = work / "django-future-transfer"
    compile_native(entry, binary, opts.baseline, optimized=True)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from bridge import", "from asyncio.futures import"))
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
    for group in range(10):
        data = "".join(f"work-{i}\n" for i in range(group * 2500, (group + 1) * 2500)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 30_000
        assert actual == expected
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-future-transfer < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 asyncio concurrent future state transfers matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
