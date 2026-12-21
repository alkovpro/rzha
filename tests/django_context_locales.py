"""Compare copied and restored locale/request bindings with Django and asgiref."""
import argparse
import ast
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from asgiref.local import _Storage, _rehome
from asgiref.sync import _restore_context
from django.utils.translation import to_language
from django_catalog_sites import FIXTURES, compile_native


def unannotated(obj):
    tree = ast.parse(inspect.getsource(obj))
    for node in ast.walk(tree):
        if isinstance(node, ast.FunctionDef):
            node.returns = None
        elif isinstance(node, ast.arg):
            node.annotation = None
    return ast.unparse(tree)


def check(work, opts):
    (work / "restore.py").write_text("import _thread as threading\n" + "\n".join(
        unannotated(f) for f in (_Storage, _rehome, _restore_context)) + "\n")
    (work / "languages.py").write_text(inspect.getsource(to_language))
    fixture = (FIXTURES / "django_context_locales.py").read_text()
    entry = work / "main.py"
    entry.write_text(fixture)
    exe = work / "django-context-locales"
    compile_native(entry, exe, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from restore import", "from asgiref.sync import")
                      .replace("from languages import", "from django.utils.translation import"))
    control = FIXTURES / "contextvars_controls.py"
    controls = work / "context-controls"
    compile_native(control, controls, opts.baseline)
    expected_controls = subprocess.check_output([sys.executable, control])
    assert subprocess.check_output([controls]) == expected_controls
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        for binary in [exe, controls]:
            shutil.copy2(binary, opts.save / binary.name)
        (opts.save / "controls.expected").write_bytes(expected_controls)
        replay.extend(['./context-controls > "$out"', 'cmp controls.expected "$out"'])
    for group in range(15):
        data = "".join(f"/page/{i}|{locale}\n" for i in range(group*1000, (group+1)*1000)
                       for locale in ["en_US", "de", "pt_BR", "sr_Latn", "zh_Hant"]).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([exe], input=data)
        assert len(expected.splitlines()) == 20_000
        for a, b in zip(expected.splitlines(), actual.splitlines(), strict=True):
            assert a == b, (a, b)
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-context-locales < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django locale and asgiref context restorations matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
