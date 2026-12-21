"""Compare Django's proxy factory and its first-class operator bindings with CPython."""
import ast
import inspect
from pathlib import Path
import subprocess
import sys
import tempfile

from django.utils.functional import LazyObject, new_method_proxy
from django_catalog_sites import compile_native


def check(work):
    source = inspect.getsource(LazyObject)
    bindings = [
        ast.get_source_segment(source, node)
        for node in ast.parse(source).body[0].body
        if isinstance(node, ast.Assign)
        and isinstance(node.value, ast.Call)
        and any(isinstance(a, ast.Attribute) and isinstance(a.value, ast.Name)
                and a.value.id == "operator" for a in node.value.args)
    ]
    assert {binding.split(" = ")[0] for binding in bindings} >= {"__lt__", "__getitem__", "__contains__"}
    entry = work / "main.py"
    entry.write_text("import operator\nempty = object()\n" + inspect.getsource(new_method_proxy) +
                     "\nclass Proxy:\n    def __init__(self):\n        self._wrapped = empty\n"
                     "    def _setup(self):\n        self._wrapped = [2, 4]\n" +
                     "\n".join("    " + assignment for assignment in bindings) + '''
p = Proxy()
print((p < [3], p > [0], p == [2, 4], p != [2, 4]))
print((p[1], 4 in p))
p[1] = 7
del p[0]
print(p[0])
class Base:
    def __lt__(self, other):
        return "comparison"
    def __add__(self, other):
        return "forward"
class Derived(Base):
    def __radd__(self, other):
        return "reflected"
print(operator.lt(Base(), Base()))
print(operator.add(Base(), Derived()))
print(operator.add("Djan", "go"))
''')
    binary = work / "operators"
    compile_native(entry, binary, None)
    assert subprocess.check_output([binary]) == subprocess.check_output([sys.executable, entry])


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        check(Path(temp))
