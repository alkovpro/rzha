"""Command declaration shared by CPython and the positional CLI builder."""
import argparse
from pathlib import Path
import sys

from catalog import validate_file

parser = argparse.ArgumentParser(prog="catalog-validate", description="Validate a JSON product catalog.", allow_abbrev=False)
parser.add_argument("catalog", type=Path, help="path to the UTF-8 JSON file")
command = validate_file

if __name__ == "__main__":
    sys.exit(command(**vars(parser.parse_args())))
