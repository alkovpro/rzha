"""Compare the actual Django 5.2.15 lexers on its shipped templates."""

import argparse
import ast
from collections import Counter
from dataclasses import dataclass
from itertools import zip_longest
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django.template.base import DebugLexer, Lexer
from django_call_sites import COMPILER, REPO, ROOT

LEDGER = REPO / "docs/django-template-sites.md"
DRIVER = """import sys
from django.template.base import Lexer, DebugLexer
source = sys.stdin.read()
for lexer in (Lexer(source), DebugLexer(source)):
    print(repr(lexer))
    tokens = lexer.tokenize()
    print(len(tokens))
    for token in tokens:
        print((token.token_type.name, token.token_type.value, token.lineno, token.position, len(token.contents)))
        print(token.contents)
        print(repr(token))
"""


def lexer_source():
    source = (ROOT / "template/base.py").read_text()
    names = {"VARIABLE_TAG_START", "BLOCK_TAG_START", "COMMENT_TAG_START", "tag_re"}
    parts = ["import re", "from enum import Enum"]
    for node in ast.parse(source).body:
        if isinstance(node, ast.Assign) and node.targets[0].id in names:
            parts.append(ast.get_source_segment(source, node))
        if isinstance(node, ast.ClassDef):
            if node.name in {"TokenType", "Lexer", "DebugLexer"}:
                parts.append(ast.get_source_segment(source, node))
            elif node.name == "Token":
                # split_contents() is used by the subsequent parser and imports
                # smart_split. Preserve the original lexer-facing Token methods.
                last = next(
                    f for f in node.body if getattr(f, "name", "") == "__repr__"
                )
                parts.append(
                    "\n".join(source.splitlines()[node.lineno - 1 : last.end_lineno])
                )
    return "\n\n".join(parts) + "\n"


def oracle(source):
    lines = []
    for lexer in (Lexer(source), DebugLexer(source)):
        lines.append(repr(lexer))
        tokens = lexer.tokenize()
        lines.append(str(len(tokens)))
        for t in tokens:
            lines.extend(
                [
                    repr(
                        (
                            t.token_type.name,
                            t.token_type.value,
                            t.lineno,
                            t.position,
                            len(t.contents),
                        )
                    ),
                    t.contents,
                    repr(t),
                ]
            )
    return ("\n".join(lines) + "\n").encode()


@dataclass(frozen=True)
class Site:
    path: str
    line: int
    column: int
    start: int
    end: int
    kind: str


def locations(path, source):
    last = 0
    line = column = 1
    for t in DebugLexer(source).tokenize():
        start, end = t.position
        assert start == last and line == t.lineno and end > start
        yield Site(path, line, column, start, end, t.token_type.name)
        part = source[start:end]
        count = part.count("\n")
        line += count
        column = len(part.rsplit("\n", 1)[1]) + 1 if count else column + len(part)
        last = end
    assert last == len(source)


def run(args):
    assert django.get_version() == "5.2.15"
    files = sorted(
        p
        for p in ROOT.rglob("*")
        if p.is_file()
        and "templates" in p.relative_to(ROOT).parts
        and p.suffix in (".html", ".txt", ".xml", ".js", ".py-tpl")
    )
    groups = []
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        package = work / "django/template"
        package.mkdir(parents=True)
        (package.parent / "__init__.py").touch()
        (package / "__init__.py").touch()
        (package / "base.py").write_text(lexer_source())
        entry = work / "main.py"
        entry.write_text(DRIVER)
        out = work / "out"

        def compile_with(compiler):
            return subprocess.run(
                [compiler, entry, out, "--python", sys.executable], capture_output=True
            )

        if args.baseline:
            result = compile_with(args.baseline)
            assert result.returncode == 2, result.stderr
            errors = json.loads((out / "report.json").read_text())["compilation_errors"]
            assert any("django.template.base" in e for e in errors), errors
        result = compile_with(COMPILER)
        assert result.returncode == 0, json.loads((out / "report.json").read_text())[
            "compilation_errors"
        ]
        binary = work / "django-template-lexer"
        subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
        if args.save:
            args.save.mkdir(parents=True, exist_ok=True)
            shutil.copy2(binary, args.save / binary.name)

        def compare(idx, label, source):
            expected = oracle(source)
            result = subprocess.run(
                [binary], input=source.encode(), capture_output=True
            )
            assert result.returncode == 0, (label, result.stderr)
            if result.stdout != expected:
                mismatch = next(
                    (
                        i
                        for i, (a, b) in enumerate(zip(result.stdout, expected))
                        if a != b
                    ),
                    min(len(expected), len(result.stdout)),
                )
                raise AssertionError(
                    (
                        label,
                        mismatch,
                        result.stdout[mismatch : mismatch + 180],
                        expected[mismatch : mismatch + 180],
                    )
                )
            if args.save:
                (args.save / f"{idx:03}.input").write_bytes(source.encode())
                (args.save / f"{idx:03}.expected").write_bytes(expected)

        dotted = work / "dotted"
        dotted.mkdir()
        (dotted / "__init__.py").write_text("print('init root')\n")
        (dotted / "child.py").write_text("print('init child')\nvalue=73\n")
        checks = work / "runtime_checks.py"
        shutil.copyfile(REPO / "tests/fixtures/template_runtime_checks.py", checks)
        # Use the exact stdlib block that re-exports the built-in codec registry.
        import sysconfig

        codecs_source = (Path(sysconfig.get_path("stdlib")) / "codecs.py").read_text()
        guard = next(
            n
            for n in ast.parse(codecs_source).body
            if isinstance(n, ast.Try)
            and isinstance(n.body[0], ast.ImportFrom)
            and n.body[0].module == "_codecs"
        )
        (work / "registry.py").write_text(
            ast.get_source_segment(codecs_source, guard) + "\n"
        )
        flags = ["--python", sys.executable]
        result = subprocess.run([COMPILER, checks, out, *flags], capture_output=True)
        assert result.returncode == 0, json.loads((out / "report.json").read_text())[
            "compilation_errors"
        ]
        support_binary = work / "runtime-checks"
        subprocess.run(["rustc", out / "main.rs", "-o", support_binary], check=True)
        support_expected = subprocess.check_output([sys.executable, checks])
        actual = subprocess.check_output([support_binary])
        assert actual == support_expected, (actual, support_expected)
        if args.save:
            shutil.copy2(support_binary, args.save / support_binary.name)
            (args.save / "runtime.expected").write_bytes(support_expected)

        for i, file in enumerate(files):
            source = file.read_bytes().decode("utf-8")
            rel = file.relative_to(ROOT).as_posix()
            compare(i, rel, source)
            groups.append(list(locations(rel, source)))

        edges = [
            "",
            "{{a}}{{b}}{% xyz %}{# ignored #}",
            "🌍\n{% verbatim x %}{{ untouched }}{% endverbatim %}{% endverbatim x %}{{ ok }}",
            "{{ across\nlines }}\n{{oops {% valid %}",
            "\r\n{x}α\r{{ x }}\x00",
            "{#x{{y}}#}{{a{%b%}c}}",
        ]
        for i, source in enumerate(edges, len(files)):
            compare(i, "edge case", source)

    # Sample every file before taking later tokens from long templates.
    sample = [s for row in zip_longest(*groups) for s in row if s is not None][:5000]
    sample.sort(key=lambda s: (s.path, s.start))
    assert len(sample) == len({(s.path, s.start) for s in sample}) == 5000
    lines = [
        "# 5,000 Django template lexer positions",
        "",
        "Django 5.2.15. Each row identifies an input token verified by both Lexer and DebugLexer. Lines and columns start at one. The half-open span counts Unicode characters from zero. The test compares every token in each complete input before selecting these rows.",
        "",
    ]
    lines.extend(
        f"{i}. `django/{s.path}:{s.line}:{s.column}` — {s.kind}, span [{s.start}, {s.end})"
        for i, s in enumerate(sample, 1)
    )
    ledger = "\n".join(lines) + "\n"
    if args.write_ledger:
        LEDGER.write_text(ledger)
    else:
        assert ledger == LEDGER.read_text()
    print(
        f"{sum(map(len, groups))} tokens in {len(files)} template files matched in both lexer modes. 5000 listed: {dict(Counter(s.kind for s in sample))}"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    run(parser.parse_args())
