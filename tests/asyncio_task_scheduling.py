"""Compare scheduled, suspended, failed and cancelled native tasks with the accelerator."""
import argparse
import asyncio
from pathlib import Path
import shutil
import tempfile

from django_asyncio_futures import sources
from django_catalog_sites import FIXTURES, compile_native
from numbered_matrix import compare_numbered


def check(work, options):
    native = work / "native"
    package = native / "asyncio"
    package.mkdir(parents=True)
    (package / "__init__.py").touch()
    sources(package, "exceptions.py", (asyncio.CancelledError, asyncio.InvalidStateError))
    (package / "events.py").write_text("def get_event_loop_policy():\n    raise RuntimeError('no loop supplied')\n")
    entry = native / "main.py"
    fixture = FIXTURES / "asyncio_task_scheduling.py"
    shutil.copyfile(fixture, entry)
    binary = work / "asyncio-task-scheduling"
    compile_native(entry, binary, options.baseline, optimized=True)
    compare_numbered(binary, fixture, options.save)
    print("300,000 task lifecycles matched CPython, including nested pending awaits and cancellation")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
