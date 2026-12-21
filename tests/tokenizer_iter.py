"""Compare the CPython 3.11 tokenizer's records on complete source files."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import ROOT, compile_native


def check(work):
    import inspect
    import tokenize
    import tarfile

    entry = work / "main.py"
    entry.write_text("""
from _tokenize import TokenizerIter
import sys

tokens = TokenizerIter(sys.stdin.read())
print(type(tokens) is TokenizerIter)
for token in tokens:
    print(token)
""")
    binary = work / "tokens"
    compile_native(entry, binary, None)
    samples = [
        "", "# comment", "π = 1\r\n", "if yes:\n\tx = 1 # end",
        "a = '''x\ny''' + 'z'\nx = (\n  12.5e-3j,\n  0x1f,\n)\n",
        "async def f(v):\n    return await v\n",
        "if True:\n  if True:\n    pass\n# end",
        "x = 1 " + chr(92) + "\n + 2\n",
        "f" + repr("β") + "; br'foo'; a\u0301 = 4",
    ]
    for path in [ROOT / "__init__.py", ROOT / "utils/version.py",
                 Path(inspect.getfile(tarfile)), Path(inspect.getfile(tokenize))]:
        samples.append(path.read_text())
    for index, source in enumerate(samples):
        data = source.encode()
        reference = subprocess.check_output([sys.executable, entry], input=data).splitlines()
        actual = subprocess.check_output([binary], input=data).splitlines()
        assert actual == reference, next(
            ((index, i, a, b) for i, (a, b) in enumerate(zip(actual, reference)) if a != b),
            (index, len(actual), len(reference)),
        )


if __name__ == "__main__" and sys.version_info[:2] == (3, 11):
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
