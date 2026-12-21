"""Build-time specialization of the target signal.py constant conversions."""
import _signal
import ast
import sys
from pathlib import Path


def name_test(expr, var, name):
    if isinstance(expr, ast.BoolOp):
        terms = [name_test(v, var, name) for v in expr.values]
        return all(terms) if isinstance(expr.op, ast.And) else any(terms)
    if isinstance(expr, ast.UnaryOp) and isinstance(expr.op, ast.Not):
        return not name_test(expr.operand, var, name)
    if isinstance(expr, ast.Compare) and len(expr.ops) == 1 and isinstance(expr.ops[0], ast.In):
        if isinstance(expr.left, ast.Name) and expr.left.id == var:
            return name in ast.literal_eval(expr.comparators[0])
    if isinstance(expr, ast.Call) and isinstance(expr.func, ast.Attribute) and not expr.keywords:
        method = expr.func
        if isinstance(method.value, ast.Name) and method.value.id == var:
            if method.attr == "isupper" and not expr.args:
                return name.isupper()
            if method.attr == "startswith" and len(expr.args) == 1:
                return name.startswith(ast.literal_eval(expr.args[0]))
    raise ValueError("unsupported signal enum name filter")


def specialize(path):
    source = path.read_text()
    namespace = {k: v for k, v in vars(_signal).items() if not k.startswith("_")}
    original = set(namespace)
    namespace.update(dict.fromkeys(("_globals", "_signal", "_IntEnum", "__name__", "__file__")))
    classes, functions, converted, wrappers = [], [], set(), set()

    def visit(node):
        if isinstance(node, ast.If):
            test = node.test
            if not (isinstance(test, ast.Compare) and len(test.ops) == 1 and
                    isinstance(test.ops[0], ast.In) and ast.unparse(test.comparators[0]) == "_globals"):
                raise ValueError("unsupported signal conditional")
            for child in node.body if ast.literal_eval(test.left) in namespace else node.orelse:
                visit(child)
        elif isinstance(node, ast.Expr) and isinstance(node.value, ast.Call):
            call = node.value
            if (ast.unparse(call.func) != "_IntEnum._convert_" or call.keywords or len(call.args) != 3
                    or ast.unparse(call.args[1]) != "__name__" or not isinstance(call.args[2], ast.Lambda)):
                raise ValueError("unsupported signal conversion")
            cls, pred = ast.literal_eval(call.args[0]), call.args[2]
            var, = pred.args.args
            names = [k for k in namespace if name_test(pred.body, var.arg, k)]
            if not names or any(type(namespace[k]) is not int for k in names):
                raise ValueError("expected integer signal constants")
            names.sort(key=lambda k: (namespace[k], k))
            classes.append(f"class {cls}(_IntEnum):\n" +
                           "".join(f"    {k} = {namespace[k]}\n" for k in names) +
                           "".join(f"{k} = {cls}.{k}\n" for k in names))
            namespace[cls] = None
            converted.update(names)
        elif isinstance(node, ast.FunctionDef):
            namespace[node.name] = None
            decorators = [ast.unparse(d) for d in node.decorator_list]
            if node.name == "valid_signals" and decorators != ["_wraps(_signal.valid_signals)"]:
                raise ValueError("unsupported valid_signals decorator")
            if node.name in ("_int_to_enum", "_enum_to_int") and decorators:
                raise ValueError("unsupported signal conversion helper decorator")
            if node.name in ("_int_to_enum", "_enum_to_int", "valid_signals"):
                functions.append(ast.get_source_segment(source, node))
            elif node.name != "_wraps":
                if decorators != [f"_wraps(_signal.{node.name})"]:
                    raise ValueError(f"unsupported signal wrapper {node.name}")
                wrappers.add(node.name)
        elif isinstance(node, (ast.Import, ast.ImportFrom, ast.Assign, ast.Delete)):
            if ast.unparse(node) not in {"import _signal", "from _signal import *",
                                          "from enum import IntEnum as _IntEnum",
                                          "_globals = globals()", "del _globals, _wraps"}:
                raise ValueError("unsupported signal initializer")
        elif not (isinstance(node, ast.Expr) and isinstance(node.value, ast.Constant)
                  and isinstance(node.value.value, str)):
            raise ValueError("unsupported signal statement")

    for node in ast.parse(source).body:
        visit(node)
    imports = sorted(original - converted - wrappers - {"valid_signals"})
    prefix = ["import _signal", "from enum import IntEnum as _IntEnum"]
    if imports:
        prefix.append("from _signal import " + ", ".join(imports))
    return "\n\n".join(prefix + classes + functions), sorted(wrappers)


if __name__ == "__main__":
    import json
    print(json.dumps(specialize(Path(sys.argv[1]))))
