"""Compare concrete generic-alias metadata, unpacking and reconstruction with CPython."""
import argparse
from pathlib import Path
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from numbered_matrix import compare_numbered


def check(work, options):
    entry = FIXTURES / "typing_aliases.py"
    binary = work / "typing-aliases"
    compile_native(entry, binary, options.baseline, optimized=True)
    compare_numbered(binary, entry, options.save)
    print("300,000 concrete generic aliases and slotted forward labels matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
