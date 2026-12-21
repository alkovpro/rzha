"""Differential tests of integer-enum status codes in Django response-body removal."""
import argparse
import ast
import gzip
from http import HTTPStatus
from itertools import product
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

import django
from django_catalog_sites import FIXTURES, REPO, ROOT, compile_native

LEDGER = REPO / "docs/django-enum-responses.tsv.gz"
METHODS = ("HEAD", "GET", "POST", "OPTIONS", "head")
NATIVE_TYPES = """
class Request:
    pass

class Response:
    pass

def make_response(status, streaming, payload):
    r = Response()
    r.status_code = status
    r.streaming = streaming
    if streaming:
        r.streaming_content = [payload[:3], payload[3:]]
    else:
        r.content = payload
    return r
"""
ORACLE_TYPES = """
from django.conf import settings
settings.configure(DEFAULT_CHARSET="utf-8")
from django.http import HttpRequest as Request, HttpResponse, StreamingHttpResponse

def make_response(status, streaming, payload):
    if streaming:
        r = StreamingHttpResponse([payload[:3], payload[3:]])
    else:
        r = HttpResponse(payload)
    r.status_code = status
    return r
"""


def checked_output(command, data=b""):
    return subprocess.run(command, input=data, stdout=subprocess.PIPE, check=True).stdout


def verify(work, options):
    assert django.get_version() == "5.2.15"
    statuses = [s for s in HTTPStatus if s.value <= 508]
    paths = sorted(p.relative_to(ROOT).as_posix() for p in ROOT.rglob("*.py"))
    payloads = [""] + [paths[i * (len(paths) - 1) // 498] for i in range(499)]
    assert len(set(payloads)) == 500 and len(statuses) == 60
    (work / "statuses.py").write_text("from enum import IntEnum\nclass Status(IntEnum):\n" +
                                      "".join(f"    {s.name} = {int(s)}\n" for s in statuses))
    source = (ROOT / "test/client.py").read_text()
    fn = next(n for n in ast.parse(source).body if getattr(n, "name", "") == "conditional_content_removal")
    (work / "removal.py").write_text(ast.get_source_segment(source, fn) + "\n")
    (work / "response_types.py").write_text(NATIVE_TYPES)
    (work / "oracle_types.py").write_text(ORACLE_TYPES)
    entry = work / "main.py"
    fixture = (FIXTURES / "django_enum_responses.py").read_text()
    entry.write_text(fixture)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from statuses import Status", "from http import HTTPStatus as Status")
                      .replace("from removal import", "from django.test.client import")
                      .replace("from response_types import", "from oracle_types import"))
    binary = work / "django-enum-responses"
    compile_native(entry, binary, options.baseline)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp)', "trap 'rm -f \"$tmp\"' EXIT"]
    if options.save:
        options.save.mkdir(exist_ok=True, parents=True)
        shutil.copy2(binary, options.save / binary.name)

    # Verify a real Django IntEnum without loading its optional native GDAL dependency.
    srs = (ROOT / "contrib/gis/gdal/srs.py").read_text()
    axis = next(n for n in ast.parse(srs).body if getattr(n, "name", "") == "AxisOrder")
    controls = work / "controls.py"
    controls.write_text((FIXTURES / "enum_import_controls.py").read_text()
                        + "\n" + ast.get_source_segment(srs, axis) + "\n"
                        + "assert not AxisOrder.TRADITIONAL and AxisOrder.AUTHORITY == 1\n"
                        + "print((list(AxisOrder), issubclass(AxisOrder, int)))\n")

    control_binary = work / "enum-controls"
    compile_native(controls, control_binary, options.baseline)
    reference = checked_output([sys.executable, controls])
    assert checked_output([control_binary]) == reference
    # A separate process should use the same OS clock epoch as CPython.
    clock_entry = work / "clock.py"
    clock_entry.write_text("from time import monotonic, monotonic_ns\nprint(monotonic())\nprint(monotonic_ns())\n")
    clock = work / "clock"
    compile_native(clock_entry, clock, options.baseline)
    start = time.monotonic_ns()
    seconds, ns = checked_output([clock]).splitlines()
    end = time.monotonic_ns()
    assert start <= int(ns) <= end and start / 1e9 <= float(seconds) <= end / 1e9
    if options.save:
        shutil.copy2(control_binary, options.save / control_binary.name)
        (options.save / "controls.expected").write_bytes(reference)
        replay.extend(['./enum-controls > "$tmp"', 'cmp "$tmp" controls.expected'])

    ledger = bytearray(b"case\tmethod\tstatus\tmode\tpayload\tresult\n")
    count = 0
    for group, method in enumerate(METHODS):
        cases = list(product(statuses, ("buffer", "stream"), payloads))
        data = "".join(f"{int(s)}\t{method}\t{mode}\t{body}\n" for s, mode, body in cases).encode()
        expected = checked_output([sys.executable, oracle], data)
        actual = checked_output([binary], data)
        if actual != expected:
            for case, got, want in zip(cases, actual.splitlines(), expected.splitlines(), strict=True):
                assert got == want, (method, case, got, want)
            raise AssertionError("output length or trailing newline mismatch")
        for (s, mode, body), row in zip(cases, expected.splitlines(), strict=True):
            count += 1
            ledger.extend(f"{count}\t{method}\t{int(s)}\t{mode}\t{body}\t".encode() + row + b"\n")
        if options.save:
            (options.save / f"{group}.input").write_bytes(data)
            (options.save / f"{group}.expected").write_bytes(expected)
            replay.extend([f'./{binary.name} < {group}.input > "$tmp"', f'cmp "$tmp" {group}.expected'])
    assert count == 300_000
    if options.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if options.save:
        (options.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print(f"{count:,} Django response-body cases and native import controls matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as temp:
        verify(Path(temp).resolve(), parser.parse_args())
