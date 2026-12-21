"""Compile source expressions from Django 5.2.15 and compare native results with Python."""
import argparse
import ast
from collections import Counter
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django


def simple(node):
    if isinstance(node, ast.Constant):
        return isinstance(node.value, (str, int, bool, type(None)))
    if isinstance(node, ast.Name):
        return node.id not in {"set", "frozenset", "None", "True", "False"}
    return isinstance(node, (ast.List, ast.Tuple)) and all(simple(item) for item in node.elts)


def classify(node):
    if isinstance(node, ast.Set) and all(simple(item) and not isinstance(item, ast.List) for item in node.elts):
        return "set display"
    if isinstance(node, ast.JoinedStr) and any(isinstance(v, ast.FormattedValue) for v in node.values):
        if all(isinstance(v, ast.Constant) or isinstance(v.value, ast.Name) and
               v.conversion in {-1, 115, 114} and v.format_spec is None for v in node.values):
            return "f-string"
    if isinstance(node, ast.Call) and not node.keywords:
        if isinstance(node.func, ast.Name) and node.func.id in {"set", "frozenset"}:
            if not node.args or len(node.args) == 1 and simple(node.args[0]):
                return node.func.id
        if isinstance(node.func, ast.Attribute) and isinstance(node.func.value, ast.Name):
            if node.func.attr in {"add", "discard"} and len(node.args) == 1 and simple(node.args[0]):
                return node.func.attr
            if node.func.attr == "get" and node.func.value.id in {"kwargs", "settings_dict", "defaults", "environ", "options"}:
                if 1 <= len(node.args) <= 2 and all(simple(a) for a in node.args):
                    return "dict.get"


def inventory():
    rows = []
    for path in sorted(Path(django.__file__).parent.rglob("*.py")):
        source = path.read_text()
        tree = ast.parse(source)
        parent = {child: node for node in ast.walk(tree) for child in ast.iter_child_nodes(node)}
        for node in ast.walk(tree):
            kind = classify(node)
            if not kind:
                continue
            if kind in {"add", "discard"}:
                owner = node
                while owner in parent and not isinstance(owner, ast.FunctionDef):
                    owner = parent[owner]
                receiver = node.func.value.id
                if not any(isinstance(a, ast.Assign) and isinstance(a.value, ast.Call) and
                           isinstance(a.value.func, ast.Name) and a.value.func.id == "set" and
                           any(isinstance(t, ast.Name) and t.id == receiver for t in a.targets)
                           for a in ast.walk(owner)):
                    continue
            expr = ast.get_source_segment(source, node)
            try:
                extracted = ast.parse("(" + expr + ")", mode="eval").body
            except SyntaxError:
                continue
            if ast.dump(extracted) != ast.dump(node):
                continue
            names = sorted({n.id for n in ast.walk(node) if isinstance(n, ast.Name)} - {"set", "frozenset"})
            rows.append((kind, path.relative_to(Path(django.__file__).parent), node.lineno,
                         node.col_offset + 1, expr, names, node))
    # Exercise collections first. Fill the remaining slots with distinct formatted strings.
    rows.sort(key=lambda r: (r[0] == "f-string", str(r[1]), r[2], r[3]))
    assert len(rows) >= 500, len(rows)
    return rows[:500]


def samples(kind, names, node):
    for variant in range(2 if names else 1):
        values = {name: ("é'key" if variant == 0 else 17) for name in names}
        if kind in {"set", "frozenset"} and node.args and isinstance(node.args[0], ast.Name):
            values[node.args[0].id] = ("abaé", (1, True, 2, 2))[variant]
        if kind == "dict.get":
            key = eval(compile(ast.Expression(node.args[0]), "<key>", "eval"), {}, values)
            values[node.func.value.id] = {key: "found"} if variant == 0 else {}
        if kind in {"add", "discard"}:
            values[node.func.value.id] = set() if variant == 0 else {17}
        yield values


def run(args):
    assert django.get_version() == "5.2.15"
    rows = inventory()
    compiler = Path(__file__).resolve().parents[1] / "target/debug/rzha"
    ledger = ["# 500 additional Django source sites", "",
              "Django 5.2.15. Locations include the one-based line and UTF-8 byte column. "
              "The test compiles the extracted expression with representative operands.", ""]
    expected_output = bytearray()
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        entry, out, binary = work / "entry.py", work / "out", work / "program"
        for start in range(0, len(rows), 25):
            program = []
            for index, (kind, path, line, column, expr, names, node) in enumerate(rows[start:start+25], start+1):
                fn = f"site_{index}"
                definition = f"def {fn}({', '.join(names)}):\n    return ({expr})"
                if args.baseline:
                    entry.write_text(definition + "\n")
                    old = subprocess.run([args.baseline, entry, out], capture_output=True)
                    assert old.returncode == 2, (path, line, expr)
                program.append(definition)
                for values in samples(kind, names, node):
                    for name, value in values.items():
                        program.append(f"sample_{name} = {value!r}")
                    result = eval(compile(ast.Expression(node), "<site>", "eval"), {}, values)
                    call = f"{fn}({', '.join('sample_' + n for n in names)})"
                    program.append(f"result = {call}")
                    if kind in {"add", "discard"}:
                        program.extend(["print(result)", f"result = sample_{node.func.value.id}"])
                        result = values[node.func.value.id]
                    if isinstance(result, (set, frozenset)):
                        # Equality checks all members and cardinality independent of hash iteration order.
                        want = sorted(result, key=repr)
                        program.extend(["print(type(result).__name__)", f"print(result == set({want!r}))"])
                    else:
                        program.append("print(result)")
                ledger.append(f"{index}. `django/{path}:{line}:{column}` ({kind}) — `{' '.join(expr.split())}`")
            if start == 0:
                source = (Path(django.__file__).parent / "test/runner.py").read_text()
                helper = next(f for f in ast.parse(source).body if isinstance(f, ast.FunctionDef) and f.name == "_class_shuffle_key")
                program.extend([ast.get_source_segment(source, helper), "class Example: pass",
                                "print(_class_shuffle_key(Example))", "print(_class_shuffle_key(int))",
                                "s = set()", "alias = s", "alias.add(True)", "s.add(1)", "print(len(s))",
                                "s.add(frozenset(['x']))", "s.discard({'x'})", "print(s == {1})"])
            entry.write_text("\n".join(program) + "\n")
            subprocess.run([compiler, entry, out, "--python", sys.executable], check=True)
            subprocess.run(["rustc", out/"main.rs", "-o", binary], check=True)
            expected = subprocess.check_output([sys.executable, entry])
            assert subprocess.check_output([binary]) == expected, start
            expected_output.extend(expected)
            if args.save:
                args.save.mkdir(exist_ok=True, parents=True)
                shutil.copy2(binary, args.save/f"batch-{start:03}")
        if args.ledger:
            args.ledger.write_text("\n".join(ledger) + "\n")
        if args.save:
            (args.save/"expected").write_bytes(expected_output)
    print(dict(Counter(row[0] for row in rows)), "across", len({r[1] for r in rows}), "files")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for flag in ["--save", "--ledger", "--baseline"]:
        parser.add_argument(flag, type=Path)
    run(parser.parse_args())
