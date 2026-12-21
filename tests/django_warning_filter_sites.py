"""Compare warnings at distinct source lines with CPython's public warn_explicit API."""

import argparse
import ast
from collections import Counter
import inspect
from itertools import zip_longest
from pathlib import Path
import re
import shutil
import tempfile
import warnings

from django_catalog_sites import FIXTURES, REPO, ROOT, compile_native
from django_language_header_cases import compare

LEDGER = REPO / "docs/django-warning-filter-sites.md"


def select_sites():
    used = set()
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
        "template",
        "catalog",
        "view-catalog",
        "diagnostic",
    ):
        doc = LEDGER.parent / f"django-{batch}-sites.md"
        used.update(
            (p, int(n))
            for p, n in re.findall(
                r"^\d+\. `(django/[^` :]+\.py):(\d+):", doc.read_text(), re.M
            )
        )
    modules = []
    for file in sorted(ROOT.rglob("*.py")):
        path = "django/" + file.relative_to(ROOT).as_posix()
        lines = {}
        for node in ast.walk(ast.parse(file.read_bytes())):
            if (
                not isinstance(node, (ast.stmt, ast.Call))
                or (path, node.lineno) in used
            ):
                continue
            name = type(node).__name__
            # Prefer the call on a line to its containing statement.
            if node.lineno not in lines or isinstance(node, ast.Call):
                lines[node.lineno] = (path, node.lineno, node.col_offset + 1, name)
        if lines:
            modules.append([lines[n] for n in sorted(lines)])
    sites = sorted([s for row in zip_longest(*modules) for s in row if s][:15000])
    assert len(sites) == len({(p, n) for p, n, _, _ in sites}) == 15000
    return sites


def prepare(work):
    source = Path(warnings.__file__).read_text()
    func = next(
        n
        for n in ast.parse(source).body
        if isinstance(n, ast.FunctionDef) and n.name == "warn_explicit"
    )
    loop = next(
        n
        for n in func.body
        if isinstance(n, ast.For)
        and isinstance(n.iter, ast.Name)
        and n.iter.id == "filters"
    )
    selection = "".join(source.splitlines(True)[loop.lineno - 1 : loop.end_lineno])
    (work / "filter_source.py").write_text(
        'filters = []\ndefaultaction = "default"\ndef _filters_mutated():\n    pass\n'
        + inspect.getsource(warnings._add_filter)
        + inspect.getsource(warnings.filterwarnings)
        + "\ndef select_action(text, category, module, lineno):\n"
        + selection
        + "    return action\n"
    )
    entry = work / "sites.py"
    shutil.copyfile(FIXTURES / "django_warning_filters.py", entry)
    return entry


def check(args, work):
    entry = prepare(work)
    binary = work / "django-warning-filters"
    compile_native(entry, binary, args.baseline)
    configure = next(
        n
        for n in ast.parse(entry.read_text()).body
        if isinstance(n, ast.FunctionDef) and n.name == "configure"
    )
    namespace = {}
    exec(
        compile(ast.Module(body=[configure], type_ignores=[]), str(entry), "exec"),
        namespace,
    )
    rows, outcomes = [], []
    sites = select_sites()
    with warnings.catch_warnings(record=True) as emitted:
        warnings.resetwarnings()
        namespace["configure"](warnings.filterwarnings)
        for i, (path, lineno, _, kind) in enumerate(sites):
            module = path[:-3].removesuffix("/__init__").replace("/", ".")
            message = f"{kind} at {module}"
            category = (UserWarning, ResourceWarning)[i % 2]
            rows.append(f"{module}\t{lineno}\t{('user', 'resource')[i % 2]}\t{message}")
            emitted.clear()
            try:
                warnings.warn_explicit(
                    message, category, path, lineno, module=module, registry={}
                )
            except Warning as e:
                assert type(e) is category and str(e) == message
                outcomes.append("error")
            else:
                outcomes.append("emit" if emitted else "ignore")
    assert set(outcomes) == {"emit", "error", "ignore"}
    inputs = ("\n".join(rows) + "\n").encode()
    expected = ("\n".join(outcomes) + "\n").encode()
    compare(binary, inputs, expected)
    listing = [
        "# Django warning-filter decisions\n",
        "Each row is a distinct Django 5.2.15 source line excluded from earlier inventories. "
        "The fixture supplies a warning with the named syntax kind and module at that line. "
        "The outcome is from CPython warn_explicit with an empty per-call registry.\n",
    ]
    for i, ((path, line, col, kind), outcome) in enumerate(zip(sites, outcomes), 1):
        listing.append(
            f"{i}. `{path}:{line}:{col}` — {kind} · {('UserWarning', 'ResourceWarning')[(i - 1) % 2]} · {outcome}"
        )
    manifest = "\n".join(listing) + "\n"
    if args.write_ledger:
        LEDGER.write_text(manifest)
    else:
        assert LEDGER.read_text() == manifest
    if args.save:
        args.save.mkdir(exist_ok=True, parents=True)
        shutil.copy2(binary, args.save / binary.name)
        (args.save / "inputs.tsv").write_bytes(inputs)
        (args.save / "expected").write_bytes(expected)
        (args.save / "replay.sh").write_text(
            'set -eu\ncd "$(dirname "$0")"\ntmp=$(mktemp)\ntrap \'rm -f "$tmp"\' EXIT\n'
            './django-warning-filters < inputs.tsv > "$tmp"\ncmp expected "$tmp"\n'
        )
    print(
        f"{len(sites)} warning-filter decisions across {len(set(p for p, *_ in sites))} files matched CPython: {dict(Counter(outcomes))}"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    with tempfile.TemporaryDirectory() as directory:
        check(parser.parse_args(), Path(directory))
