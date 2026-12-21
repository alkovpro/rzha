"""Compare Django's PostGIS raster field packing with CPython."""
import argparse
import ast
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from django_call_sites import ROOT


def check(work, opts):
    module = ROOT / "contrib/gis/db/backends/postgis/pgraster.py"
    text = module.read_text()
    funcs = [ast.get_source_segment(text, n) for n in ast.parse(text).body
             if isinstance(n, ast.FunctionDef) and n.name in ("pack", "unpack")]
    assert len(funcs) == 2
    consts = ast.parse((module.parent / "const.py").read_text())
    header = next(ast.literal_eval(n.value) for n in consts.body if isinstance(n, ast.Assign)
                  and any(isinstance(target, ast.Name) and target.id == "POSTGIS_HEADER_STRUCTURE" for target in n.targets))
    (work / "raster.py").write_text("import struct\n" + "\n".join(funcs) + f"\nheader = {header!r}\n")
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_raster_structs.py", entry)
    binary = work / "django-raster-structs"
    compile_native(entry, binary, opts.baseline, optimized=True)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
    for group in range(10):
        data = "".join(f"{i}\n" for i in range(group*2500, (group+1)*2500)).encode()
        expected = subprocess.check_output([sys.executable, entry], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 30_000
        assert actual == expected, group
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-raster-structs < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay)+"\n")
    print("300,000 PostGIS raster and network word cases matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
