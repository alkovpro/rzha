"""Compare Django LimitedStream request-body reads through the target os.fdopen."""

import argparse
import ast
import gzip
import inspect
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django.core.handlers.wsgi import LimitedStream
from django_catalog_sites import ROOT, FIXTURES, REPO, compile_native

LEDGER = REPO / "docs/django-wsgi-reads.tsv.gz"
SCHEDULES = (
    ("read", "default", "readline", "1"),
    ("readline", "default", "read", "None"),
    ("read", "0", "readline", "-1"),
    ("readline", "0", "read", "3"),
    ("read", "1", "read", "4"),
    ("readline", "2", "readline", "8"),
    ("read", "5", "readline", "default"),
    ("readline", "7", "read", "1"),
    ("read", "None", "read", "0"),
    ("readline", "None", "readline", "default"),
)


def take(stream, op, size):
    method = getattr(stream, op)
    return (
        method() if size == "default" else method(None if size == "None" else int(size))
    )


def execute(command, body, work, data=b""):
    with body.open("rb") as f:
        return subprocess.check_output(
            [*command, str(f.fileno())], input=data, cwd=work, pass_fds=(f.fileno(),)
        )


def check(args, work):
    assert django.get_version() == "5.2.15"
    source = Path(os.__file__).read_text()
    functions = {
        node.name: ast.get_source_segment(source, node)
        for node in ast.parse(source).body
        if isinstance(node, ast.FunctionDef) and node.name in {"fdopen", "_fspath"}
    }
    (work / "fd.py").write_text(functions["fdopen"] + "\n")
    (work / "path_protocol.py").write_text(functions["_fspath"] + "\n")
    (work / "limited.py").write_text(
        "from io import IOBase\n" + inspect.getsource(LimitedStream)
    )
    entry = work / "main.py"
    shutil.copyfile(FIXTURES / "django_wsgi_reads.py", entry)
    binary = work / "django-wsgi-reads"
    compile_native(entry, binary, args.baseline)
    paths = sorted(p for p in ROOT.rglob("*.py") if p.stat().st_size >= 512)
    samples = [paths[i * (len(paths) - 1) // 99] for i in range(100)]
    assert len(set(samples)) == 100
    body = work / "body"
    body.write_bytes(b"".join(p.read_bytes()[:256] for p in samples))
    inputs, outputs = [], []
    ledger = [
        "case\tsource\toffset_in_excerpt\tlimit\toperation1\tsize1\toperation2\tsize2\t(first, second, consumed, absolute_position)"
    ]
    with body.open("rb") as f:

        def record(offset, limit, schedule):
            f.seek(offset)
            stream = LimitedStream(f, limit)
            first = take(stream, *schedule[:2])
            second = take(stream, *schedule[2:])
            result = repr((first, second, stream._pos, f.tell()))
            inputs.append("\t".join((str(offset), str(limit), *schedule)))
            outputs.append(result)
            return result

        for i, path in enumerate(samples):
            for shift in (0, 1, 7, 15, 31, 63, 95, 127, 200, 255):
                for limit in (0, 1, 2, 3, 7, 8, 15, 16, 31, 64):
                    for schedule in SCHEDULES:
                        result = record(256 * i + shift, limit, schedule)
                        ledger.append(
                            "\t".join(
                                (
                                    str(len(inputs)),
                                    str(path.relative_to(ROOT)),
                                    str(shift),
                                    str(limit),
                                    *schedule,
                                    result,
                                )
                            )
                        )
        assert len(inputs) == len(set(inputs)) == 100000
        for offset in (25599, 25600, 25601):
            record(offset, 50, SCHEDULES[1])
    data = ("\n".join(inputs) + "\n").encode()
    expected = ("\n".join(outputs) + "\n").encode()
    actual = execute([binary], body, work, data)
    if actual != expected:
        lines = actual.decode().splitlines()
        for i, (a, b) in enumerate(zip(lines, outputs)):
            assert a == b, (inputs[i], a, b)
        raise AssertionError((len(lines), len(outputs)))
    controls = work / "io_checks.py"
    shutil.copyfile(FIXTURES / controls.name, controls)
    checks = work / "io-checks"
    compile_native(controls, checks, args.baseline)
    oracle = execute([sys.executable, controls], body, work)
    assert execute([checks], body, work) == oracle
    raw = ("\n".join(ledger) + "\n").encode()
    if args.write_ledger:
        LEDGER.write_bytes(gzip.compress(raw, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == raw
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        for file in (binary, body, checks):
            shutil.copy2(file, args.save / file.name)
        (args.save / "input").write_bytes(data)
        (args.save / "expected").write_bytes(expected)
        (args.save / "controls.expected").write_bytes(oracle)
        (args.save / "replay.sh").write_text("""set -eu
cd "$(dirname "$0")"
suite=$(pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
./django-wsgi-reads 3 3<body <input > "$work/results"
cmp expected "$work/results"
cd "$work"
"$suite/io-checks" 3 3<"$suite/body" > controls
cmp "$suite/controls.expected" controls
""")
    print(
        "100,000 Django LimitedStream requests, three EOF controls and descriptor checks matched CPython"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(parser.parse_args(), Path(tmp))
