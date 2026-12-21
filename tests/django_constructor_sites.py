"""Compile 500 distinct constructor field assignments from the pinned Django sources."""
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


@dataclass
class Constructor:
    path: Path
    owner: str
    arguments: list
    body: list
    source: str
    complete: bool
    required: int


def source_of(text, node):
    return dedent(ast.get_source_segment(text, node, padded=True))


def supported_value(node, args):
    if isinstance(node, ast.Name):
        return node.id in args
    if isinstance(node, ast.Constant):
        return node.value is None or isinstance(node.value, (str, int, bool))
    if isinstance(node, (ast.List, ast.Tuple)):
        return all(supported_value(e, args) for e in node.elts)
    if isinstance(node, ast.Dict):
        return all(isinstance(k, ast.Constant) and isinstance(k.value, str) for k in node.keys) and all(
            supported_value(v, args) for v in node.values)
    return False


def inventory():
    previous = set()
    for name in ["type", "collection", "mapping"]:
        previous.update(re.findall(r"^\d+\. `django/([^`]+)`", (REPO / f"docs/django-{name}-sites.md").read_text(), re.M))
    whole, slices = [], []
    for path in sorted(ROOT.rglob("*.py")):
        text = path.read_text()
        relative = path.relative_to(ROOT)
        for cls in ast.walk(ast.parse(text)):
            if not isinstance(cls, ast.ClassDef):
                continue
            for fn in cls.body:
                if not isinstance(fn, ast.FunctionDef) or fn.name != "__init__" or fn.decorator_list:
                    continue
                params = fn.args.posonlyargs + fn.args.args
                if not params or params[0].arg != "self":
                    continue
                names = [p.arg for p in params[1:] + fn.args.kwonlyargs]
                if any(n in {"self", "str", "print", "len", "divmod"} for n in names):
                    continue
                body = list(fn.body)
                if body and isinstance(body[0], ast.Expr) and isinstance(body[0].value, ast.Constant):
                    body = body[1:]
                accepted = []
                for stmt in body:
                    if not isinstance(stmt, ast.Assign) or len(stmt.targets) != 1:
                        continue
                    target = stmt.targets[0]
                    if not (isinstance(target, ast.Attribute) and isinstance(target.value, ast.Name)
                            and target.value.id == "self" and not target.attr.startswith("__")):
                        continue
                    loc = f"{relative}:{stmt.lineno}:{stmt.col_offset+1}"
                    if loc not in previous and supported_value(stmt.value, names):
                        accepted.append((loc, source_of(text, stmt), target.attr))
                if not accepted:
                    continue
                complete = (len(accepted) == len(body) and len({v[2] for v in accepted}) == len(accepted)
                            and not (fn.args.vararg or fn.args.kwarg or fn.args.kwonlyargs or fn.returns)
                            and not any(p.annotation for p in params)
                            and all(isinstance(v, ast.Constant) and supported_value(v, []) for v in fn.args.defaults))
                if complete:
                    whole.append(Constructor(relative, cls.name, names, accepted, source_of(text, fn), True,
                                             len(names)-len(fn.args.defaults)))
                else:
                    for row in accepted:
                        s = ast.parse(row[1]).body[0]
                        used = sorted({n.id for n in ast.walk(s.value) if isinstance(n, ast.Name)})
                        signature = ", ".join(["self", *used])
                        init = f"def __init__({signature}):\n" + indent(row[1], "    ")
                        slices.append(Constructor(relative, cls.name, used, [row], init, False, len(used)))
    chosen = []
    seen = set()
    for ctor in whole + slices:
        locations = {v[0] for v in ctor.body}
        if len(seen)+len(locations) > 500 or seen.intersection(locations):
            continue
        chosen.append(ctor)
        seen.update(locations)
        if len(seen) == 500:
            break
    assert len(seen) == 500
    return chosen


def run(opts):
    assert django.get_version() == "5.2.15"
    groups = inventory()
    compiler = REPO / "target/debug/rzha"
    rows = ["# 500 Django constructor assignments", "",
            "Django 5.2.15. Each location gives the file, line and one-based UTF-8 byte column. "
            "Whole constructors retain the original method definition in a plain test class. "
            "Statement tests retain the indicated assignment and supply its input arguments.", ""]
    expected_output = bytearray()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        entry, out, binary = work/"entry.py", work/"out", work/"program"
        # A verified builtin export may be linked without executing its implementation.
        (work/"token_exports.py").write_text(
            "try:\n    from _abc import get_cache_token\nexcept ImportError:\n    marker='fallback'\nelse:\n    marker='native'\n")
        entry.write_text("from token_exports import get_cache_token, marker\nprint(marker)\n")
        subprocess.run([compiler, entry, out, "--python", sys.executable], check=True)
        subprocess.run(["rustc", out/"main.rs", "-o", binary], check=True)
        assert subprocess.check_output([binary]) == subprocess.check_output([sys.executable, entry]) == b"native\n"
        entry.write_text("from token_exports import get_cache_token\nprint(get_cache_token())\n")
        refused = subprocess.run([compiler, entry, out, "--python", sys.executable], capture_output=True)
        assert refused.returncode == 2 and "native call requires implementation: _abc.get_cache_token" in (out/"report.json").read_text()
        count = 0
        for start in range(0, len(groups), 25):
            program = []
            for idx, ctor in enumerate(groups[start:start+25], start):
                wrapper = f"Sample{idx}"
                program.append(f"class {wrapper}:\n" + indent(ctor.source, "    "))
                for loc, stmt, field in ctor.body:
                    count += 1
                    if opts.baseline:
                        signature = ", ".join(["self", *ctor.arguments])
                        entry.write_text(f"def assign({signature}):\n" + indent(stmt, "    ") + "\n")
                        before = subprocess.run([opts.baseline, entry, out], capture_output=True)
                        assert before.returncode == 2, (loc, before)
                    coverage = "whole constructor" if ctor.complete else "statement"
                    rows.append(f"{count}. `django/{loc}` · `{ctor.owner}.__init__` ({coverage}) — `{' '.join(stmt.split())}`")
                for sample in ([f"'arg-{n}'" for n in ctor.arguments], [str(i+1) for i in range(ctor.required)]):
                    program.extend([f"obj = {wrapper}({', '.join(sample)})", "print(obj.__dict__)"])
                program.append(f"print(obj.{ctor.body[-1][2]})")
            if start == 0:
                for file, name in [("template/backends/jinja2.py","Origin"), ("core/cache/backends/db.py","Options"),
                                   ("contrib/postgres/fields/utils.py","AttributeSetter"), ("forms/models.py","ModelFormOptions")]:
                    text=(ROOT/file).read_text()
                    cls=next(c for c in ast.parse(text).body if isinstance(c,ast.ClassDef) and c.name==name)
                    program.append(source_of(text,cls))
                program.extend(["print(Origin('index.html','index').__dict__)", "print(Options('cache').__dict__)",
                                "opts=AttributeSetter('fields',['title'])", "print(opts.__dict__)",
                                "print(ModelFormOptions(opts).__dict__)", "print(ModelFormOptions().__dict__)",
                                "print(Origin.__mro__)"])
                program.extend(["class Box:\n    mode='shared'\n    def __init__(self, value=None):\n        self.value=value",
                                "a=Box([])", "b=Box()", "alias=a", "a.value.append(7)", "print(alias.value)",
                                "print(b.value)", "print(a.mode)", "alias.mode='local'", "print(a.mode)",
                                "print(b.mode)", "print(isinstance(a, Box))", "print(a == alias)", "print(a == b)"])
            entry.write_text("\n".join(program)+"\n")
            expected = subprocess.check_output([sys.executable, entry])
            subprocess.run([compiler, entry, out, "--python", sys.executable], check=True)
            subprocess.run(["rustc", out/"main.rs", "-o", binary], check=True)
            actual = subprocess.check_output([binary])
            assert actual == expected, (start, [(a,b) for a,b in zip(actual.splitlines(),expected.splitlines()) if a!=b][:3])
            expected_output.extend(expected)
            if opts.save:
                opts.save.mkdir(exist_ok=True, parents=True)
                shutil.copy2(binary, opts.save/f"batch-{start:04}")
    if opts.save:
        (opts.save/"expected").write_bytes(expected_output)
    if opts.ledger:
        opts.ledger.write_text("\n".join(rows)+"\n")
    print("Assignments:", Counter({"whole":sum(len(c.body) for c in groups if c.complete),
                                    "isolated":sum(len(c.body) for c in groups if not c.complete)}),
          "whole constructors:",sum(c.complete for c in groups), "files:",len({c.path for c in groups}))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for flag in ("--baseline", "--ledger", "--save"):
        parser.add_argument(flag, type=Path)
    run(parser.parse_args())
