"""Compare the compiled catalog methods with the installed Django view."""

import argparse
import ast
from collections import Counter, defaultdict
from dataclasses import dataclass
import gettext
from io import BytesIO
from itertools import zip_longest
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile

import django
from django.utils.translation.trans_real import TranslationCatalog
from django.views.i18n import JavaScriptCatalog
from django_catalog_sites import FIELDS, FIXTURES, REPO, ROOT, compile_native

LEDGER = REPO / "docs/django-view-catalog-sites.md"


@dataclass(frozen=True)
class Site:
    path: str
    offset: int
    key: str
    kind: str


def isolate(work, rel, name, members):
    file = work / "django" / rel
    file.parent.mkdir(parents=True, exist_ok=True)
    for parent in file.parents:
        if parent == work:
            break
        (parent / "__init__.py").touch()
    raw = (ROOT / rel).read_text()
    node = next(n for n in ast.parse(raw).body if getattr(n, "name", None) == name)
    methods = [m for m in node.body if getattr(m, "name", None) in members]
    assert len(methods) == len(members)
    lines = raw.splitlines()
    parts = ["import re", f"class {name}:"]
    for m in methods:
        start = min([m.lineno, *(d.lineno for d in m.decorator_list)])
        parts.extend(lines[start - 1 : m.end_lineno])
    file.write_text("\n".join(parts) + "\n")


def translation(raw):
    obj = gettext.GNUTranslations(BytesIO(raw))
    obj._catalog = TranslationCatalog(obj)
    return obj


def oracle(files):
    objects = [translation(raw) for raw in files]
    for primary, fallback in zip(objects, objects[1:]):
        primary.add_fallback(fallback)
    view = JavaScriptCatalog()
    view.translation = objects[0]
    catalog = view.get_catalog()
    return catalog, (
        json.dumps({"catalog": catalog, "plural": view.get_plural()}) + "\n"
    ).encode()


def sites(path, raw, output):
    endian = "<" if raw[:4] == b"\xde\x12\x04\x95" else ">"
    rev, count, start = struct.unpack_from(endian + "3I", raw, 4)
    assert rev == 0
    for i in range(count):
        length, offset = struct.unpack_from(endian + "II", raw, start + 8 * i)
        key = raw[offset : offset + length].decode()
        if not key:
            continue
        msgid = key.split("\0", 1)[0]
        value = output[msgid]
        if isinstance(value, list):
            kind = "context plural" if "\x04" in msgid else "plural"
        else:
            # Exclude every record eligible for the previous test, including
            # the 2,360 that were verified but did not appear in its ledger.
            if (
                path.endswith("/django.mo")
                and any(m[1] for m in FIELDS.finditer(value))
                and "%" not in FIELDS.sub("", value)
            ):
                continue
            kind = "context" if "\x04" in msgid else "singular"
        yield Site(path, offset, key, kind)


def synthetic(rows, endian="<"):
    keys = sorted(rows)
    data = bytearray()
    n = len(keys)
    base = 28 + 16 * n
    table = []
    for values in (keys, [rows[k] for k in keys]):
        for s in values:
            b = s.encode()
            table.extend((len(b), base + len(data)))
            data.extend(b + b"\0")
    return (
        struct.pack(endian + "7I", 0x950412DE, 0, n, 28, 28 + 8 * n, 0, 0)
        + struct.pack(endian + f"{4 * n}I", *table)
        + data
    )


def check(args, work):
    isolate(
        work,
        "utils/translation/trans_real.py",
        "TranslationCatalog",
        {"__getitem__", "__setitem__", "__contains__", "items", "keys", "get"},
    )
    isolate(
        work,
        "views/i18n.py",
        "JavaScriptCatalog",
        {"get_catalog", "get_plural", "_plural_string", "_num_plurals"},
    )
    shutil.copyfile(FIXTURES / "mo_catalog.py", work / "mo_catalog.py")
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_view_catalog.py", entry)
    binary = work / "django-view-catalog"
    compile_native(entry, binary, args.baseline)
    checks = work / "checks.py"
    shutil.copyfile(FIXTURES / "view_runtime_checks.py", checks)
    support = work / "view-runtime"
    compile_native(checks, support, args.baseline)
    ref = subprocess.run([sys.executable, checks], capture_output=True, check=True)
    native = subprocess.run([support], capture_output=True, check=True)
    assert (native.stdout, native.stderr) == (ref.stdout, ref.stderr), (
        native.stdout,
        native.stderr,
        ref.stdout,
        ref.stderr,
    )

    replay = [
        "set -eu",
        'cd "$(dirname "$0")"',
        "tmp=$(mktemp -d)",
        "trap 'rm -rf \"$tmp\"' EXIT",
        './view-runtime > "$tmp/out" 2> "$tmp/err"',
        'cmp "$tmp/out" checks.out',
        'cmp "$tmp/err" checks.err',
    ]
    files = sorted(ROOT.rglob("*.mo"))
    locations = []
    output_keys = 0
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        for path in (support, binary):
            shutil.copy2(path, args.save / path.name)
        (args.save / "checks.out").write_bytes(ref.stdout)
        (args.save / "checks.err").write_bytes(ref.stderr)

    for i, path in enumerate(files):
        raw = path.read_bytes()
        catalog, expected = oracle([raw])
        result = subprocess.run([binary], input=raw, capture_output=True)
        assert result.returncode == 0 and result.stdout == expected, (
            path,
            result.stderr,
            result.stdout[:160],
            expected[:160],
        )
        output_keys += len(catalog)
        locations.extend(sites(path.relative_to(ROOT).as_posix(), raw, catalog))
        if args.save:
            (args.save / f"{i}.mo").write_bytes(raw)
            (args.save / f"{i}.expected").write_bytes(expected)
            replay.extend(
                [
                    f'./django-view-catalog < {i}.mo > "$tmp/out"',
                    f'cmp "$tmp/out" {i}.expected',
                ]
            )

    header = "Content-Type: text/plain; charset=UTF-8\nPlural-Forms: nplurals=3; plural=n%3;\n"
    chain = [
        synthetic(
            {"": header, "k": "first", "new\0news": "a\0b", "ctx\x04noun": "one"}, ">"
        ),
        synthetic({"": header, "k": "second", "new\0news": "x\0y\0z", "next": "two"}),
        synthetic(
            {"": header, "last": "three", "next": "fallback", "hole\0holes": "single"}
        ),
    ]
    expected = oracle(chain)[1]
    paths = []
    for i, raw in enumerate(chain):
        path = work / f"fallback-{i}.mo"
        path.write_bytes(raw)
        paths.append(path)
        if args.save:
            shutil.copy2(path, args.save / path.name)
    result = subprocess.run([binary, *paths], capture_output=True)
    assert result.returncode == 0 and result.stdout == expected, (
        result.stderr,
        result.stdout,
        expected,
    )
    if args.save:
        (args.save / "fallback.expected").write_bytes(expected)
        replay += [
            './django-view-catalog fallback-0.mo fallback-1.mo fallback-2.mo > "$tmp/out"',
            'cmp "$tmp/out" fallback.expected',
        ]
        (args.save / "replay.sh").write_text("\n".join(replay) + "\n")

    # Include the plural and contextual records first. Fill the remaining
    # slots round-robin across catalogs so small locales are represented.
    selected = [s for s in locations if s.kind != "singular"]
    by_file = defaultdict(list)
    for s in locations:
        if s.kind == "singular":
            by_file[s.path].append(s)
    selected.extend(
        [s for row in zip_longest(*by_file.values()) for s in row if s is not None][
            : 15000 - len(selected)
        ]
    )
    selected.sort(key=lambda s: (s.path, s.offset))
    assert len(selected) == len({(s.path, s.offset) for s in selected}) == 15000
    previous = set(
        re.findall(
            r"^\d+\. `django/([^`]+)`",
            (REPO / "docs/django-catalog-sites.md").read_text(),
            re.M,
        )
    )
    assert not previous.intersection(f"{s.path}@{s.offset}" for s in selected)
    lines = [
        "# 15,000 Django catalog view records",
        "",
        "Django 5.2.15. Each entry identifies an original GNU catalog message by file and zero-based byte offset. A plural ID and its forms count once. JSON escaping preserves the context and plural separators. Complete view output was compared with Django on CPython before selecting the rows.",
        "",
    ]
    lines.extend(
        f"{i}. `django/{s.path}@{s.offset}` — {s.kind} — {json.dumps(s.key, ensure_ascii=False)}"
        for i, s in enumerate(selected, 1)
    )
    ledger = "\n".join(lines) + "\n"
    if args.write_ledger:
        LEDGER.write_text(ledger)
    else:
        assert ledger == LEDGER.read_text()
    print(
        f"{output_keys} output keys matched across {len(files)} catalogs. {len(locations)} eligible for new inventory. 15000 listed in {len({s.path for s in selected})} catalogs: {dict(Counter(s.kind for s in selected))}",
        flush=True,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--save", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    assert django.get_version() == "5.2.15"
    with tempfile.TemporaryDirectory() as tmp:
        check(parser.parse_args(), Path(tmp))
