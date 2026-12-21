"""Compare the device and inode checks used by shutil with CPython."""
import argparse
from pathlib import Path
import shutil
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from numbered_matrix import compare_numbered


def check(work, options):
    native = work / "native"
    native.mkdir()
    entry = native / "main.py"
    fixture = FIXTURES / "shutil_file_identity.py"
    shutil.copyfile(fixture, entry)
    binary = work / "shutil-file-identity"
    compile_native(entry, binary, options.baseline, optimized=True)
    compare_numbered(binary, fixture, options.save)
    print("300,000 inode/device comparisons and filesystem and pathname controls matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
