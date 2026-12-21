"""Compile source dependencies; compare initialization and output with CPython."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
compiler = root / "target/debug/rzha"
with tempfile.TemporaryDirectory() as temp:
    temp = Path(temp)
    out = temp / "out"
    fixture = root / "examples/modules/main.py"
    subprocess.run([str(compiler), str(fixture), str(out)], check=True)
    subprocess.run(["rustc", str(out / "main.rs"), "-o", str(temp / "hello")], check=True)
    actual = subprocess.check_output([str(temp / "hello")])
    assert actual == subprocess.check_output([sys.executable, str(fixture)])
    assert actual.count(b"package initialized\n") == 1
    assert actual.count(b"greetings initialized\n") == 1
    assert json.loads((out / "report.json").read_text())["compilation_succeeded"]
    (temp / "release.py").write_text("MAJOR = 4\nVERSION = (MAJOR, 2, 27, 'final', 0)\n")
    entry = temp / "entry.py"
    entry.write_text("import release\nfrom release import VERSION\nstop = 3\nprint(release.VERSION[:stop])\nprint(VERSION[-2])\n")
    subprocess.run([str(compiler), str(entry), str(out)], check=True)
    subprocess.run(["rustc", str(out / "main.rs"), "-o", str(temp / "version")], check=True)
    assert subprocess.check_output([str(temp / "version")]) == subprocess.check_output([sys.executable, str(entry)])
    # A child sees already executed assignments at import time. A local import
    # sees the current parent slot at call time, including initialization failure.
    pkg = temp / "partial"
    pkg.mkdir()
    (pkg / "child.py").write_text(
        "from partial import first\n"
        "def read():\n    from partial import later\n    return later\n"
    )
    entry.write_text("import partial\n")
    prefix = "first = 'old'\nfrom partial.child import read, first as snapshot\nfirst = 'new'\nprint(snapshot)\n"
    for body in ("later = 'ready'\nprint(read())\n", "print(read())\nlater = 'too late'\n"):
        (pkg / "__init__.py").write_text(prefix + body)
        subprocess.run([str(compiler), str(entry), str(out)], check=True)
        subprocess.run(["rustc", str(out / "main.rs"), "-o", str(temp / "init")], check=True)
        native = subprocess.run([temp / "init"], capture_output=True)
        python = subprocess.run([sys.executable, "-c",
            "import sys\ntry: import partial\nexcept ImportError: sys.exit('ImportError')"],
            cwd=temp, capture_output=True)
        assert (native.stdout, native.returncode) == (python.stdout, python.returncode), (native, python)
        if python.returncode:
            assert b"ImportError" in python.stderr and b"ImportError" in native.stderr
    # A saved reference keeps the old class when a subsequent import replaces it.
    (temp / "implementation.py").write_text("class Replacement:\n    pass\n")
    (temp / "fallback.py").write_text(
        "class Public:\n    pass\n"
        "original = Public\ndef read():\n    return Public\n"
        "print(read() is original)\nfrom implementation import Replacement as Public\n"
    )
    entry.write_text("from fallback import Public, original, read\nprint(read() is Public, original is Public)\n")
    subprocess.run([compiler, entry, out], check=True)
    subprocess.run(["rustc", out / "main.rs", "-o", temp / "class-replacement"], check=True)
    assert subprocess.check_output([temp / "class-replacement"]) == subprocess.check_output([sys.executable, entry])
    # The late class slot exists in the executable but remains uninitialized
    # if a circular from-import actually runs before the class statement.
    (temp / "late_class_a.py").write_text("import late_class_b\nclass Later:\n    pass\n")
    (temp / "late_class_b.py").write_text("from late_class_a import Later\n")
    entry.write_text("import late_class_a\n")
    subprocess.run([compiler, entry, out], check=True)
    subprocess.run(["rustc", out / "main.rs", "-o", temp / "early-class"], check=True)
    for cmd in ([sys.executable, entry], [temp / "early-class"]):
        result = subprocess.run(cmd, capture_output=True)
        assert result.returncode == 1 and b"ImportError" in result.stderr, result
    # Plain imports can re-enter an initializing module. A function-local
    # import must still run at the call site and see the current module value.
    (temp / "cycle_a.py").write_text("first = 'before'\nimport cycle_b\nfirst = 'after'\ndef fetch():\n    import cycle_b\n    return cycle_b.read()\n")
    (temp / "cycle_b.py").write_text("import cycle_a\nprint(cycle_a.first)\ndef read():\n    return cycle_a.first\n")
    entry.write_text("import cycle_a\nprint(cycle_a.fetch())\n")
    subprocess.run([compiler, entry, out], check=True)
    subprocess.run(["rustc", out / "main.rs", "-o", temp / "cycle"], check=True)
    assert subprocess.check_output([temp / "cycle"]) == subprocess.check_output([sys.executable, entry])
    (temp / "provider.py").write_text("def transform(x):\n    return 'old:' + x\n")
    (temp / "wrapped.py").write_text(
        "from provider import transform\n"
        "saved = transform\ndef call():\n    return transform('x')\nprint(call())\n"
        "def transform(x):\n    return 'new:' + saved(x)\nprint(call())\n"
    )
    entry.write_text("from wrapped import transform, saved\nprint((transform('end'), saved('end')))\n")
    subprocess.run([compiler, entry, out], check=True)
    subprocess.run(["rustc", out / "main.rs", "-o", temp / "wrapped"], check=True)
    assert subprocess.check_output([temp / "wrapped"]) == subprocess.check_output([sys.executable, entry])
    # A star-imported class and function can be observed before and after replacement.
    (temp / "backend.py").write_text(
        "__all__ = ('Endpoint', 'lookup')\nclass Endpoint:\n    def value(self):\n        return 4\n"
        "def lookup(x):\n    return x + 1\n"
    )
    (temp / "frontend.py").write_text(
        "from backend import *\ndef latest():\n    return (Endpoint().value(), lookup(3))\n"
        "original = latest()\nsaved = lookup\n"
        "class Endpoint(Endpoint):\n    def value(self):\n        return 8\n"
        "def lookup(x):\n    return saved(x) * 2\n"
    )
    entry.write_text("import frontend\nprint((frontend.original, frontend.latest(), frontend.Endpoint().value()))\n")
    subprocess.run([compiler, entry, out], check=True)
    subprocess.run(["rustc", out / "main.rs", "-o", temp / "rebind"], check=True)
    assert subprocess.check_output([temp / "rebind"]) == subprocess.check_output([sys.executable, entry])
    # The provider is first reached inside a function. Its top-level effects
    # run once, after the first call reaches the from-import.
    (temp / "late_provider.py").write_text("print('initializing')\nclass Marker:\n    pass\n")
    entry.write_text(
        "def fetch():\n    from late_provider import Marker as kind\n    return kind.__name__\n"
        "print('before')\nprint(fetch())\nprint(fetch())\n"
    )
    subprocess.run([compiler, entry, out], check=True)
    subprocess.run(["rustc", out / "main.rs", "-o", temp / "first-use"], check=True)
    assert subprocess.check_output([temp / "first-use"]) == subprocess.check_output([sys.executable, entry])
    (temp / "dep.py").write_text("VALUE = 'module attribute'\n")
    entry.write_text(
        "import dep\nclass Input:\n    VALUE = 'argument attribute'\n"
        "def f(dep: str) -> str:\n    return dep.VALUE\n"
        "def check():\n    print((dep.VALUE, f(Input())))\n    try:\n        f('abc')\n"
        "    except AttributeError:\n        print('missing argument attribute')\ncheck()\n"
    )
    subprocess.run([compiler, entry, out], check=True)
    subprocess.run(["rustc", out / "main.rs", "-o", temp / "shadow"], check=True)
    assert subprocess.check_output([temp / "shadow"]) == subprocess.check_output([sys.executable, entry])
    entry.write_text(
        "try:\n    import optional as provider\nexcept ImportError:\n    provider = None\n"
        "print(provider.value if provider is not None else 'fallback')\n"
    )
    for body in ("value = 'ready'", "raise ImportError('dependency unavailable')", "raise ValueError('broken')"):
        (temp / "optional.py").write_text("print('initializing')\n" + body + "\n")
        subprocess.run([compiler, entry, out, "--python", sys.executable], check=True)
        subprocess.run(["rustc", out / "main.rs", "-o", temp / "optional-test"], check=True)
        native = subprocess.run([temp / "optional-test"], capture_output=True)
        python = subprocess.run([sys.executable, "-B", entry], capture_output=True)
        assert (native.returncode, native.stdout) == (python.returncode, python.stdout)
        if native.returncode:
            assert b"ValueError" in native.stderr and b"ValueError" in python.stderr
    # A linked conditional import still initializes only on execution.
    (temp / "untaken.py").write_text("print('must not be eagerly initialized')\n")
    entry.write_text("if False:\n    import untaken\n")
    subprocess.run([compiler, entry, out], check=True)
    subprocess.run(["rustc", out / "main.rs", "-o", temp / "untaken"], check=True)
    assert subprocess.check_output([temp / "untaken"]) == subprocess.check_output([sys.executable, entry]) == b""
    # A dependency's unsupported code cannot be replaced with a successful stub.
    cases = [
        {"main.py": "from dep import missing\n", "dep.py": "if False:\n    missing = 'not initialized'\n"},
        {"main.py": "import dep\nif True:\n    dep = 'rebound'\n", "dep.py": ""},
        {"main.py": "import dep\n", "dep.py": "class Unsupported:\n    async def method(self):\n        async for item in self: pass\n"},
        {"main.py": "import a\n", "a.py": "import b\n", "b.py": "import a\nprint(a.uninitialized)\n"},
        {"main.py": "from dep import f\nf = 'rebound'\n", "dep.py": "def f() -> str:\n    return 'x'\n"},
        {"main.py": "import dep as x\nimport other as x\n", "dep.py": "", "other.py": ""},
        {"main.py": "from dep import missing\n", "dep.py": ""},
        {"main.py": "import pkg as p\nimport pkg.child as c\nprint(p.child)\n", "pkg/__init__.py": "child = 'old value'\n", "pkg/child.py": ""},
    ]
    for index, files in enumerate(cases):
        case = temp / str(index)
        case.mkdir()
        for name, text in files.items():
            file = case / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(text)
        result = subprocess.run([str(compiler), str(case / "main.py"), str(out)], capture_output=True)
        assert result.returncode == 2, (files, result.stdout, result.stderr)
        report = json.loads((out / "report.json").read_text())
        assert report["compilation_errors"]
        assert not (out / "main.rs").exists()
        assert not (out / "ir.json").exists()
print("Source imports match CPython initialization/output; unsupported dependencies and missing cycle attributes fail explicitly")
