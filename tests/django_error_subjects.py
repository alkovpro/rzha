"""Check native logging tracebacks and Django administrative email subjects."""
import argparse
import inspect
from itertools import product
import logging
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django

from django_catalog_sites import FIXTURES, ROOT, class_slice, compile_native
from django_command_output import messages


def check(work, opts):
    assert django.get_version() == "5.2.15"
    (work / "email_log.py").write_text("import io\nimport traceback\n" +
        class_slice(Path(inspect.getfile(logging)), "Formatter", {"formatException"}) +
        class_slice(ROOT / "utils/log.py", "AdminEmailHandler", {"format_subject"}))
    entry = work / "entry.py"
    source = (FIXTURES / "django_error_subjects.py").read_text()
    entry.write_text(source)
    exe = work / "django-error-subjects"
    compile_native(entry, exe, opts.baseline)
    oracle = work / "oracle.py"
    oracle.write_text(source.replace("from email_log import AdminEmailHandler, Formatter",
        "from django.utils.log import AdminEmailHandler\nfrom logging import Formatter")
        .replace("mailer = AdminEmailHandler()", "mailer = object.__new__(AdminEmailHandler)"))
    control = FIXTURES / "traceback_print_controls.py"
    controls = work / "trace-controls"
    compile_native(control, controls, opts.baseline)
    ref = subprocess.check_output([sys.executable, control])
    got = subprocess.check_output([controls])
    assert got == ref, (ref, got)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp)', """trap 'rm -f "$tmp"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(exe, opts.save / exe.name)
    pool = messages()
    for i in range(10):
        rows = [f"{msg}\t{suf}\t{pref}\t{kind}\t{nl}\t{mode}"
                for msg, suf, pref, kind, nl, mode in
                product(pool[i*20:(i+1)*20],range(5),range(5),range(4),range(5),range(3))]
        assert len(set(rows)) == 30_000
        data = ("\n".join(rows) + "\n").encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([exe], input=data)
        for row, want, got in zip(rows, expected.splitlines(), actual.splitlines(), strict=True):
            assert want == got, (row, want, got)
        assert expected == actual
        if opts.save:
            (opts.save / f"{i}.in").write_bytes(data)
            (opts.save / f"{i}.out").write_bytes(expected)
            replay.extend([f'./django-error-subjects < {i}.in > "$tmp"', f'cmp {i}.out "$tmp"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 Django error subjects matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch).resolve(), parser.parse_args())
