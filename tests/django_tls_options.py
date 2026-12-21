"""Compare the target SSLContext.options descriptors against CPython."""
import argparse
import ssl
import ast
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django_catalog_sites import FIXTURES, compile_native
from django_tls_messages import openssl_library_dirs


def check(work, opts):
    source = inspect.getsource(ssl)
    conversion = next(n for n in ast.parse(source).body if isinstance(n, ast.Expr)
                      and isinstance(n.value, ast.Call) and n.value.args
                      and isinstance(n.value.args[0], ast.Constant) and n.value.args[0].value == "Options")
    prop = ssl.SSLContext.options
    (work / "binding.py").write_text(
        "import _ssl\nfrom _ssl import _SSLContext\nfrom enum import IntFlag as _IntFlag\n"
        + ast.get_source_segment(source, conversion) + "\nclass SSLContext(_SSLContext):\n"
        + inspect.getsource(prop.fget) + inspect.getsource(prop.fset)
    )
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_tls_options.py", entry)
    binary = work / "django-tls-options"
    compile_native(entry, binary, opts.baseline, optimized=True, library_dirs=openssl_library_dirs())
    oracle = work / "oracle.py"
    oracle.write_text(entry.read_text().replace("from binding import SSLContext", "from ssl import SSLContext"))
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
    controls = FIXTURES / "property_setter_controls.py"
    control_binary = work / "property-controls"
    compile_native(controls, control_binary, opts.baseline)
    control_output = subprocess.check_output([sys.executable, controls])
    assert subprocess.check_output([control_binary]) == control_output
    if opts.save:
        shutil.copy2(control_binary, opts.save / control_binary.name)
        (opts.save / "controls.out").write_bytes(control_output)
        replay.extend(['./property-controls > "$out"', 'cmp controls.out "$out"'])
    for group in range(10):
        data = "".join(f"{i}\n" for i in range(group*30000, (group+1)*30000)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 30_000
        assert actual == expected, group
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-tls-options < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay)+"\n")
    print("300,000 SSL context option updates and inherited descriptor reads matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
