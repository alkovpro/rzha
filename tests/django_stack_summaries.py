"""Compare asyncio stack extraction on the Django import path with target CPython."""
import argparse
import inspect
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from django.conf import LazySettings

from asyncio import constants, format_helpers
from django_catalog_sites import FIXTURES, compile_native


def warning_control(work, baseline):
    # Django examines the fourth frame from the end to distinguish an external
    # setting access from one originating inside its own package.
    package = work / "sampleapp"
    package.mkdir()
    (package / "__init__.py").touch()
    caller = "def access(proxy):\n    proxy.read()\n"
    (package / "internal.py").write_text(caller)
    (work / "external.py").write_text(caller)
    (work / "paths.py").write_text("import posixpath as path\n")
    (work / "sink.py").write_text("def warn(message, category, stacklevel):\n    print((message, category.__name__, stacklevel))\n")
    (work / "settings_sample.py").write_text(
        "import traceback\nimport paths as os\nimport sink as warnings\nimport sampleapp as django\n"
        "class Settings:\n" + inspect.getsource(LazySettings._show_deprecation_warning)
    )
    entry = work / "warning_entry.py"
    driver = """from settings_sample import Settings
from sampleapp.internal import access as internal
from external import access as external

class Proxy:
    def read(self):
        self.setting()

    def setting(self):
        Settings()._show_deprecation_warning("setting read", ValueError)

proxy = Proxy()
internal(proxy)
external(proxy)
"""
    entry.write_text(driver)
    binary = work / "django-setting-warning"
    compile_native(entry, binary, baseline)
    oracle = work / "warning_oracle.py"
    oracle.write_text(driver.replace("from settings_sample import Settings",
        "import django.conf as conf\nfrom django.conf import LazySettings as Settings\n"
        "import sampleapp, sink\nconf.django = sampleapp\nconf.warnings = sink"))
    expected = subprocess.check_output([sys.executable, oracle])
    assert expected == b"('setting read', 'ValueError', 2)\n"
    assert subprocess.check_output([binary]) == expected
    return binary, expected


def check(work, opts):
    (work / "constants.py").write_text(f"DEBUG_STACK_DEPTH = {constants.DEBUG_STACK_DEPTH}\n")
    (work / "capture.py").write_text(
        "import constants\nimport traceback\nimport sys\n" + inspect.getsource(format_helpers.extract_stack)
    )
    fixture = (FIXTURES / "django_stack_summaries.py").read_text()
    entry = work / "main.py"
    entry.write_text(fixture)
    binary = work / "django-stack-summaries"
    compile_native(entry, binary, opts.baseline, optimized=True)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from capture import", "from asyncio.format_helpers import"))
    controls = work / "stack-controls"
    compile_native(FIXTURES / "stack_controls.py", controls, opts.baseline)
    expected_controls = subprocess.check_output([sys.executable, FIXTURES / "stack_controls.py"])
    assert subprocess.check_output([controls]) == expected_controls
    warning, warning_expected = warning_control(work, opts.baseline)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        for exe in (binary, controls, warning):
            shutil.copy2(exe, opts.save / exe.name)
        (opts.save / "warning.out").write_bytes(warning_expected)
        replay.extend(['./django-setting-warning > "$out"', 'cmp warning.out "$out"'])
        (opts.save / "controls.out").write_bytes(expected_controls)
        replay.extend(['./stack-controls > "$out"', 'cmp controls.out "$out"'])
    for group in range(10):
        data = "".join(f"request/{i}\n" for i in range(group * 5000, (group + 1) * 5000)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data)
        actual = subprocess.check_output([binary], input=data)
        assert len(expected.splitlines()) == 30_000
        assert actual == expected
        if opts.save:
            (opts.save / f"{group}.in").write_bytes(data)
            (opts.save / f"{group}.out").write_bytes(expected)
            replay.extend([f'./django-stack-summaries < {group}.in > "$out"', f'cmp {group}.out "$out"'])
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print("300,000 asyncio stack summaries and captured request labels matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp).resolve(), parser.parse_args())
