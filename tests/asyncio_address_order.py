"""Compare asyncio's native Happy Eyeballs address ordering against CPython."""
import argparse
from asyncio.base_events import _interleave_addrinfos
import inspect
from pathlib import Path
import shutil
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from numbered_matrix import compare_numbered


def check(work, options):
    native = work / "native"
    native.mkdir()
    (native / "collections.py").write_text("from _collections import OrderedDict\n")
    (native / "addresses.py").write_text(
        "import collections\nimport itertools\n" + inspect.getsource(_interleave_addrinfos))
    entry = native / "main.py"
    shutil.copyfile(FIXTURES / "asyncio_address_order.py", entry)
    binary = work / "asyncio-address-order"
    compile_native(entry, binary, options.baseline, optimized=True)
    oracle = work / "oracle.py"
    oracle.write_text(entry.read_text().replace("from addresses import", "from asyncio.base_events import"))
    compare_numbered(binary, oracle, options.save)
    print("300,000 address orderings, iterator controls and target clock metadata matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
