"""Native duration and text operations used by CPython datetime and pinned Django."""
import argparse
import ast
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument("--source", type=Path, default=Path(sysconfig.get_path("stdlib")) / "datetime.py")
parser.add_argument("--save", type=Path)
options = parser.parse_args()
compiler = Path(__file__).resolve().parents[1] / "target/debug/rzha"
names = ("_format_time", "_format_offset", "_is_ascii_digit", "_find_isoformat_datetime_separator")
text = options.source.read_text()
definitions = {node.name: ast.get_source_segment(text, node) for node in ast.parse(text).body
               if isinstance(node, ast.FunctionDef) and node.name in names}
has_helpers = set(definitions) == set(names)
if options.save and not has_helpers:
    raise RuntimeError(f"Linux formatting helpers missing in {options.source}")

# Method samples include empty delimiters and Unicode offsets in the operations
# that accept arbitrary text. Classification/casefold subsets are ASCII-only.
text_cases = [
    "'FOO-bar'.capitalize()", "'HTTP'.casefold()", "'odd!'.center(9, 'é')",
    "'éxé'.count('', 1)", "'α/β'.endswith(('/β','β'), -2)", "'aéz'.find('z')",
    "'雪 ab'.index('b', -2)", "'012'.isdigit()", "'_x23'.isidentifier()",
    "'x y'.isprintable()", "'\\x1c'.isspace()", "'ABC-2'.isupper()",
    "'·'.join(['x','y'])", "'x'.ljust(4,'λ')", "'HTTPS'.lower()",
    "' \turl'.lstrip()", "'a/b/c'.partition('/')", "'aé'.replace('', 'x', 2)",
    "'aαa'.rfind('a')", "'雪 α雪'.rindex('雪')", "'x'.rjust(4,'0')",
    "'a/b/c'.rpartition('/')", "'  a  b '.rsplit(None,1)", "'ab. .'.rstrip('. ')",
    "' x  '.split(None,0)", repr("a\r\nb\u2028c\n") + ".splitlines(True)",
    "'abc'.startswith(('',1), 3)", "'+-url+'.strip('+-')", "\"it's HTTP2\".title()", "'abc'.upper()",
]
assert len(text_cases) == 30

with tempfile.TemporaryDirectory() as temp:
    work = Path(temp)
    entry, out, binary = work / "entry.py", work / "out", work / "program"
    prelude = "from _datetime import timedelta\n"
    if has_helpers:
        prelude += "\n\n".join(definitions[n] for n in names) + "\n"
    statements = [
        "a = timedelta(days=-3, hours=2, microseconds=3)",
        "b = timedelta(minutes=17, milliseconds=2)",
        "print((a.days, a.seconds, a.microseconds))", "print(-a)", "print(divmod(a,b))",
        "print(a//b)", "print(a%b)", "print(a//3)", "print(2*b)", "print(b*3)",
        "print(a+b)", "print(a-b)", "print(a < b)", "print(a.total_seconds())",
        "print(timedelta(weeks=1))", "print(timedelta(microseconds=-1))",
        "print(timedelta(days=999999999, microseconds=999999).total_seconds())",
        "print(timedelta() or 'zero')", "print('%c%02d:%02d.%06d' % (43,2,3,4))",
        "print('{{{1:03d}}}/{0}'.format('a',-2))",
        "def defaults(i=3, label='ok', show=True):\n    if show:\n        return label + str(i)",
        "print(defaults())", "print(defaults(7))",
        "items = []", "original = items", "push = items.append", "items = ['new']", "push('old')",
        "print(original)", "print(items)", "counter=0", "while counter<2:\n    counter+=1", "print(counter)",
        "def walk():\n    x=0\n    while x < 5:\n        x+=1\n        if x==3:\n            break\n    return x",
        "print(walk())",
    ]
    statements += ["print(" + expr + ")" for expr in text_cases]
    if has_helpers:
        for spec in ("auto","hours","minutes","seconds","milliseconds","microseconds"):
            statements.append(f"print(_format_time(1,2,3,4567,{spec!r}))")
        statements.append("print(_format_time(1,2,3,0))")
        for offset in ("None", "a", "b", "timedelta()", "timedelta(microseconds=-1)"):
            statements.append(f"print(_format_offset({offset}))")
        for date in ("2022W52", "2022W521T13", "2022-W52-1T13", "2022-01-01T13"):
            statements.append(f"print(_find_isoformat_datetime_separator({date!r}))")

    def check(source, error=None):
        entry.write_text(prelude + source + "\n")
        subprocess.run([compiler, entry, out, "--python", sys.executable], check=True)
        subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
        native = subprocess.run([binary], capture_output=True)
        expected = subprocess.run([sys.executable, entry], capture_output=True)
        assert native.stdout == expected.stdout, (native.stdout, expected.stdout)
        assert native.returncode == expected.returncode == (0 if error is None else 1)
        if error:
            assert error in native.stderr and error in expected.stderr, (native.stderr, expected.stderr)
        return expected.stdout

    expected = check("\n".join(statements))
    if options.save:
        shutil.copy2(binary, options.save)
        Path(str(options.save) + ".expected").write_bytes(expected)
    errors = [
        ("print(timedelta(days=1000000000))", b"OverflowError"),
        ("print(divmod(timedelta(1), timedelta()))", b"ZeroDivisionError"),
        ("print('a'.split(''))", b"ValueError"),
        ("print('-'.join(['a', 1]))", b"TypeError"),
        ("print(''.index('x'))", b"ValueError"),
    ]
    if has_helpers:
        errors.append(("print(_format_time(1,2,3,4,'invalid'))", b"ValueError: Unknown timespec value"))
    for expr, error in errors:
        check(expr, error)
    print(f"Duration and 30 text methods match CPython; installed datetime helpers tested: {has_helpers}")
