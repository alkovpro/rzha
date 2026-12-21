"""Compare Django middleware mode detection and native coroutine result delivery."""
import argparse
import ast
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import textwrap

import django
from django.utils.deprecation import MiddlewareMixin
from django_catalog_sites import FIXTURES, compile_native


def check(work, options):
    assert django.get_version() == "5.2.15"
    if hasattr(inspect, "markcoroutinefunction"):
        imports = "from inspect import iscoroutinefunction, markcoroutinefunction\n"
    else:
        import asyncio.coroutines
        from asgiref.sync import markcoroutinefunction
        marker = ast.parse(textwrap.dedent(inspect.getsource(markcoroutinefunction))).body[0]
        marker.returns = None
        marker.args.args[0].annotation = None
        marker_source = ast.unparse(marker).replace("asyncio.coroutines._is_coroutine", "_is_coroutine")
        imports = ("import inspect\n_is_coroutine = object()\n"
                   + inspect.getsource(asyncio.coroutines.iscoroutinefunction) + marker_source + "\n")
    # Django 5.2 detects async handlers in the constructor itself.
    init = textwrap.dedent(inspect.getsource(MiddlewareMixin.__init__))
    source = (imports + "\nclass Middleware:\n" + textwrap.indent(init, "    ")
              + "    def __call__(self, request):\n        return self.get_response(request)\n")
    (work / "middleware.py").write_text(source)
    fixture = (FIXTURES / "django_coroutine_handlers.py").read_text()
    entry = work / "entry.py"
    entry.write_text(fixture)
    exe = work / "django-coroutine-handlers"
    compile_native(entry, exe, options.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from middleware import Middleware, iscoroutinefunction",
                      "from django.utils.deprecation import MiddlewareMixin as Middleware, iscoroutinefunction"))
    control = FIXTURES / "coroutine_controls.py"
    controls = work / "coroutine-controls"
    compile_native(control, controls, options.baseline)
    expected_controls = subprocess.check_output([sys.executable, control])
    assert subprocess.check_output([controls]) == expected_controls
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if options.save:
        options.save.mkdir(parents=True, exist_ok=True)
        for binary in [controls, exe]:
            shutil.copy2(binary, options.save / binary.name)
        (options.save / "controls.expected").write_bytes(expected_controls)
        replay.extend(['./coroutine-controls > "$out"', 'cmp controls.expected "$out"'])
    for group in range(15):
        data = "".join(f"/articles/{i}/résumé\n" for i in range(group*2000,(group+1)*2000)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([exe], input=data)
        assert len(expected.splitlines()) == 20_000
        for want, got in zip(expected.splitlines(), actual.splitlines(), strict=True):
            assert want == got, (want, got)
        if options.save:
            (options.save / f"{group}.in").write_bytes(data)
            (options.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-coroutine-handlers < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if options.save:
        (options.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django middleware decisions and handler results matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
