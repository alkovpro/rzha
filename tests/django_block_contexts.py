"""Differential tests for Django's template inheritance block queues."""
import argparse
import inspect
from pathlib import Path
import shutil
import tempfile

from django.template.loader_tags import BlockContext
from django_catalog_sites import FIXTURES, compile_native
from numbered_matrix import compare_numbered


def check(work, options):
    cls = "class BlockContext:\n" + "".join(inspect.getsource(getattr(BlockContext, method))
        for method in ("__init__", "add_blocks", "pop", "push", "get_block"))
    (work / "blocks.py").write_text("from _collections import defaultdict\n" + cls)
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_block_contexts.py", entry)
    binary = work / "django-block-contexts"
    compile_native(entry, binary, options.baseline, optimized=True)
    oracle = work / "oracle.py"
    oracle.write_text(entry.read_text().replace("from blocks import", "from django.template.loader_tags import"))
    compare_numbered(binary, oracle, options.save)
    print("300,000 Django template block queue cases and default factory controls matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
