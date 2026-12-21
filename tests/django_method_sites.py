"""Differential acceptance for unchanged Django method definitions in plain receiver classes."""

import argparse
import ast
import inspect
from collections import Counter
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
BUILTINS = {"str", "int", "len", "tuple", "list", "bool", "isinstance", "dict", "float"}
METHODS = {
    "upper",
    "lower",
    "strip",
    "split",
    "startswith",
    "endswith",
    "get",
    "append",
    "copy",
    "items",
    "keys",
    "values",
}
EXPRS = (
    ast.Constant,
    ast.Name,
    ast.Attribute,
    ast.Subscript,
    ast.Slice,
    ast.List,
    ast.Tuple,
    ast.Dict,
    ast.Call,
    ast.BoolOp,
    ast.Compare,
    ast.IfExp,
    ast.UnaryOp,
    ast.BinOp,
    ast.JoinedStr,
    ast.FormattedValue,
)
STATEMENTS = (ast.Return, ast.Assign, ast.Expr, ast.If, ast.Pass)
DECORATORS = {"staticmethod", "classmethod", "property"}


def candidate(fn):
    if (
        fn.name.startswith("__")
        or len(fn.decorator_list) > 1
        or fn.args.vararg
        or fn.args.kwarg
        or fn.args.kwonlyargs
        or fn.returns
    ):
        return
    args = fn.args.posonlyargs + fn.args.args
    kind = "instance"
    if fn.decorator_list:
        d = fn.decorator_list[0]
        if not isinstance(d, ast.Name) or d.id not in DECORATORS:
            return
        kind = d.id
    if kind != "staticmethod" and (not args or args[0].arg not in {"self", "cls"}):
        return
    if kind == "property" and len(args) != 1:
        return
    if any(a.annotation or a.arg in BUILTINS for a in args) or not all(
        isinstance(v, ast.Constant)
        and isinstance(v.value, (type(None), bool, int, str))
        for v in fn.args.defaults
    ):
        return
    names = {a.arg for a in args}
    receiver = args[0].arg if kind != "staticmethod" else None
    nodes = [n for stmt in fn.body for n in ast.walk(stmt)]
    names.update(
        n.id for n in nodes if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)
    )
    called = {id(n.func) for n in nodes if isinstance(n, ast.Call)}
    fields = set()
    for n in nodes:
        if isinstance(n, ast.Name) and n.id not in names | BUILTINS:
            return
        if isinstance(n, ast.Call):
            if n.keywords or not (
                isinstance(n.func, ast.Name)
                and n.func.id in BUILTINS - {"dict", "float"}
                or isinstance(n.func, ast.Attribute)
                and n.func.attr in METHODS
            ):
                return
        if isinstance(n, ast.Attribute):
            if (
                isinstance(n.value, ast.Name)
                and n.value.id == receiver
                and id(n) not in called
            ):
                if n.attr.startswith("__") or n.attr == fn.name:
                    return
                fields.add(n.attr)
            elif n.attr not in METHODS or id(n) not in called:
                return
        if isinstance(n, ast.Dict) and any(
            not isinstance(k, ast.Constant) or not isinstance(k.value, str)
            for k in n.keys
        ):
            return
        if isinstance(n, ast.Constant) and not isinstance(
            n.value, (str, int, float, bool, type(None))
        ):
            return
        if isinstance(n, ast.FormattedValue) and (
            n.format_spec or n.conversion not in {-1, 114, 115}
        ):
            return
        if isinstance(n, ast.UnaryOp) and not isinstance(
            n.op, (ast.Not, ast.USub, ast.UAdd)
        ):
            return
        if isinstance(n, ast.BinOp) and not isinstance(
            n.op, (ast.Add, ast.Sub, ast.Mult, ast.Mod)
        ):
            return
        if (
            isinstance(n, ast.BinOp)
            and isinstance(n.op, ast.Mod)
            and not isinstance(n.left, ast.Constant)
        ):
            return
        if (
            isinstance(n, ast.Compare)
            and any(isinstance(op, (ast.Is, ast.IsNot)) for op in n.ops)
            and not any(
                isinstance(v, ast.Constant) and v.value is None
                for v in [n.left, *n.comparators]
            )
        ):
            return
        if isinstance(n, ast.Slice) and n.step:
            return
        if isinstance(n, ast.expr) and not isinstance(n, EXPRS):
            return
        if isinstance(n, ast.stmt) and not isinstance(n, STATEMENTS):
            return
        if isinstance(n, ast.Assign) and (
            len(n.targets) != 1
            or not isinstance(n.targets[0], (ast.Name, ast.Attribute))
        ):
            return
    return (
        kind,
        sorted(fields),
        len(args) - (kind != "staticmethod"),
        len(fn.args.defaults),
    )


def invocation(cls, name, kind, fields, args, seed):
    owner = cls if kind in {"classmethod", "staticmethod"} else "instance"
    lines = [f"instance={cls}()"]
    for field in fields:
        lines.append(f"{owner}.{field}={seed!r}")
    target = f"{owner}.{name}"
    call = (
        target
        if kind == "property"
        else f"{target}({', '.join(repr(seed) for _ in range(args))})"
    )
    lines.extend(
        [
            f"result={call}",
            f"print(result if not isinstance(result,{cls}) else 'receiver')",
            "print(instance.__dict__)",
        ]
    )
    return "\n".join(lines)


def inventory():
    previous = set()
    for batch in ("type", "collection", "mapping", "constructor"):
        ledger = REPO / "docs" / f"django-{batch}-sites.md"
        previous.update(
            re.findall(r"^\d+\. `django/([^`]+)`", ledger.read_text(), re.M)
        )
    rows = []
    for path in sorted(ROOT.rglob("*.py")):
        text = path.read_text()
        for owner in ast.walk(ast.parse(text)):
            if not isinstance(owner, ast.ClassDef):
                continue
            for fn in owner.body:
                if not isinstance(fn, ast.FunctionDef):
                    continue
                info = candidate(fn)
                if info is None:
                    continue
                kind, fields, arity, defaults = info
                loc = f"{path.relative_to(ROOT)}:{fn.lineno}:{fn.col_offset + 1}"
                if loc in previous:
                    continue
                first = fn.decorator_list[0].lineno if fn.decorator_list else fn.lineno
                source = dedent("\n".join(text.splitlines()[first - 1 : fn.end_lineno]))
                if not source.startswith(("def ", "@")):
                    continue
                cls = "MethodFixture"
                definition = f"class {cls}:\n" + indent(source, "    ")
                samples = []
                # Only the constrained method AST above runs during fixture selection.
                for value in [3, "", "ab", 0, None]:
                    n = arity if not samples else arity - defaults
                    env = {"print": lambda *args: None}
                    body = invocation(cls, fn.name, kind, fields, n, value)
                    try:
                        exec(definition + "\n" + body, env)
                    except (
                        TypeError,
                        AttributeError,
                        ValueError,
                        KeyError,
                        IndexError,
                        ZeroDivisionError,
                    ):
                        continue
                    if callable(env["result"]):
                        continue
                    if env["result"] is not env["instance"] and " object at 0x" in repr(
                        env["result"]
                    ):
                        continue
                    if " object at 0x" in repr(env["instance"].__dict__):
                        continue
                    samples.append((n, value))
                    if len(samples) == 2:
                        break
                if samples:
                    substantive = any(
                        not isinstance(s, (ast.Pass, ast.Expr)) for s in fn.body
                    )
                    rows.append(
                        (
                            not substantive,
                            loc,
                            owner.name,
                            fn.name,
                            kind,
                            source,
                            fields,
                            samples,
                        )
                    )
    rows.sort(key=lambda x: (x[0], x[1].split(":")[0], int(x[1].split(":")[1])))
    assert len(rows) >= 500, len(rows)
    assert len({row[1] for row in rows}) == len(rows)
    return rows[:500]


def integration_cases():
    # Keep the stdlib implementation verbatim, including its imported aliases.
    elements = inspect.getsource(Counter.elements)
    converters = (ROOT / "urls/converters.py").read_text()
    classes = [
        ast.get_source_segment(converters, node)
        for node in ast.parse(converters).body
        if isinstance(node, ast.ClassDef)
        and node.name in {"IntConverter", "StringConverter"}
    ]
    assert len(classes) == 2
    return (
        "\n".join(classes)
        + """
numeric = IntConverter()
print(numeric.regex)
print(numeric.to_python("0017"))
print(numeric.to_url(17))
string = StringConverter()
print(string.regex)
print(string.to_python("hello-world"))
print(string.to_url("hello-world"))
"""
        + "from itertools import chain as _chain, starmap as _starmap, repeat as _repeat\n"
        "class CounterFixture:\n"
        "    def items(self):\n        return self.counts.items()\n"
        + elements
        + """
counter = CounterFixture()
counter.counts = {"a": 2, "b": -2, "c": 1}
stream = counter.elements()
print(list(stream))
print(list(stream))
for item in _repeat(7):
    print(item)
    break
print(list(_chain("xy", (), [3])))

class Sample:
    tag = "sample"
    def append(self, value="!"):
        return self.tag + value
    @property
    def label(self):
        return self.append()
    @classmethod
    def name(cls):
        return cls.__name__
    @staticmethod
    def total(a, b):
        return a + b

sample = Sample()
retained = sample.append
print(retained(" OK"))
print(sample.label)
print(sample.name())
print(Sample.total(3, 4))
print(sample.append == retained)
print(Sample().append == retained)
items = []
items.append("list")
print(items)
"""
    )


def run(opts):
    assert django.get_version() == "5.2.15"
    rows = inventory()
    compiler = REPO / "target/debug/rzha"
    lines = [
        "# 500 Django method definitions",
        "",
        "Locations identify the original Django 5.2.15 method. Each complete method is compiled in a plain fixture class with representative arguments and receiver fields. Decorators listed here are included in the compiled definition.",
        "",
    ]
    expected_output = bytearray()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        entry, out, binary = work / "entry.py", work / "out", work / "program"
        for start in range(0, 500, 20):
            program = [integration_cases()] if start == 0 else []
            for idx, (_, loc, owner, name, kind, source, fields, samples) in enumerate(
                rows[start : start + 20], start + 1
            ):
                cls = f"Fixture{idx}"
                definition = f"class {cls}:\n" + indent(source, "    ")
                if opts.baseline:
                    entry.write_text(definition + "\n")
                    old = subprocess.run(
                        [opts.baseline, entry, out], capture_output=True
                    )
                    assert old.returncode == 2, (loc, old)
                program.append(definition)
                for n, value in samples:
                    program.append(invocation(cls, name, kind, fields, n, value))
                lines.append(f"{idx}. `django/{loc}` · `{owner}.{name}` ({kind})")
            entry.write_text("\n".join(program) + "\n")
            expected = subprocess.check_output([sys.executable, entry])
            proc = subprocess.run([compiler, entry, out, "--python", sys.executable])
            if proc.returncode:
                import json

                src = entry.read_bytes()
                for e in json.loads((out / "report.json").read_text())[
                    "compilation_errors"
                ][:6]:
                    offset = int(e.rsplit("byte ", 1)[1])
                    print(e, src[max(0, offset - 50) : offset + 100], flush=True)
                raise RuntimeError(f"translation failed at batch {start}")
            subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
            execution = subprocess.run([binary], capture_output=True)
            if execution.returncode:
                raise AssertionError(
                    (start, execution.stderr, len(execution.stdout.splitlines()))
                )
            actual = execution.stdout
            assert actual == expected, (
                start,
                [
                    (a, b)
                    for a, b in zip(actual.splitlines(), expected.splitlines())
                    if a != b
                ][:4],
            )
            expected_output.extend(expected)
            if opts.save:
                opts.save.mkdir(exist_ok=True, parents=True)
                shutil.copy2(binary, opts.save / f"batch-{start:03}")
    if opts.save:
        (opts.save / "expected").write_bytes(expected_output)
    ledger = "\n".join(lines) + "\n"
    if opts.ledger:
        opts.ledger.write_text(ledger)
    else:
        assert ledger == (REPO / "docs/django-method-sites.md").read_text()
    print(
        Counter(r[4] for r in rows),
        len({r[1].split(":")[0] for r in rows}),
        "files",
        sum(len(r[7]) for r in rows),
        "invocations",
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for flag in ("--baseline", "--ledger", "--save"):
        parser.add_argument(flag, type=Path)
    run(parser.parse_args())
