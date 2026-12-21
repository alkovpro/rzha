"""Compare native Future callbacks and asyncio's accelerated class replacement with CPython."""
import argparse
import ast
import asyncio
from asyncio import base_futures, futures
import concurrent.futures
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django_catalog_sites import FIXTURES, compile_native


def sources(package, module, classes):
    (package / module).write_text(
        "from builtins import TimeoutError\n" + "\n".join(inspect.getsource(cls) for cls in classes))


def check(work, options):
    native = work / "native"
    native.mkdir()
    for name in ("asyncio", "concurrent"):
        (native / name).mkdir()
        (native / name / "__init__.py").touch()
    sources(native / "asyncio", "exceptions.py", (asyncio.CancelledError, asyncio.InvalidStateError))
    # The fixtures supply a loop explicitly or install a running loop.
    (native / "asyncio/events.py").write_text(
        "def get_event_loop_policy():\n    raise RuntimeError('unexpected policy lookup')\n")
    base = concurrent.futures._base
    sources(native / "concurrent", "futures.py", (base.Error, base.CancelledError, base.InvalidStateError))
    (native / "helpers.py").write_text(
        "import concurrent.futures\nfrom asyncio import exceptions\n" + "\n".join(
            inspect.getsource(f) for f in (base_futures.isfuture, futures._get_loop,
                                           futures._set_result_unless_cancelled,
                                           futures._convert_future_exc, futures._copy_future_state)))
    source = inspect.getsource(futures)
    dispatch = next(node for node in ast.parse(source).body if isinstance(node, ast.Try)
                    and isinstance(node.body[0], ast.Import) and node.body[0].names[0].name == "_asyncio")
    bridge = ("class Future:\n    pass\n"
              "def create(loop):\n    return Future(loop=loop)\n"
              "saved = Future\ninitial = Future()\n" + ast.get_source_segment(source, dispatch) + "\n")
    (native / "bridge.py").write_text(bridge)
    (work / "bridge.py").write_text(bridge)
    controls = (FIXTURES / "asyncio_future_controls.py").read_text()
    entry = native / "controls.py"
    entry.write_text(controls)
    control_exe = work / "future-controls"
    compile_native(entry, control_exe, options.baseline)
    expected_controls = subprocess.check_output([sys.executable, FIXTURES / "asyncio_future_controls.py"])
    assert subprocess.check_output([control_exe]) == expected_controls
    for name in ("django_asyncio_futures", "django_asyncio_future_copy"):
        fixture = (FIXTURES / f"{name}.py").read_text()
        entry = native / "main.py"
        entry.write_text(fixture)
        binary = work / name
        compile_native(entry, binary, options.baseline, optimized=True)
        oracle = work / "oracle.py"
        oracle.write_text(fixture.replace("from helpers import", "from asyncio.futures import"))
        replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
        saved = options.save / name if options.save else None
        if saved:
            saved.mkdir(parents=True, exist_ok=True)
            shutil.copy2(binary, saved / name)
            if name == "django_asyncio_futures":
                shutil.copy2(control_exe, saved / control_exe.name)
                (saved / "controls.out").write_bytes(expected_controls)
                replay.extend(['./future-controls > "$out"', 'cmp controls.out "$out"'])
        for group in range(10):
            data = "".join(f"request-{i}\n" for i in range(group * 3750, (group + 1) * 3750)).encode()
            expected = subprocess.check_output([sys.executable, oracle], input=data)
            actual = subprocess.check_output([binary], input=data)
            assert len(expected.splitlines()) == 30_000
            if actual != expected:
                for pair in zip(actual.splitlines(), expected.splitlines(), strict=True):
                    assert pair[0] == pair[1], pair
                raise AssertionError("different output")
            if saved:
                (saved / f"{group}.in").write_bytes(data)
                (saved / f"{group}.out").write_bytes(expected)
                replay.extend([f'./{name} < {group}.in > "$out"', f'cmp {group}.out "$out"'])
        if saved:
            (saved / "replay.sh").write_text("\n".join(replay) + "\n")
        print(f"{name}: 300,000 native results matched CPython", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
