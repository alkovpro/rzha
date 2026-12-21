"""Check target TLS enum declarations and SSLContext message classification."""
import _ssl
import argparse
import ast
import inspect
from pathlib import Path
import shutil
import ssl
import subprocess
import sys
import tempfile
import textwrap

from django_catalog_sites import FIXTURES, compile_native


def openssl_library_dirs():
    if sys.platform != "darwin":
        return ()
    linked = subprocess.check_output(["otool", "-L", _ssl.__file__], text=True)
    paths = [Path(line.strip().split(" (", 1)[0]) for line in linked.splitlines()[1:]]
    return sorted({p.parent for p in paths if p.is_absolute() and p.name.startswith(("libssl.", "libcrypto."))})


def check(work, opts):
    classes = (ssl.TLSVersion, ssl._TLSContentType, ssl._TLSMessageType, ssl._TLSAlertType)
    setter = textwrap.dedent(inspect.getsource(ssl.SSLContext._msg_callback.fset))
    inner = next(n for n in ast.walk(ast.parse(setter)) if isinstance(n, ast.FunctionDef) and n.name == "inner")
    # get_source_segment strips the indentation of the first line.
    callback = textwrap.indent(textwrap.dedent(" " * inner.col_offset + ast.get_source_segment(setter, inner)), "    ")
    (work / "messages.py").write_text(
        "import _ssl\nfrom enum import IntEnum as _IntEnum, _simple_enum\n" +
        "\n".join(inspect.getsource(c) for c in classes) +
        "\ndef register(callback):\n" + callback + "\n    return inner\n"
    )
    source = inspect.getsource(ssl)
    conversions = [n for n in ast.parse(source).body if isinstance(n, ast.Expr)
                   and isinstance(n.value, ast.Call) and isinstance(n.value.func, ast.Attribute)
                   and n.value.func.attr == "_convert_"]
    assert len(conversions) >= 6
    (work / "conversions.py").write_text(
        "import _ssl\nfrom enum import IntEnum as _IntEnum, IntFlag as _IntFlag\n" +
        "\n".join(ast.get_source_segment(source, node) for node in conversions) + "\n"
    )
    names = [node.value.args[0].value for node in conversions]
    controls = work / "enums.py"
    observe = ("def show(enum):\n    for name, member in enum.__members__.items():\n"
               "        print((enum.__name__, name, member.name, int(member)))\n" +
               "\n".join(f"show({name})" for name in names))
    controls.write_text("from conversions import " + ", ".join(names) + "\n" + observe)
    enum_binary = work / "tls-enums"
    compile_native(controls, enum_binary, opts.baseline, library_dirs=openssl_library_dirs())
    controls.write_text("from ssl import " + ", ".join(names) + "\n" + observe)
    enum_output = subprocess.check_output([sys.executable, controls])
    assert subprocess.check_output([enum_binary]) == enum_output
    fixture = (FIXTURES / "django_tls_messages.py").read_text()
    entry = work / "main.py"
    entry.write_text(fixture)
    binary = work / "django-tls-messages"
    compile_native(entry, binary, opts.baseline, optimized=True, library_dirs=openssl_library_dirs())
    (work / "original.py").write_text(
        "import ssl, _ssl\ndef register(cb):\n"
        "    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)\n    ctx._msg_callback = cb\n"
        "    return _ssl._SSLContext._msg_callback.__get__(ctx)\n"
    )
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("import messages", "import original as messages"))
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
        shutil.copy2(enum_binary, opts.save / enum_binary.name)
        (opts.save / "enums.out").write_bytes(enum_output)
        replay.extend(['./tls-enums > "$out"', 'cmp enums.out "$out"'])
    for group in range(10):
        data = "".join(f"{i}\n" for i in range(group*500, (group+1)*500)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 30_000
        assert actual == expected
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-tls-messages < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay)+"\n")
    print("300,000 TLS protocol callback classifications matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
