"""Run identical subprocess cases through CPython and the generated executable."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
ENTRY = ROOT / "examples/catalog_cli/catalog_validate.py"


def compare(binary, packages, directory):
    base = {"sku": "79927398713", "title": "Café 雪", "stock": 7}
    cases = []

    def add(name, args, status):
        cases.append((name, args, status))

    def fixture(name, payload, status):
        path = name + ".json"
        data = payload if isinstance(payload, bytes) else json.dumps(payload, ensure_ascii=False).encode()
        (directory / path).write_bytes(data)
        add(name, [path], status)

    fixture("sample", ENTRY.with_name("catalog.json").read_bytes(), 0)
    fixture("unicode path 雪", [base], 0)
    fixture("empty", [], 0)
    fixture("leading zero SKU", [dict(base, sku="00", stock=0)], 0)
    fixture("large stock", [dict(base, stock=10**80)], 0)
    fixture("root", {}, 1)
    fixture("row", [42], 1)
    fixture("missing fields", [{}], 1)
    fixture("checksum", [dict(base, sku="79927398714")], 1)
    fixture("nonascii digits", [dict(base, sku="１２")], 1)
    fixture("nondigit", [dict(base, sku="01?")], 1)
    fixture("duplicate", [base, base], 1)
    fixture("blank title", [dict(base, title=" \t")], 1)
    fixture("missing stock", [{"title": "Tea", "sku": "00"}], 1)
    fixture("negative stock", [dict(base, stock=-1)], 1)
    fixture("boolean stock", [dict(base, stock=True)], 1)
    fixture("fraction stock", [dict(base, stock=1.5)], 1)
    fixture("broken JSON", b'{"a":', 1)
    fixture("invalid utf8", b'[{"title":"\xff"}]', 1)
    (directory / "folder").mkdir(exist_ok=True)
    (directory / "-catalog").write_bytes(b"[]")
    for args, status in [
        (["missing.json"], 1), (["folder"], 1), (["-h"], 0), (["--help"], 0), ([], 2),
        (["--unknown"], 2), (["sample.json", "empty.json"], 2), (["--unknown", "sample.json"], 2),
        (["sample.json", "--", "extra"], 2), (["--", "-catalog"], 0), (["--help=x"], 2),
        (["-1"], 1), (["--", "--help"], 1), (["-hh"], 0), (["-h=x"], 2),
    ]:
        add("args " + repr(args), args, status)

    records = []
    env = dict(os.environ, PYTHONPATH=str(packages), PYTHONDONTWRITEBYTECODE="1",
               LC_ALL="C.UTF-8", COLUMNS="80", NO_COLOR="1")
    for name, args, status in cases:
        def run(cmd, env):
            p = subprocess.run([*cmd, *args], cwd=directory, env=env, capture_output=True, timeout=10)
            return p.stdout, p.stderr, p.returncode
        expected = run([sys.executable, ENTRY], env)
        actual = run([binary], {"PATH": "", "LC_ALL": "C.UTF-8"})
        assert expected[2] == status and expected == actual, (name, expected, actual)
        records.append(dict(name=name, args=args, stdout=expected[0].hex(), stderr=expected[1].hex(), code=status))
    return records


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("binary", type=Path)
    p.add_argument("packages", type=Path)
    p.add_argument("--export", type=Path, help="write fixtures and Linux CPython results for runtime replay")
    args = p.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        dest = args.export or Path(temp)
        dest.mkdir(parents=True, exist_ok=True)
        records = compare(args.binary.resolve(), args.packages.resolve(), dest)
        if args.export:
            (dest / "expected.json").write_text(json.dumps(records, indent=2) + "\n")
        print(f"{len(records)} cases matched CPython {sys.version.split()[0]} on stdout, stderr and exit code.")
