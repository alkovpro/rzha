"""Compare socket address normalization followed by Django host-pattern matching."""
import argparse
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django.utils.http import is_same_domain
from django_catalog_sites import FIXTURES, compile_native


def cases(group):
    for offset in range(1000):
        i = group * 1000 + offset
        a, b = divmod(i, 256)
        ipv4 = f"192.0.{a}.{b}"
        ipv6 = f"2001:db8::{i:x}"
        variants = [(ipv4, ipv4), (ipv6.upper(), f"[{ipv6}]"),
                    (f"2001:0db8:0000:0000:0000:0000:0000:{i:04x}", f"[{ipv6}]"),
                    (f"::ffff:{ipv4}", f"[::ffff:{ipv4}]"),
                    (f"{ipv4}.0", ipv4), (f"{ipv6}::f", f"[{ipv6}]")]
        for address, expected in variants:
            for pattern in [expected, "." + expected, ".invalid", "elsewhere", ""]:
                yield f"{address}|{pattern}"


def check(work, opts):
    assert django.get_version() == "5.2.15"
    (work / "domains.py").write_text(inspect.getsource(is_same_domain))
    fixture = (FIXTURES / "django_ip_hosts.py").read_text()
    entry = work / "entry.py"
    entry.write_text(fixture)
    binary = work / "django-ip-hosts"
    compile_native(entry, binary, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from domains import", "from django.utils.http import"))
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
    for group in range(10):
        rows = list(cases(group))
        assert len(set(rows)) == 30_000
        data = ("\n".join(rows) + "\n").encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == len(rows)
        assert actual == expected, next((r, a, b) for r, a, b in
                zip(rows, actual.splitlines(), expected.splitlines(), strict=True) if a != b)
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-ip-hosts < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 IP host-pattern cases matched CPython and Django")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch).resolve(), parser.parse_args())
