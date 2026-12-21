"""Exercise concurrent.futures' source-level lazy export of executor classes."""
import argparse
import concurrent.futures
import inspect
from pathlib import Path
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from numbered_matrix import compare_numbered


def check(work, options):
    package = work / "executors"
    package.mkdir()
    (package / "__init__.py").write_text(inspect.getsource(concurrent.futures.__getattr__))
    for module, kind in (("thread", "ThreadPoolExecutor"), ("process", "ProcessPoolExecutor")):
        (package / f"{module}.py").write_text(f"print({module!r})\nclass {kind}:\n    pass\n")
    entry = work / "main.py"
    entry.write_text((FIXTURES / "asyncio_lazy_executors.py").read_text())
    binary = work / "asyncio-lazy-executors"
    compile_native(entry, binary, options.baseline, optimized=True)
    compare_numbered(binary, entry, options.save)
    print("300,000 lazy module attribute lookups matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
