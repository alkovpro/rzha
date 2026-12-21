"""Dependency graph integration checks; run after cargo build."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

compiler = Path(__file__).resolve().parents[1] / "target/debug/rzha"
with tempfile.TemporaryDirectory() as temp:
    root = Path(temp).resolve()
    files = {
        "app/__init__.py": "",
        "app/main.py": "from . import sibling\nfrom .sibling import VALUE\nimport json\nimport math\nimport sys\nimport absent_dependency\nfrom ns import child\nimport shadow.child\nimport preferred.child\nimport broken\nimport importlib\nimportlib.import_module('dynamic_target')\n",
        "app/sibling.py": "from . import main\nVALUE = 1\n",  # cycle
        "ns/child.py": "print('namespace child')\n",
        "shadow.py": "",
        "shadow/child.py": "",  # A plain module prevents namespace descent.
        "preferred.py": "raise RuntimeError('must not execute or choose this module')\n",
        "preferred/__init__.py": "",
        "preferred/child.py": "",
        "broken.py": "def invalid(\n",
    }
    for name, source in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source)
    out = root / "out"
    result = subprocess.run([str(compiler), str(root / "app/main.py"), str(out), str(root), "--python", sys.executable])
    assert result.returncode == 2
    report = json.loads((out / "report.json").read_text())
    paths = [m["path"] for m in report["modules"]]
    assert len(paths) == len(set(paths)), "cycles must be deduplicated"
    assert str(root / "app/sibling.py") in paths
    assert str(root / "ns/child.py") in paths
    assert str(root / "shadow/child.py") not in paths
    assert "shadow.child" in report["unresolved"]
    assert "absent_dependency" in report["unresolved"]
    assert str(root / "preferred/child.py") in paths
    assert str(root / "preferred.py") not in paths
    assert any(b.startswith("parse error:") for m in report["modules"] for b in m["standalone_blockers"])
    # Debian can build math into Python; Homebrew ships it as an extension.
    math_kind = "builtin" if "math" in sys.builtin_module_names else "native"
    assert "math" in report[math_kind]
    assert "sys" in report["builtin"]
    main = next(m for m in report["modules"] if m["path"] == str(root / "app/main.py"))
    assert main["package"] == "app"
    assert main["dynamic_imports"]
    assert "app.sibling.VALUE" in main["attribute_or_missing"]
    assert "app.sibling.VALUE" not in report["unresolved"]
    assert any(p.endswith("json/__init__.py") for p in paths)
    assert all("relative import beyond" not in b for m in report["modules"] for b in m["standalone_blockers"])
print("Relative imports, submodules, namespaces, shadowing, cycles, stdlib and native classification passed")
