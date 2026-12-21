"""Compile 500 original Django super() expressions and compare dispatch with CPython."""

import argparse
import ast
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from textwrap import dedent, indent

import django

ROOT = Path(django.__file__).parent
REPO = Path(__file__).resolve().parents[1]
LEDGER = REPO / "docs/django-super-sites.md"
COMPILER = REPO / "target/debug/rzha"


@dataclass
class Site:
    location: str
    owner: str
    method: str
    target: str
    expression: str
    arity: int
    inputs: list[str]
    classmethod: bool
    complete: str | None


def inventory():
    previous = set()
    for batch in ("type", "collection", "mapping", "constructor", "method"):
        text = (REPO / f"docs/django-{batch}-sites.md").read_text()
        previous.update(re.findall(r"^\d+\. `django/([^`]+)`", text, re.M))
    sites = []
    for path in sorted(ROOT.rglob("*.py")):
        text = path.read_text()
        tree = ast.parse(text)
        parents = {
            child: node
            for node in ast.walk(tree)
            for child in ast.iter_child_nodes(node)
        }
        for call in ast.walk(tree):
            if not isinstance(call, ast.Call) or not isinstance(
                call.func, ast.Attribute
            ):
                continue
            target = call.func.attr
            proxy = call.func.value
            if not (
                isinstance(proxy, ast.Call)
                and isinstance(proxy.func, ast.Name)
                and proxy.func.id == "super"
                and not (proxy.args or proxy.keywords)
            ):
                continue
            if (target.startswith("__") and target != "__init__") or call.keywords:
                continue
            if not all(
                isinstance(arg, ast.Name)
                or isinstance(arg, ast.Constant)
                and isinstance(arg.value, (str, int, bool, type(None)))
                for arg in call.args
            ):
                continue
            inputs = sorted({arg.id for arg in call.args if isinstance(arg, ast.Name)})
            if set(inputs) & {"cls", "self", "str", "len", "print", "super", "divmod"}:
                continue
            fn = call
            while fn in parents and not isinstance(
                fn, (ast.FunctionDef, ast.Lambda, ast.AsyncFunctionDef)
            ):
                fn = parents[fn]
            if not isinstance(fn, ast.FunctionDef) or not isinstance(
                parents.get(fn), ast.ClassDef
            ):
                continue
            args = fn.args.posonlyargs + fn.args.args
            if not args or args[0].arg not in {"self", "cls"}:
                continue
            is_class = any(
                isinstance(d, ast.Name) and d.id == "classmethod"
                for d in fn.decorator_list
            )
            if (args[0].arg == "cls") != is_class or target == "__init__" and is_class:
                continue
            loc = f"{path.relative_to(ROOT)}:{call.lineno}:{call.col_offset + 1}"
            if loc in previous:
                continue
            complete = None
            body = fn.body[1:] if ast.get_docstring(fn) is not None else fn.body
            if (
                fn.name == target == "__init__"
                and len(body) == 1
                and isinstance(body[0], ast.Expr)
                and body[0].value is call
                and not fn.decorator_list
                and not fn.returns
                and not (fn.args.vararg or fn.args.kwarg or fn.args.kwonlyargs)
                and not any(arg.annotation for arg in args)
                and all(isinstance(v, ast.Constant) for v in fn.args.defaults)
                and set(inputs) <= {arg.arg for arg in args[1:]}
            ):
                complete = dedent(
                    "\n".join(text.splitlines()[fn.lineno - 1 : fn.end_lineno])
                )
                inputs = [arg.arg for arg in args[1:]]
            sites.append(
                Site(
                    loc,
                    parents[fn].name,
                    fn.name,
                    target,
                    ast.get_source_segment(text, call),
                    len(call.args),
                    inputs,
                    is_class,
                    complete,
                )
            )
    sites.sort(
        key=lambda s: (
            not s.complete,
            s.location.split(":")[0],
            *map(int, s.location.split(":")[1:]),
        )
    )
    result = sites[:500]
    assert len({s.location for s in result}) == 500
    return result


def fixture(idx, site):
    base, child, leaf = (f"{kind}{idx}" for kind in ("Parent", "Child", "Leaf"))
    init = site.target == "__init__"
    receiver = "cls" if site.classmethod else "self"
    decorator = "@classmethod\n" if site.classmethod else ""
    params = [f"p{i}" for i in range(site.arity)]
    signature = ", ".join([receiver, *params])
    observed = ", ".join([f"{receiver}.marker", *params])
    action = "self.seen =" if init else "return"
    parent_method = (
        f"{decorator}def {site.target}({signature}):\n    {action} ({observed},)"
    )
    parent = f"class {base}:\n    marker = 'parent'\n" + indent(parent_method, "    ")
    signature = ", ".join([receiver, *site.inputs])
    statement = ("" if init else "return ") + "(" + site.expression + ")"
    override = (
        site.complete
        or f"{decorator}def {site.target}({signature}):\n" + indent(statement, "    ")
    )
    subclass = f"class {child}({base}):\n    marker = 'child'\n" + indent(
        override, "    "
    )
    program = [parent, subclass, f"class {leaf}({child}):\n    marker = 'leaf'"]
    # Run the same override on two receiver types. The payload records positional order.
    for cls in (child, leaf):
        values = ", ".join(repr(f"{name}-{idx}") for name in site.inputs)
        if init:
            program.extend([f"instance = {cls}({values})", "print(instance.seen)"])
        else:
            owner = cls if site.classmethod else cls + "()"
            program.append(f"print({owner}.{site.target}({values}))")
    return "\n".join(program)


def integration(work):
    text = (ROOT / "urls/converters.py").read_text()
    converters = [
        ast.get_source_segment(text, n)
        for n in ast.parse(text).body
        if isinstance(n, ast.ClassDef)
        and n.name in {"StringConverter", "SlugConverter", "PathConverter"}
    ]
    assert len(converters) == 3
    (work / "converter_base.py").write_text(converters[0] + "\n")
    # Also exercise a qualified parent imported from another source module.
    converters = [
        "import converter_base",
        *converters,
        "class ImportedConverter(converter_base.StringConverter):\n"
        "    def to_url(self, value):\n        return super().to_url(value)",
        "print(ImportedConverter().to_url('across-modules'))",
        "print(ImportedConverter.__bases__)",
    ]
    db_source = (ROOT / "db/utils.py").read_text()
    errors = [
        n
        for n in ast.parse(db_source).body
        if isinstance(n, ast.ClassDef)
        and len(n.bases) == 1
        and isinstance(n.bases[0], ast.Name)
        and n.bases[0].id in {"Exception", "Error", "DatabaseError"}
    ]
    assert len(errors) == 9
    database = [ast.get_source_segment(db_source, n) for n in errors]
    for n in errors:
        database.extend(
            [
                f"error = {n.name}('detail', 7)",
                "print(error.args)",
                "print(type(error).__mro__)",
                "print(isinstance(error,DatabaseError))",
            ]
        )
    return (
        "\n".join(converters + database)
        + """
from keyword import iskeyword, issoftkeyword, kwlist, softkwlist
import sys
print(sys.platform)
print(sys.maxsize)
for word in kwlist:
    print(iskeyword(word))
for word in softkwlist:
    print(issoftkeyword(word))
print(iskeyword.__name__)
print("def" in iskeyword.__self__)
print(iskeyword("urlpatterns"))
print(issoftkeyword("def"))
print(SlugConverter().to_url("hello-world"))
print(PathConverter().to_python("hello/world"))
print(SlugConverter.regex)
print(PathConverter.regex)
print(SlugConverter.__bases__)
print(issubclass(PathConverter,StringConverter))
print(isinstance(SlugConverter(),StringConverter))

class Root:
    def __init__(self, n=7):
        super().__init__()
        self.n = n
    @property
    def number(self):
        return self.n
    @staticmethod
    def tag():
        return "root"
    @classmethod
    def kind(cls):
        return cls.__name__
class Middle(Root):
    def number_from_parent(self):
        return super().number
    def identity(self):
        return self
    def capture(self):
        return super().kind
    def tag_from_parent(self):
        return super().tag()
class End(Middle):
    pass
instance = End()
f = instance.capture()
print(f())
print(instance.identity().number_from_parent())
print(instance.tag_from_parent())
print(End.__mro__)
print(End.__dict__.keys())
"""
    )


def run(opts):
    assert django.get_version() == "5.2.15"
    sites = inventory()
    ledger = [
        "# 500 Django superclass calls",
        "",
        "Each entry identifies an unchanged Django 5.2.15 call by file, line, and one-based byte column. "
        "Fixture parents record the receiver and positional arguments. Each override runs on its defining "
        "subclass and on a further subclass. Complete constructors are marked.",
        "",
    ]
    expected_output = bytearray()
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        entry, out, binary = work / "entry.py", work / "out", work / "program"
        for start in range(0, len(sites), 20):
            snippets = [integration(work)] if start == 0 else []
            for idx, site in enumerate(sites[start : start + 20], start + 1):
                code = fixture(idx, site)
                if opts.baseline:
                    entry.write_text(code + "\n")
                    old = subprocess.run(
                        [opts.baseline, entry, out], capture_output=True
                    )
                    assert old.returncode == 2, (site.location, old)
                snippets.append(code)
                kind = (
                    "complete constructor"
                    if site.complete
                    else "class method"
                    if site.classmethod
                    else "constructor call"
                    if site.target == "__init__"
                    else "instance method"
                )
                ledger.append(
                    f"{idx}. `django/{site.location}` · `{site.owner}.{site.method}` ({kind}) — `{' '.join(site.expression.split())}`"
                )
            entry.write_text("\n".join(snippets) + "\n")
            expected = subprocess.check_output([sys.executable, entry])
            subprocess.run(
                [COMPILER, entry, out, "--python", sys.executable], check=True
            )
            subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
            assert subprocess.check_output([binary]) == expected, start
            expected_output.extend(expected)
            if opts.save:
                opts.save.mkdir(exist_ok=True, parents=True)
                shutil.copy2(binary, opts.save / f"batch-{start:03}")
    if opts.save:
        (opts.save / "expected").write_bytes(expected_output)
    report = "\n".join(ledger) + "\n"
    if opts.ledger:
        opts.ledger.write_text(report)
    else:
        assert LEDGER.read_text() == report
    print(
        len(sites),
        "sites across",
        len({s.location.split(":")[0] for s in sites}),
        "files;",
        len({s.target for s in sites}),
        "distinct superclass members;",
        sum(s.complete is not None for s in sites),
        "complete constructors;",
        Counter(
            "constructor"
            if s.target == "__init__"
            else "class"
            if s.classmethod
            else "instance"
            for s in sites
        ),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for flag in ("--baseline", "--save", "--ledger"):
        parser.add_argument(flag, type=Path)
    run(parser.parse_args())
