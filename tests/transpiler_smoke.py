"""Run after cargo build; requires rustc on PATH. No third-party Python packages."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
compiler = root / "target/debug/rzha"
with tempfile.TemporaryDirectory() as temp:
    temp = Path(temp)
    source = temp / "hello.py"
    source.write_text('print("Hello {world}!")\nprint("Привет 🌍")\n')
    output = temp / "out"
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    binary = temp / "hello"
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    expected = subprocess.check_output([sys.executable, str(source)])
    assert subprocess.check_output([str(binary)]) == expected
    ir = json.loads((output / "ir.json").read_text())
    # The module also initializes globals such as __name__ and __file__.
    prints = [stmt["Print"] for stmt in ir["body"] if "Print" in stmt]
    assert prints == [{"String": ["__main__", line]} for line in expected.decode().splitlines()]
    source.write_text((root / "examples/pure/functions.py").read_text())
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    assert subprocess.check_output([str(binary)]) == subprocess.check_output([sys.executable, str(source)])
    ir = json.loads((output / "ir.json").read_text())
    assert len(ir["functions"]) == 2
    # A self-reference is valid at translation time. Only execute bounded recursion.
    source.write_text("def f() -> str:\n    return f()\n")
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    source.write_text(
        "def repeat(n: int) -> str:\n"
        "    if n == 0:\n        return ''\n"
        "    return 'x' + repeat(n - 1)\n"
        "print(repeat(3))\n"
    )
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    assert subprocess.check_output([str(binary)]) == subprocess.check_output([sys.executable, str(source)])
    source.write_text((root / "examples/pure/globals.py").read_text())
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    assert subprocess.check_output([str(binary)]) == subprocess.check_output([sys.executable, str(source)])
    source.write_text("def read() -> str:\n    return later\nprint(read())\nlater = 'too late'\n")
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    native_error = subprocess.run([str(binary)], capture_output=True)
    python_error = subprocess.run([sys.executable, str(source)], capture_output=True)
    assert native_error.returncode == python_error.returncode == 1
    assert b"NameError" in native_error.stderr and b"NameError" in python_error.stderr
    source.write_text((root / "examples/pure/conditions.py").read_text())
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary)])
    assert actual == subprocess.check_output([sys.executable, str(source)])
    assert b"must not run" not in actual
    source.write_text((root / "examples/pure/module_conditions.py").read_text())
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    assert subprocess.check_output([str(binary)]) == subprocess.check_output([sys.executable, str(source)])
    source.write_text("if False:\n    missing = 'not initialized'\nprint(missing)\n")
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    native_error = subprocess.run([str(binary)], capture_output=True)
    python_error = subprocess.run([sys.executable, str(source)], capture_output=True)
    assert native_error.returncode == python_error.returncode == 1
    assert b"NameError" in native_error.stderr and b"NameError" in python_error.stderr
    source.write_text((root / "examples/pure/values.py").read_text())
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    assert subprocess.check_output([str(binary)]) == subprocess.check_output([sys.executable, str(source)])
    source.write_text((root / "examples/pure/version_tuple.py").read_text())
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    assert subprocess.check_output([str(binary)]) == subprocess.check_output([sys.executable, str(source)])
    source.write_text(
        "print([0, 1, 2, 3, 4][::2], (1, 2, 3, 4)[:-1:-1])\n"
        "print('a雪🚀é'[::-2], b'abcdef'[-2::-2])\n"
        "print([1, 2, 3][::-999999999999999999999999999999999999999999])\n"
    )
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    assert subprocess.check_output([str(binary)]) == subprocess.check_output([sys.executable, str(source)])
    for expression, error in [
        ("[1, 2, 3][::0]", b"ValueError"),
        ("(1,)[-999999999999999999999999]", b"IndexError"),
        ("()[0]", b"IndexError"),
        ("(1,)['index']", b"TypeError"),
        ("(1,)[None:'stop']", b"TypeError"),
    ]:
        source.write_text(f"print({expression})\n")
        subprocess.run([str(compiler), str(source), str(output)], check=True)
        subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
        for command in ([str(binary)], [sys.executable, str(source)]):
            result = subprocess.run(command, capture_output=True)
            assert result.returncode == 1 and error in result.stderr
    source.write_text("print('text' + True)\n")
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    native_error = subprocess.run([str(binary)], capture_output=True)
    python_error = subprocess.run([sys.executable, str(source)], capture_output=True)
    assert native_error.returncode == python_error.returncode == 1
    assert b"TypeError" in native_error.stderr and b"TypeError" in python_error.stderr
    # Differential tests cover carries, borrows, signed zero, large magnitudes,
    # and bool's numeric behavior without mirroring the native arithmetic.
    import random
    rng = random.Random(20261126)
    pairs = [(a,b) for a in range(-2,3) for b in range(-2,3)]
    pairs += [(10**100, 1), (-(10**100), 1), (10**100, -(10**100))]
    pairs += [(rng.randrange(-10**120,10**120), rng.randrange(-10**120,10**120)) for _ in range(20)]
    lines = []
    for a,b in pairs:
        for operator in ("+", "-", "==", "!=", "<", "<=", ">", ">="):
            lines.append(f"print(({a}) {operator} ({b}))")
    lines.extend(["print(True + True)", "print(False - True)", "print(-False)", "print(+True)", "print(True == 1)", "print(False == 0)", "print(None == 0)", "print(0 or 'zero')", "print(-1 and 'nonzero')", "print(0x10000000000000000)"])
    source.write_text("\n".join(lines))
    subprocess.run([str(compiler), str(source), str(output)], check=True)
    subprocess.run(["rustc", str(output / "main.rs"), "-o", str(binary)], check=True)
    assert subprocess.check_output([str(binary)]) == subprocess.check_output([sys.executable, str(source)])
    source.write_text("x = 1.25j\n")
    blocked = subprocess.run([str(compiler), str(source), str(output)])
    assert blocked.returncode == 2
    assert not (output / "main.rs").exists()
    assert not (output / "ir.json").exists()
    report = json.loads((output / "report.json").read_text())
    assert report["modules"][0]["standalone_blockers"]
    # Every case must fail before rustc, rather than silently miscompile.
    rejected = [
        "if True:\n    f = 'old value'\ndef f() -> str:\n    return 'new function'\nprint(f)\n",
        "def f(x: str) -> str:\n    if x:\n        y = 'one branch'\n    return y\n",
        "x = 'global'\ndef f() -> str:\n    if x:\n        return x\n    else:\n        x = 'local'\n        return x\n",
        "if True:\n    import os\n",
        "def f(x: str) -> str:\n    if 'a' is x is 'z':\n        return x\n    return ''\n",
        "x = 'global'\ndef f() -> str:\n    print(x)\n    x = 'local'\n    return x\n",
        "print(missing)\n",
        "print(later())\ndef later() -> str:\n    return 'x'\n",
        "def f(x: str) -> str:\n    return x\nprint(f())\n",
        "def f(x: str = []) -> str:\n    return x\n",
        "print = 'shadow'\nprint('x')\n",
        "def f() -> str:\n    return 'x'\ndef g() -> str:\n    print(f())\n    f = 'local'\n    return f\n",
        "def f() -> str:\n    return 'x'\nf = 'rebound'\n",
    ]
    for program in rejected:
        source.write_text(program)
        result = subprocess.run([str(compiler), str(source), str(output)], capture_output=True)
        assert result.returncode == 2, (program, result.stdout, result.stderr)
print("Native output matches CPython; unsupported input fails without stale Rust output")
