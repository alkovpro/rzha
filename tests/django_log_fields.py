"""Parse configurable Django server log formats and compare every field with CPython."""
import argparse
from itertools import product
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile
import ast

import django

from django.utils.log import DEFAULT_LOGGING
from django_catalog_sites import FIXTURES, ROOT, class_slice, compile_native


def check(work, opts):
    assert django.get_version() == "5.2.15"
    source = "import _string\n" + class_slice(Path(sysconfig.get_path("stdlib")) / "string.py",
                                              "Formatter", {"parse"})
    source += class_slice(ROOT / "utils/log.py", "ServerFormatter", {"uses_server_time"})
    (work / "log_fields.py").write_text(source)
    entry = work / "entry.py"
    fixture = (FIXTURES / "django_log_fields.py").read_text()
    entry.write_text(fixture)
    exe = work / "django-log-fields"
    compile_native(entry, exe, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from log_fields import Formatter, ServerFormatter",
                                      "from string import Formatter\nfrom django.utils.log import ServerFormatter"))
    stdlib = (Path(sysconfig.get_path("stdlib")) / "string.py").read_text()
    capwords = next(n for n in ast.parse(stdlib).body if getattr(n, "name", "") == "capwords")
    entry.write_text("import _string\n" + ast.get_source_segment(stdlib, capwords) + "\n" +
                     (FIXTURES / "format_controls.py").read_text())
    controls = work / "format-controls"
    compile_native(entry, controls, opts.baseline)
    expected_controls = subprocess.check_output([sys.executable, entry])
    actual_controls = subprocess.check_output([controls])
    assert expected_controls == actual_controls, (expected_controls, actual_controls)
    initial = DEFAULT_LOGGING["formatters"]["django.server"]["format"]
    assert initial == "[{server_time}] {message}"
    names = ["message", "0.attr", "record[٤]", "record[💛].status", "record[!:}]",
             "record[]", "record[0]bad", "9999999999999999999999"]
    specs = ["", ":03d", ":>{width}", ":.2f", ":{{}}"]
    conversions = ["", "!s", "!r", "!a", "!💛"]
    # Each prefix identifies a log event and alternates the time placeholder.
    # Escaped braces force a literal chunk before the field under inspection.
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp)', """trap 'rm -f "$tmp"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(exe, opts.save / exe.name)
        shutil.copy2(controls, opts.save / controls.name)
        (opts.save / "controls.out").write_bytes(expected_controls)
        replay.extend(['./format-controls > "$tmp"', 'cmp controls.out "$tmp"'])
    for group in range(15):
        rows = []
        for idx in range(group * 100, (group + 1) * 100):
            prefix = initial if idx % 2 == 0 else "{message}"
            for name, spec, conv in product(names, specs, conversions):
                rows.append(prefix + " {{" + str(idx) + "}} {" + name + conv + spec + "}")
        assert len(rows) == len(set(rows)) == 20_000
        data = ("\n".join(rows) + "\n").encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([exe], input=data)
        for row, want, got in zip(rows, expected.splitlines(), actual.splitlines(), strict=True):
            assert want == got, (row, want, got)
        assert expected == actual
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-log-fields < {group}.in > "$tmp"', f'cmp "$tmp" {group}.out'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django log format parses matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch), parser.parse_args())
