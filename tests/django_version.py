"""Compile an isolated source slice and compare it with the installed Django."""
import subprocess
import sys
import tempfile
from pathlib import Path

from django.utils import version

root = Path(__file__).resolve().parents[1]
compiler = root / "target/debug/rzha"
sys.path.insert(0, str(root / "examples/django_version"))
from export import export

with tempfile.TemporaryDirectory() as folder:
    work = Path(folder)
    export(work, version.get_git_changeset())
    for args in [
        ["", "None", "(5, 2, 0, 'alpha', 1)", "(5, 0, 0, 'final', 0)", "(20, 12, 103, 'rc', 7)"] + [repr((1, 2, 3, stage, 0)) for stage in ("alpha", "beta", "rc", "final")],
        ["(1,)"], ["(1, 2, 3, 'invalid', 0)"], ["42"], ["('x', 2, 3, 'final', 0)"],
    ]:
        calls = "".join(f"print({helper}({arg}))\n" for arg in args
                        for helper in ("get_version", "get_docs_version", "get_main_version", "get_complete_version"))
        entry = work / "entry.py"
        entry.write_text("import django\nfrom django.utils.version import get_version, get_complete_version, get_main_version, get_docs_version\n" + calls)
        subprocess.run([compiler, entry, work / "out"], check=True)
        binary = work / "version"
        subprocess.run(["rustc", work / "out/main.rs", "-o", binary], check=True)
        actual = subprocess.run([binary], capture_output=True)
        expected = subprocess.run([sys.executable, "-c",
            "from django.utils.version import get_version, get_complete_version, get_main_version, get_docs_version\n" + calls],
            cwd=root, capture_output=True)
        assert actual.stdout == expected.stdout and actual.returncode == expected.returncode
        if expected.returncode:
            error = expected.stderr.splitlines()[-1].split(b":")[0]
            assert error in (b"TypeError", b"AssertionError") and error in actual.stderr
        elif len(sys.argv) == 2:
            import shutil
            shutil.copy2(binary, sys.argv[1])
            Path(sys.argv[1] + ".expected").write_bytes(expected.stdout)
    # Exercise both outcomes of the external metadata lookup deterministically.
    from unittest.mock import patch
    for revision in (None, "20261125010203"):
        export(work, revision)
        arg = (5, 2, 0, "alpha", 0)
        entry.write_text(f"import django\nfrom django.utils.version import get_version\nprint(get_version({arg!r}))\n")
        subprocess.run([compiler, entry, work / "out"], check=True)
        subprocess.run(["rustc", work / "out/main.rs", "-o", binary], check=True)
        with patch.object(version, "get_git_changeset", return_value=revision):
            assert subprocess.check_output([binary], text=True) == version.get_version(arg) + "\n"
print("Four native version helpers matched installed Django")
