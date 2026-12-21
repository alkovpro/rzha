"""Compile installed Django source and compare native output with the installed parser."""

import argparse
import ast
import inspect
from itertools import islice, permutations
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import warnings

import django
from django.conf.global_settings import LANGUAGES
from django.utils.translation import trans_real
from django_catalog_sites import FIXTURES, REPO, compile_native

LEDGER = REPO / "docs/django-language-header-cases.md"


def cases():
    codes = [code for code, _ in LANGUAGES]
    for i, (a, b) in enumerate(islice(permutations(codes, 2), 3000)):
        yield "equal weights", f"{a}, {b}" if i % 2 else f"{a};q=0.1,{b};q=0.1"
        yield "priority and case", f"{a.upper()};Q=0.{i % 9},{b.upper()};q=0.95"
        yield "ranges and wildcard", f"{a}-x-t; q=0.500, *;q=0,{b};q=1.000"
        invalid = ("q=1.1", "q=0.1234", "q=-1", "q=.", "Q=1x")
        yield "malformed", f"{a},{b};{invalid[i % len(invalid)]}"
        prefix = f"{a},{b}"
        length = 499 + i % 5
        yield "length limit", prefix + "," + "x" * (length - len(prefix) - 1)


def prepare(work):
    package = work / "django/utils/translation"
    package.mkdir(parents=True)
    for directory in (package, package.parent, package.parent.parent):
        (directory / "__init__.py").touch()
    source = Path(trans_real.__file__).read_text()
    names = {"accept_language_re", "LANGUAGE_CODE_MAX_LENGTH"}
    bindings = [
        ast.get_source_segment(source, n)
        for n in ast.parse(source).body
        if isinstance(n, ast.Assign)
        and any(getattr(t, "id", "") in names for t in n.targets)
    ]
    assert len(bindings) == 2
    (package / "trans_real.py").write_text(
        "import functools\nfrom re import compile as _lazy_re_compile\nimport re\n"
        + "\n".join(bindings)
        + "\n"
        + inspect.getsource(trans_real._parse_accept_lang_header)
        + inspect.getsource(trans_real.parse_accept_lang_header)
    )
    shutil.copyfile(FIXTURES / "django_language_headers.py", work / "headers.py")


def compare(binary, data, expected):
    proc = subprocess.run([binary], input=data, capture_output=True)
    if proc.returncode:
        raise AssertionError(proc.stderr.decode()[-2000:])
    if proc.stdout != expected:
        for i, (got, wanted) in enumerate(
            zip(proc.stdout.splitlines(), expected.splitlines())
        ):
            if got != wanted:
                raise AssertionError((i + 1, got, wanted))
        raise AssertionError(("output length", len(proc.stdout), len(expected)))


def check(args, work):
    assert django.get_version() == "5.2.15"
    prepare(work)
    binary = work / "django-language-headers"
    compile_native(work / "headers.py", binary, args.baseline)
    rows = list(cases())
    assert len(rows) == len({s for _, s in rows}) == 15000
    controls = [
        "",
        "EN",
        "*",
        "en;q=0.",
        "de;q=1.000",
        ",en",
        "en,",
        "a" * 501,
        "en\u2003;\u00a0q=0.9, de",
        "fr,EN",
        "en; q=0.950,FR",
        "EN",
    ]
    headers = [s for _, s in rows] + controls
    results = [repr(trans_real.parse_accept_lang_header(s)) for s in headers]
    data = ("\n".join(headers) + "\n").encode()
    expected = ("\n".join(results) + "\n").encode()
    compare(binary, data, expected)
    # Compare the isolated filter functions with the public stdlib in a clean subprocess.
    entry = work / "checks.py"
    shutil.copyfile(FIXTURES / "warning_filter_checks.py", entry)
    adapter = work / "filter_source.py"
    adapter.write_text(
        "import warnings\nwarnings.resetwarnings()\nfrom warnings import filters, filterwarnings, simplefilter\n"
    )
    checks_expected = subprocess.check_output([sys.executable, entry])
    adapter.write_text(
        "filters = []\ndef _filters_mutated():\n    pass\n"
        + "\n".join(
            inspect.getsource(f)
            for f in (
                warnings._add_filter,
                warnings.simplefilter,
                warnings.filterwarnings,
            )
        )
    )
    checks = work / "warning-filter-checks"
    compile_native(entry, checks, args.baseline)
    compare(checks, b"", checks_expected)
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        for exe in (checks, binary):
            shutil.copy2(exe, args.save / exe.name)
        (args.save / "headers.txt").write_bytes(data)
        (args.save / "expected.txt").write_bytes(expected)
        (args.save / "checks.expected").write_bytes(checks_expected)
        (args.save / "replay.sh").write_text(
            'set -eu\ncd "$(dirname "$0")"\ntmp=$(mktemp)\ntrap \'rm -f "$tmp"\' EXIT\n'
            './django-language-headers < headers.txt > "$tmp"\ncmp expected.txt "$tmp"\n'
            './warning-filter-checks > "$tmp"\ncmp checks.expected "$tmp"\n'
        )
    ledger = [
        "# Django 5.2.15 Accept-Language cases\n",
        "Each row names a distinct HTTP header and the tuple returned by installed Django. "
        "For length-limit cases, the final expression gives the exact number of lowercase x characters.\n",
    ]
    for i, ((kind, header), result) in enumerate(zip(rows, results), 1):
        if kind == "length limit":
            prefix, tail = header.rsplit(",", 1)
            header = f"{prefix}," + f' + ("x" * {len(tail)})'
        ledger.append(f"{i}. {kind} · `{header}` → `{result}`")
    manifest = "\n".join(ledger) + "\n"
    if args.write_ledger:
        LEDGER.write_text(manifest)
    else:
        assert LEDGER.read_text() == manifest
    print(
        f"{len(rows)} distinct headers and {len(controls)} controls matched Django. Warning filter and capture checks passed."
    )


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--baseline", type=Path)
    p.add_argument("--save", type=Path)
    p.add_argument("--write-ledger", action="store_true")
    with tempfile.TemporaryDirectory() as directory:
        check(p.parse_args(), Path(directory))
