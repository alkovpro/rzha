"""Run Django's utils.inspect helpers on signatures from its pinned source."""

import argparse
import ast
from collections import Counter, defaultdict
from contextlib import redirect_stdout
from dataclasses import dataclass
import difflib
import inspect
from io import StringIO
from itertools import chain
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from textwrap import indent
from types import CellType, FunctionType, MethodType

import django
from django.utils import inspect as django_inspect

from django_call_sites import COMPILER, REPO, RESERVED, ROOT, scalar
from django_definition_sites import original_code

LEDGER = REPO / "docs/django-parameter-sites.md"
BATCH = 96


@dataclass
class Callback:
    file: str
    qualname: str
    node: ast.FunctionDef
    kind: str
    sites: list[tuple[str, str, str]]


def declarations(tree, prefix="", in_class=False):
    for node in ast.iter_child_nodes(tree):
        if isinstance(node, ast.ClassDef):
            yield from declarations(node, prefix + node.name + ".", True)
        elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            if isinstance(node, ast.FunctionDef):
                yield prefix + node.name, in_class, node
            yield from declarations(node, prefix + node.name + ".<locals>.")
        else:
            yield from declarations(node, prefix, in_class)


def inventory():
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
    ):
        prior = LEDGER.parent / f"django-{batch}-sites.md"
        used.update(re.findall(r"^\d+\. `django/([^`]+)`", prior.read_text(), re.M))
    groups = defaultdict(list)
    previously_sampled_defs = []
    for file in sorted(ROOT.rglob("*.py")):
        rel = file.relative_to(ROOT).as_posix()
        for qualname, cls, node in declarations(ast.parse(file.read_bytes())):
            decorators = [ast.unparse(d) for d in node.decorator_list]
            if decorators and (
                not cls or decorators not in (["classmethod"], ["staticmethod"])
            ):
                continue
            kind = decorators[0] if decorators else ("method" if cls else "function")
            a = node.args
            categories = (
                (a.posonlyargs, "positional-only"),
                (a.args, "positional-or-keyword"),
                ([a.vararg] if a.vararg else [], "variadic positional"),
                (a.kwonlyargs, "keyword-only"),
                ([a.kwarg] if a.kwarg else [], "variadic keyword"),
            )
            if (
                node.returns
                or any(
                    p.annotation or p.arg in RESERVED
                    for params, _ in categories
                    for p in params
                )
                or not all(
                    scalar(d) for d in a.defaults + [d for d in a.kw_defaults if d]
                )
                or (kind in ("method", "classmethod") and not (a.posonlyargs or a.args))
            ):
                continue
            sites = [
                (f"{rel}:{p.lineno}:{p.col_offset + 1}", p.arg, category)
                for params, category in categories
                for p in params
            ]
            if not sites or any(loc in used for loc, _, _ in sites):
                continue
            cb = Callback(rel, qualname, node, kind, sites)
            if f"{rel}:{node.lineno}:{node.col_offset + 1}" in used:
                previously_sampled_defs.append(cb)
            else:
                groups[rel].append(cb)
    selected = []
    remaining = 5000
    by_depth = (
        rows[depth]
        for depth in range(max(map(len, groups.values())))
        for rows in groups.values()
        if depth < len(rows)
    )
    for cb in chain(by_depth, previously_sampled_defs):
        cb.sites = cb.sites[:remaining]
        selected.append(cb)
        remaining -= len(cb.sites)
        if not remaining:
            locations = {loc for cb in selected for loc, _, _ in cb.sites}
            assert len(locations) == 5000 and locations.isdisjoint(used)
            return sorted(selected, key=lambda cb: (cb.file, cb.node.lineno))
    raise AssertionError(f"missing {remaining} source sites")


def original(cb):
    (code,) = (
        c
        for c in original_code(cb.file)[cb.qualname]
        if c.co_firstlineno == min(n.lineno for n in [cb.node, *cb.node.decorator_list])
    )
    args = cb.node.args
    fn = FunctionType(
        code,
        {},
        argdefs=tuple(map(ast.literal_eval, args.defaults)),
        closure=tuple(CellType(None) for _ in code.co_freevars) or None,
    )
    fn.__kwdefaults__ = {
        p.arg: ast.literal_eval(d)
        for p, d in zip(args.kwonlyargs, args.kw_defaults)
        if d is not None
    }
    return fn


OBSERVE = """def observe(fn, names):
    print(str(inspect.signature(fn)))
    print(helpers.get_func_args(fn))
    print(helpers.get_func_full_args(fn))
    print((helpers.func_accepts_kwargs(fn), helpers.func_accepts_var_args(fn), helpers.method_has_no_args(fn)))
    print([helpers.func_supports_parameter(fn, name) for name in names])
    print(helpers.func_supports_parameter(fn, '__missing_probe_parameter__'))
"""


def projection(cb, idx):
    args = ast.unparse(cb.node.args)
    if cb.kind == "function":
        name = f"callback_{idx}"
        return f"def {name}({args}):\n    pass", [name]
    owner = f"Owner_{idx}"
    source = f"def callback({args}):\n    pass"
    if cb.kind != "method":
        source = f"@{cb.kind}\n" + source
    targets = [f"{owner}.callback"]
    if cb.kind == "method":
        targets.append(f"{owner}().callback")
    return f"class {owner}:\n" + indent(source, "    "), targets


def transpile(compiler, entry, out):
    return subprocess.run(
        [compiler, entry, out, "--python", sys.executable], capture_output=True
    )


def diagnostic(out):
    return json.loads((out / "report.json").read_text())["compilation_errors"]


def prepare_django_module(work, relative):
    target = work / "django" / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    for pkg in (target.parent, target.parent.parent):
        (pkg / "__init__.py").touch()
    source = (ROOT / relative).read_text()
    if relative == "utils/inspect.py":
        # Select the installed pre-3.14 signature path. The context manager
        # for deferred annotations is unrelated to these signature probes.
        assert not django_inspect.PY314
        module = ast.parse(source)
        module.body = [
            node for node in module.body
            if not isinstance(node, (ast.ImportFrom, ast.If))
            and not (isinstance(node, ast.Import) and node.names[0].name == "threading")
            and not (isinstance(node, ast.FunctionDef) and node.name == "lazy_annotations")
        ]
        signature = next(n for n in module.body if getattr(n, "name", "") == "signature")
        branch = signature.body[-1]
        assert isinstance(branch, ast.If) and ast.unparse(branch.test) == "PY314"
        signature.body[-1:] = branch.orelse
        source = ast.unparse(module)
    else:
        assert relative == "urls/converters.py"
        source = source.replace("@functools.cache\n", "@functools.lru_cache(maxsize=None)\n")
    target.write_text(source)


def compile_native(entry, out, binary):
    result = transpile(COMPILER, entry, out)
    assert result.returncode == 0, (
        diagnostic(out) if (out / "report.json").exists() else result.stderr
    )
    subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
    return subprocess.check_output([binary])


def check_integration(work, save=None):
    for source in ("utils/inspect.py", "urls/converters.py"):
        prepare_django_module(work, source)
    # Validate the warning emitted when replacing the built-in slug converter.
    (work / "warnings.py").write_text(
        "def warn(message, category, stacklevel=1):\n"
        "    assert category.__name__ == 'RemovedInDjango60Warning'\n"
        "    assert stacklevel == 2\n"
        "    assert message.startswith(\"Converter 'slug' is already registered.\")\n"
    )
    (work / "django/utils/deprecation.py").write_text(
        "class RemovedInDjango60Warning:\n    pass\n"
    )
    (work / "django/urls/resolvers.py").write_text(
        "import functools\n@functools.lru_cache()\n"
        "def _route_to_regex(route, is_endpoint):\n    assert False\n"
    )
    entry = work / "integration.py"
    shutil.copyfile(REPO / "tests/fixtures/django_inspect_routes.py", entry)
    actual = compile_native(entry, work / "out", work / "native")
    expected = subprocess.check_output([sys.executable, "-I", entry])
    assert actual == expected, list(
        difflib.unified_diff(
            expected.decode().splitlines(), actual.decode().splitlines()
        )
    )[:40]
    if save:
        shutil.copy2(work / "native", save / "integration")
        (save / "integration.expected").write_bytes(expected)


def run(opts):
    assert django.get_version() == "5.2.15"
    cases = inventory()
    ledger = [
        "# 5,000 Django parameter declarations verified by native callable inspection",
        "",
        "Each row identifies a parameter in Django 5.2.15 by one-based line and byte column. "
        "The native test compiles the pre-3.14 signature helpers from django/utils/inspect.py with isolated callback "
        "signatures and scalar defaults. It compares argument helpers and signature text with "
        "CPython using code objects from the original callback definitions. Ordinary methods "
        "are checked both bound and unbound. Callback bodies and Django package startup are outside this test.",
        "",
    ]
    for cb in cases:
        for loc, name, category in cb.sites:
            ledger.append(
                f"{len(ledger) - 3}. `django/{loc}` — `{cb.qualname}` · `{name}` · {category}"
            )
    listing = "\n".join(ledger) + "\n"
    if not opts.write_ledger:
        assert LEDGER.read_text() == listing, (
            "parameter inventory differs from checked-in ledger"
        )
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        check_integration(Path(tmp).resolve(), opts.save)
    expected_all = bytearray()
    namespace = {"inspect": inspect, "helpers": django_inspect}
    exec(OBSERVE, namespace)
    for start in range(0, len(cases), BATCH):
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            prepare_django_module(work, "utils/inspect.py")
            entry, out, binary = work / "entry.py", work / "out", work / "native"
            contents = [
                "import django.utils.inspect as helpers",
                "import inspect",
                OBSERVE,
            ]
            expected = StringIO()
            for i, cb in enumerate(cases[start : start + BATCH]):
                source, targets = projection(cb, i)
                contents.append(source)
                names = tuple(name for _, name, _ in cb.sites)
                fn = original(cb)
                probes = [MethodType(fn, type) if cb.kind == "classmethod" else fn]
                if cb.kind == "method":
                    probes.append(MethodType(fn, object()))
                for target, original_target in zip(targets, probes, strict=True):
                    contents.append(f"observe({target}, {names!r})")
                    with redirect_stdout(expected):
                        namespace["observe"](original_target, names)
            entry.write_text("\n".join(contents) + "\n")
            if opts.baseline:
                assert transpile(opts.baseline, entry, out).returncode == 2
                assert any(
                    "django.utils.inspect -> functools" in e for e in diagnostic(out)
                ), diagnostic(out)
            actual = compile_native(entry, out, binary)
            reference = expected.getvalue().encode()
            if actual != reference:
                raise AssertionError(
                    "\n".join(
                        list(
                            difflib.unified_diff(
                                reference.decode().splitlines(),
                                actual.decode().splitlines(),
                            )
                        )[:40]
                    )
                )
            if opts.save:
                shutil.copy2(binary, opts.save / f"batch-{start // BATCH:03}")
                expected_all.extend(reference)
    if opts.save:
        (opts.save / "expected").write_bytes(expected_all)
    if opts.write_ledger:
        LEDGER.write_text(listing)
    print(
        f"5000 parameter sites across {len(cases)} callables in {len({c.file for c in cases})} modules matched CPython"
    )
    print(dict(Counter(category for cb in cases for _, _, category in cb.sites)))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--save", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    run(parser.parse_args())
