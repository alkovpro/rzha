"""Compare native stack display and source-cache invalidation with asyncio."""
import argparse
from asyncio import base_tasks
import inspect
from pathlib import Path
import shutil
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from numbered_matrix import compare_numbered


def check(work, options):
    (work / "task_stack.py").write_text(
        "import linecache\nimport traceback\n" + inspect.getsource(base_tasks._task_print_stack))
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "asyncio_task_stacks.py", entry)
    oracle = work / "oracle.py"
    oracle.write_text(entry.read_text().replace("from task_stack import", "from asyncio.base_tasks import"))
    binary = work / "asyncio-task-stacks"
    compile_native(entry, binary, options.baseline, optimized=True)
    compare_numbered(binary, oracle, options.save, isolated=True)
    print("300,000 asyncio task stack displays and file cache refreshes matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
