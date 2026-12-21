"""Differential acceptance of native catalog lookup and message formatting."""

import argparse
import ast
from collections import Counter
from dataclasses import dataclass
import gettext
from itertools import zip_longest
import json
from pathlib import Path
import re
import shlex
import shutil
import struct
import subprocess
import sys
import sysconfig
import tempfile

import django
from django.utils.translation.trans_real import TranslationCatalog
from django_call_sites import COMPILER, REPO, ROOT

LEDGER = REPO / "docs/django-catalog-sites.md"
FIELDS = re.compile(r"%\(([^()]+)\)([sdi])|%%")
FIXTURES = REPO / "tests/fixtures"


@dataclass(frozen=True)
class Entry:
    path: str
    offset: int
    msgid: str
    fields: tuple


def messages(file):
    raw = file.read_bytes()
    endian = "<" if raw[:4] == b"\xde\x12\x04\x95" else ">"
    version, count, originals, _ = struct.unpack_from(endian + "4I", raw, 4)
    assert version == 0
    with file.open("rb") as f:
        trans = gettext.GNUTranslations(f)
    assert trans.charset().lower() == "utf-8"
    reference = TranslationCatalog(trans)
    rows = []
    for i in range(count):
        length, offset = struct.unpack_from(endian + "II", raw, originals + i * 8)
        key = raw[offset : offset + length].decode()
        if not key or "\0" in key:
            continue
        value = reference.get(key)
        assert value == trans.gettext(key)
        fields = tuple((m[1], m[2]) for m in FIELDS.finditer(value) if m[1])
        if fields and "%" not in FIELDS.sub("", value):
            rows.append(Entry(file.relative_to(ROOT).as_posix(), offset, key, fields))
    return rows, reference


def class_slice(file, name, members):
    source = file.read_text()
    body = next(
        n.body
        for n in ast.parse(source).body
        if isinstance(n, ast.ClassDef) and n.name == name
    )
    selected = []
    for node in body:
        member = node.name if isinstance(node, ast.FunctionDef) else None
        if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name):
            member = node.targets[0].id
        if member in members:
            selected.append(
                "\n".join(source.splitlines()[node.lineno - 1 : node.end_lineno])
            )
    assert len(selected) == len(members)
    return f"class {name}:\n" + "\n".join(selected) + "\n"


def compile_native(entry, binary, baseline, *, optimized=False, library_dirs=()):
    out = binary.parent / "rust"

    def translate(compiler):
        return subprocess.run(
            [compiler, entry, out, "--python", sys.executable], capture_output=True
        )

    if baseline:
        result = translate(baseline)
        assert (
            result.returncode == 2
            and json.loads((out / "report.json").read_text())["compilation_errors"]
        )
    result = translate(COMPILER)
    assert result.returncode == 0, json.loads((out / "report.json").read_text())[
        "compilation_errors"
    ]
    search = [arg for path in library_dirs for arg in ("-L", f"native={path}")]
    subprocess.run(["rustc", *search, *(["-O"] if optimized else []), out / "main.rs", "-o", binary], check=True)


def test(args, work):
    package = work / "django/utils/translation"
    package.mkdir(parents=True)
    for directory in (package, package.parent, package.parent.parent):
        (directory / "__init__.py").touch()
    (package / "trans_real.py").write_text(
        class_slice(
            ROOT / "utils/translation/trans_real.py", "TranslationCatalog", {"get"}
        )
    )
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "mo_catalog.py", work / "mo_catalog.py")
    shutil.copyfile(FIXTURES / "django_catalog.py", entry)
    binary = work / "django-catalog"
    compile_native(entry, binary, args.baseline)

    pop = class_slice(
        Path(sysconfig.get_path("stdlib")) / "_collections_abc.py",
        "MutableMapping",
        {"__marker", "pop"},
    )
    checks = work / "checks.py"
    checks.write_text(pop + (FIXTURES / "catalog_runtime_checks.py").read_text())
    support = work / "catalog-runtime"
    compile_native(checks, support, args.baseline)
    expected_checks = subprocess.check_output([sys.executable, checks])
    assert subprocess.check_output([support]) == expected_checks

    replay = [
        "set -eu",
        'cd "$(dirname "$0")"',
        "actual=$(mktemp)",
        "trap 'rm -f \"$actual\"' EXIT",
        './catalog-runtime > "$actual"',
        'cmp "$actual" runtime.expected',
    ]
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        for path in (binary, support):
            shutil.copy2(path, args.save / path.name)
        (args.save / "runtime.expected").write_bytes(expected_checks)

    groups = []

    def check_catalog(label, raw, argv, expected):
        result = subprocess.run([binary, *argv], input=raw, capture_output=True)
        assert result.returncode == 0, (label, result.stderr)
        assert result.stdout == expected, label
        if args.save:
            (args.save / f"{label}.mo").write_bytes(raw)
            (args.save / f"{label}.expected").write_bytes(expected)
            replay.append(
                f'{shlex.join(["./django-catalog", *argv])} < {label}.mo > "$actual"'
            )
            replay.append(f'cmp "$actual" {label}.expected')

    for file in sorted(ROOT.rglob("django.mo")):
        rows, catalog = messages(file)
        if not rows:
            continue
        # Use a distinct value for every key so substitutions and ordering are observable.
        keys = sorted({key for row in rows for key, _ in row.fields})
        numeric = {key for row in rows for key, spec in row.fields if spec in "di"}
        params = {
            key: -(19 + i) if key in numeric else f"<{key}·{i}>"
            for i, key in enumerate(keys)
        }
        argv = [
            f"{key}=i:{v}" if key in numeric else f"{key}={v}"
            for key, v in params.items()
        ]
        argv.extend(["--", *(r.msgid for r in rows), "missing message %(fallback)s"])
        argv.insert(0, "fallback=FALLBACK")
        params["fallback"] = "FALLBACK"
        expected = "".join(
            (catalog.get(key, key) % params) + "\n"
            for key in argv[argv.index("--") + 1 :]
        ).encode()
        check_catalog(str(len(groups)), file.read_bytes(), argv, expected)
        groups.append(rows)

    # Exercise the alternate endian header independently of the installed files.
    key = b"Hello"
    val = "Hi %(who)s 🌍".encode()
    synthetic = (
        struct.pack(">11I", 0x950412DE, 0, 1, 28, 36, 0, 0, len(key), 44, len(val), 50)
        + key
        + b"\0"
        + val
        + b"\0"
    )
    check_catalog(
        "big-endian",
        synthetic,
        ["who=reader", "--", "Hello"],
        "Hi reader 🌍\n".encode(),
    )
    for raw in [synthetic[:3], synthetic[:30], synthetic[:-1], b"JUNK" + synthetic[4:]]:
        failed = subprocess.run([binary, "--", "Hello"], input=raw, capture_output=True)
        assert failed.returncode == 1 and (
            b"ValueError" in failed.stderr or b"struct.error" in failed.stderr
        ), failed.stderr

    # Sample from every catalog, then sort for lookup. Count each MO record only once.
    rows = [s for group in zip_longest(*groups) for s in group if s is not None][:5000]
    rows.sort(key=lambda r: (r.path, r.offset))
    assert len(rows) == len({(r.path, r.offset) for r in rows}) == 5000
    lines = [
        "# 5,000 Django message catalog entries",
        "",
        "Django 5.2.15. Each offset is the zero-based byte position of a singular message ID in the original GNU catalog. Each lookup and formatted translation was compared with Django on CPython. JSON escaping preserves control characters in IDs.",
        "",
    ]
    for i, row in enumerate(rows, 1):
        msgid = json.dumps(row.msgid, ensure_ascii=False).replace(" | ", " &#124; ")
        fields = ", ".join(key + ":" + spec for key, spec in row.fields)
        lines.append(f"{i}. `django/{row.path}@{row.offset}` — {msgid} — {fields}")
    content = "\n".join(lines) + "\n"
    if args.write_ledger:
        LEDGER.write_text(content)
    else:
        assert LEDGER.read_text() == content
    if args.save:
        (args.save / "replay.sh").write_text("\n".join(replay) + "\n")
    kinds = Counter(
        "numeric field" if any(c in "di" for _, c in r.fields) else "string fields"
        for r in rows
    )
    print(
        f"{sum(map(len, groups))} entries matched in {len(groups)} catalogs. 5000 listed. {dict(kinds)}",
        flush=True,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    assert django.get_version() == "5.2.15"
    with tempfile.TemporaryDirectory() as tmp:
        test(parser.parse_args(), Path(tmp))
