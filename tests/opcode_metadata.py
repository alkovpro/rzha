"""Compare the target's opcode tables and stack sizes in a native executable."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


if __name__ == "__main__" and sys.version_info[:2] == (3, 11):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        entry = root / "main.py"
        entry.write_text("""
from opcode import *
from opcode import __all__, _nb_ops
import _opcode
import token
from itertools import permutations, product, islice

print((token.__all__, token.tok_name, token.ISTERMINAL(token.NAME), token.ISEOF(token.ENDMARKER)))
for r in [0, 1, 2, 3, 4]:
    print(list(permutations("aba", r)))
print(list(permutations(iterable=[], r=None)))
print(list(product()))
print(list(product(1, repeat=0)))
print(list(product("ab", [], repeat=2)))
print(list(product(iter("ab"), repeat=3)))
print(list(islice(product("ab", repeat=60), 3)))
for t in permutations("br"):
    print(list(product(*[(c, c.upper()) for c in t])))

print((__all__, opmap, hasconst, _nb_ops))
def check(code, arg, jump):
    try:
        print(stack_effect(code, arg, jump=jump))
    except Exception as e:
        print(str(e))

for code in range(-11, 257):
    for arg in [None, -257, 0, 1, 2, 3, 4, 15, 256, 2147483648]:
        for jump in [False, True, None]:
            check(code, arg, jump)
check(100, 1208925819614629174706176, None)
check(100, 0, 1)
print(stack_effect is _opcode.stack_effect)
""")
        binary = root / "stack"
        compile_native(entry, binary, None)
        expected = subprocess.check_output([sys.executable, entry]).splitlines()
        actual = subprocess.check_output([binary]).splitlines()
        assert actual == expected, next(
            ((i, a, b) for i, (a, b) in enumerate(zip(actual, expected)) if a != b),
            (len(actual), len(expected)),
        )
