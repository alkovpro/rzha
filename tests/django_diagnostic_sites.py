"""Compare native diagnostic output with Django and the target's warning formatter."""

import argparse
import ast
from collections import Counter
from itertools import zip_longest
import inspect
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import warnings

import django
from django.views.debug import ExceptionReporter
from django_catalog_sites import FIXTURES, REPO, ROOT, class_slice, compile_native

LEDGER = REPO / "docs/django-diagnostic-sites.md"


def select_sites():
    prior = set()
    for batch in (
        "type",
        "collection",
        "mapping",
        "constructor",
        "method",
        "super",
        "call",
        "definition",
        "parameter",
    ):
        doc = LEDGER.parent / f"django-{batch}-sites.md"
        prior.update(
            (path, int(line))
            for path, line in re.findall(
                r"^\d+\. `(django/[^` :]+\.py):(\d+):", doc.read_text(), re.M
            )
        )
    # Give diagnostic sites priority. Use at most one point per source line.
    direct = []
    calls = []
    for file in sorted(ROOT.rglob("*.py")):
        path = "django/" + file.relative_to(ROOT).as_posix()
        nodes = {}
        for node in ast.walk(ast.parse(file.read_bytes(), path)):
            if isinstance(node, ast.Raise):
                score, name = 1, "raise"
            elif isinstance(node, ast.Assert):
                score, name = 2, "assert"
            elif isinstance(node, ast.Call):
                f = node.func
                if (
                    isinstance(f, ast.Attribute)
                    and isinstance(f.value, ast.Name)
                    and f.value.id == "warnings"
                    and f.attr in ("warn", "warn_explicit")
                ):
                    score, name = 0, "warning call"
                else:
                    score, name = 3, "call"
            else:
                continue
            if (path, node.lineno) in prior:
                continue
            candidate = score, node.col_offset + 1, name
            if node.lineno not in nodes or candidate < nodes[node.lineno]:
                nodes[node.lineno] = candidate
        group = []
        for line, (score, col, name) in sorted(nodes.items()):
            (group if score == 3 else direct).append((path, line, col, name))
        if group:
            calls.append(group)
    selected = (
        direct
        + [s for row in zip_longest(*calls) for s in row if s][: 15000 - len(direct)]
    )
    assert len(selected) == len({(p, n) for p, n, _, _ in selected}) == 15000
    return sorted(selected)


def prepare(work):
    package = work / "django" / "views"
    package.mkdir(parents=True)
    for path in (package, package.parent):
        (path / "__init__.py").touch()
    (package / "debug.py").write_text(
        "import re\n"
        + class_slice(
            ROOT / "views/debug.py",
            "ExceptionReporter",
            {"_get_source", "_get_lines_from_file"},
        )
    )
    # Preserve the exact function and message initializer from the target Python.
    (work / "diagnostic_warnings.py").write_text(
        inspect.getsource(warnings._formatwarnmsg_impl)
        + "\n"
        + class_slice(Path(warnings.__file__), "WarningMessage", {"__init__"})
    )
    entry = work / "diagnostics.py"
    shutil.copyfile(FIXTURES / "django_source_diagnostics.py", entry)
    return entry


def reference(sites, source_root):
    result = bytearray()
    reporter = object.__new__(ExceptionReporter)
    for path, line, _, kind in sites:
        filename = str(source_root / path)
        message = warnings.WarningMessage(
            kind, ResourceWarning, filename, line, source=object()
        )
        formatted = warnings._formatwarnmsg_impl(message)
        assert formatted.startswith(filename + ":")
        # Use relocatable names in both the input table and stored reference.
        warning = path + formatted[len(filename) :]
        ctx = reporter._get_lines_from_file(filename, line - 1, 3)
        assert ctx[2] is not None
        result.extend((json.dumps((warning, ctx)) + "\n").encode())
    return bytes(result)


def runtime_checks(args, work):
    entry = work / "runtime_checks.py"
    shutil.copyfile(FIXTURES / "diagnostic_runtime_checks.py", entry)
    binary = work / "runtime-checks"
    compile_native(entry, binary, args.baseline)
    samples = {
        "latin.py": b"# coding: latin-1\r\ncaf\xe9",
        "utf.py": "# coding=utf-8\n雪\rnext\n".encode(),
        "bom.py": b"\xef\xbb\xbf# header\nsecond line\n",
        "raw.py": b"plain line\nraw byte \xff\n",
        "empty-line.py": b"\n",
    }
    for path, data in samples.items():
        (work / path).write_bytes(data)
    expected = subprocess.check_output([sys.executable, entry, *samples], cwd=work)
    actual = subprocess.run([binary, *samples], cwd=work, capture_output=True)
    assert actual.returncode == 0 and actual.stdout == expected, (
        actual.stderr,
        actual.stdout,
        expected,
    )
    if args.save:
        shutil.copy2(binary, args.save / binary.name)
        for path in samples:
            shutil.copyfile(work / path, args.save / path)
        (args.save / "checks.expected").write_bytes(expected)
        (args.save / "replay.sh").write_text(
            'set -eu\ncd "$(dirname "$0")"\ntmp=$(mktemp)\ntrap \'rm -f "$tmp"\' EXIT\n'
            + "./runtime-checks "
            + " ".join(samples)
            + ' > "$tmp"\ncmp checks.expected "$tmp"\n'
            + './django-source-diagnostics < sites.tsv > "$tmp"\ncmp expected.jsonl "$tmp"\n'
        )


def check(args, work):
    assert django.get_version() == "5.2.15"
    entry = prepare(work)
    binary = work / "django-source-diagnostics"
    compile_native(entry, binary, args.baseline)
    sites = select_sites()
    manifest = "".join(f"{p}\t{n}\t{k}\n" for p, n, _, k in sites).encode()
    expected = reference(sites, ROOT.parent)
    result = subprocess.run(
        [binary], cwd=ROOT.parent, input=manifest, capture_output=True
    )
    assert result.returncode == 0, result.stderr
    if result.stdout != expected:
        for site, actual, want in zip_longest(
            sites, result.stdout.splitlines(), expected.splitlines()
        ):
            assert actual == want, (site, actual, want)
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, args.save / binary.name)
        (args.save / "sites.tsv").write_bytes(manifest)
        (args.save / "expected.jsonl").write_bytes(expected)
        for path in sorted({p for p, _, _, _ in sites}):
            dst = args.save / path
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT.parent / path, dst)
    runtime_checks(args, work)
    lines = [
        "# 15,000 Django diagnostic source locations",
        "",
        "Each row identifies a distinct Django 5.2.15 source line. The test formats a resource warning at that location and compares Django's debugger context with CPython. Ordinary calls identify potential traceback locations. Line and byte column numbers start at one. Previously numbered Python source lines are excluded.",
        "",
    ]
    lines.extend(f"{i}. `{p}:{n}:{c}` — {k}" for i, (p, n, c, k) in enumerate(sites, 1))
    ledger = "\n".join(lines) + "\n"
    if args.write_ledger:
        LEDGER.write_text(ledger)
    else:
        assert LEDGER.read_text() == ledger
    print(
        len(sites),
        "diagnostic locations in",
        len({s[0] for s in sites}),
        "files;",
        dict(Counter(s[3] for s in sites)),
        flush=True,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(parser.parse_args(), Path(tmp))
