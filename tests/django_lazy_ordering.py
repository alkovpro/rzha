"""Run six rich comparisons on Django's lazy text proxies against CPython."""
import argparse
import ast
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django_catalog_sites import FIXTURES, ROOT, compile_native
from django_command_output import messages


def check(work, opts):
    assert django.get_version() == "5.2.15"
    source = (ROOT / "utils/functional.py").read_text()
    proxy = next(n for n in ast.walk(ast.parse(source)) if isinstance(n, ast.ClassDef) and n.name == "__proxy__")
    comparisons = [ast.get_source_segment(source, n) for n in proxy.body
                   if isinstance(n, ast.FunctionDef) and n.name in ("__eq__", "__lt__")]
    assert len(comparisons) == 2
    # Compile both original methods and the installed functools implementation.
    # This fixture supplies the stored text in place of lazy()'s closure.
    (work / "lazy_text.py").write_text(
        "from functools import total_ordering\nclass Promise:\n    pass\n"
        "@total_ordering\nclass __proxy__(Promise):\n"
        "    def __init__(self, text):\n        self.text = text\n"
        "    def __cast(self):\n        return self.text\n" +
        "\n".join("    " + method for method in comparisons) +
        "\ndef lazy_text(value):\n    return __proxy__(value)\n"
    )
    fixture = (FIXTURES / "django_lazy_ordering.py").read_text()
    entry = work / "entry.py"
    entry.write_text(fixture)
    binary = work / "django-lazy-ordering"
    compile_native(entry, binary, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from lazy_text import lazy_text",
                                      "from django.utils.functional import lazy\nlazy_text = lazy(str, str)"))
    pool = messages()
    rows = [f"{a}\t{b}\t{mode}" for i, a in enumerate(pool) for j, b in enumerate(pool[:125])
            for mode in ("2", str((i + j) % 2))]
    assert len(rows) == len(set(rows)) == 50_000
    data = ("\n".join(rows) + "\n").encode()
    expected = subprocess.check_output([sys.executable, oracle], input=data)
    actual = subprocess.check_output([binary], input=data)
    for row, want, got in zip(rows, expected.splitlines(), actual.splitlines(), strict=True):
        assert want == got, (row, want, got)
    assert expected == actual
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
        (opts.save / "input").write_bytes(data)
        (opts.save / "expected").write_bytes(expected)
        (opts.save / "replay.sh").write_text(
            'set -eu\ncd "$(dirname "$0")"\nout=$(mktemp)\ntrap \'rm -f "$out"\' EXIT\n'
            './django-lazy-ordering < input > "$out"\ncmp expected "$out"\n')
    print("300,000 Django lazy text comparisons matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch), parser.parse_args())
