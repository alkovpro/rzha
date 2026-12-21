"""Differential acceptance for type tests and conversions extracted from pinned Django."""
import argparse
import ast
from collections import Counter
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django


BUILTINS = {"str", "bool", "int", "float", "tuple", "list", "dict", "object", "type", "Exception", "BaseException"}
SAMPLES = ["None", "False", "1", "1.5", "'é'", "()", "[]", "{}", "int", "problem"]
ITERABLES = ["''", "'aé'", "(1,2)", "[3,4]", "{'a':1,'b':2}"]


def known_type(expr):
    if isinstance(expr, ast.Name):
        return expr.id in BUILTINS
    return isinstance(expr, ast.Tuple) and all(known_type(item) for item in expr.elts)


def sites():
    root = Path(django.__file__).parent
    for path in sorted(root.rglob("*.py")):
        source = path.read_text()
        nodes = sorted((n for n in ast.walk(ast.parse(source)) if isinstance(n, ast.Call)),
                       key=lambda n: (n.lineno, n.col_offset))
        for call in nodes:
            if not isinstance(call.func, ast.Name) or call.keywords or not call.args:
                continue
            first = call.args[0]
            if not isinstance(first, ast.Name) or first.id in BUILTINS | {"isinstance", "problem"}:
                continue
            op = call.func.id
            if op == "isinstance" and len(call.args) == 2 and known_type(call.args[1]):
                samples = SAMPLES
            elif op in {"list", "tuple", "bool"} and len(call.args) == 1:
                samples = SAMPLES if op == "bool" else ITERABLES
            else:
                continue
            yield (path.relative_to(root), call.lineno, call.col_offset + 1, op, first.id,
                   ast.get_source_segment(source, call), samples)


def run(args):
    compiler = Path(__file__).resolve().parents[1] / "target/debug/rzha"
    rows = list(sites())
    if len(rows) < 500:
        raise ValueError(f"found only {len(rows)} source sites")
    rows = rows[:500]
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        entry, out, binary = work / "entry.py", work / "out", work / "program"
        all_output = bytearray()
        ledger = ["# 500 Django 5.2.15 source expressions", "",
                  "Each entry identifies an extracted call by file, line and one-based byte column. "
                  "Tests bind the operand to representative native values and compare results with CPython. "
                  "Enclosing functions and original application inputs are outside this check.", ""]
        for start in range(0,len(rows),25):
            batch = ["class Problem(Exception):\n    pass", "problem = Problem()"]
            for index, (path,line,col,op,param,expr,samples) in enumerate(rows[start:start+25],start+1):
                name = f"site_{index}"
                definition = f"def {name}({param}):\n    return ({expr})"
                if args.baseline:
                    entry.write_text(definition + "\n")
                    result = subprocess.run([args.baseline, entry, out], capture_output=True)
                    assert result.returncode == 2, (path,line,expr,result)
                batch.append(definition)
                batch.extend(f"print({name}({sample}))" for sample in samples)
                ledger.append(f"{index}. `django/{path}:{line}:{col}` — `{' '.join(expr.split())}`")
            if start == 0:
                for file, helper in [("contrib/admin/utils.py", "flatten"), ("test/testcases.py", "to_list")]:
                    text = (Path(django.__file__).parent / file).read_text()
                    node = next(n for n in ast.parse(text).body if isinstance(n, ast.FunctionDef) and n.name == helper)
                    batch.append(ast.get_source_segment(text, node))
                batch.extend(["print(flatten([1, (2, 3), [4, [5]], 'ab']))", "print(to_list('abc'))",
                              "items = [1]", "to_list(items).append(2)", "items.extend(items)", "print(items)",
                              "print(Problem.__bases__)", "print(problem.__class__)",
                              "print(issubclass(Problem, BaseException))", "print(bool.__bases__)",
                              "print(isinstance(True, ((int,), 42)))"])
            entry.write_text("\n".join(batch) + "\n")
            subprocess.run([compiler,entry,out,"--python",sys.executable],check=True)
            subprocess.run(["rustc",out/"main.rs","-o",binary],check=True)
            expected = subprocess.check_output([sys.executable,entry])
            actual = subprocess.check_output([binary])
            assert actual == expected, f"output differs in source sites {start+1}–{start+25}"
            all_output.extend(expected)
            if args.save:
                args.save.mkdir(exist_ok=True,parents=True)
                shutil.copy2(binary,args.save/f"batch-{start:03}")
        if args.save:
            (args.save / "expected").write_bytes(all_output)
        if args.ledger:
            args.ledger.write_text("\n".join(ledger) + "\n")
    print(dict(Counter(row[3] for row in rows)),len(all_output.splitlines()),"output lines")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--baseline",type=Path)
    parser.add_argument("--ledger",type=Path)
    parser.add_argument("--save",type=Path)
    run(parser.parse_args())
