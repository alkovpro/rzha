"""Exercise Django's frame filter with live native frames and real parameter names."""

import argparse
import ast
import inspect
from collections import Counter
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django
from django_catalog_sites import ROOT, REPO, FIXTURES, class_slice, compile_native

LEDGER = REPO / "docs/django-frame-decisions.tsv"


def names_from_django():
    shapes = []
    for file in sorted(ROOT.rglob("*.py")):
        for node in sorted(
            (
                n
                for n in ast.walk(ast.parse(file.read_bytes()))
                if isinstance(n, ast.FunctionDef)
            ),
            key=lambda n: n.lineno,
        ):
            args = node.args
            names = [
                p.arg
                for p in args.posonlyargs + args.args + args.kwonlyargs
                if p.arg not in {"self", "cls"}
            ]
            if len(names) >= 8:
                shapes.append(
                    (
                        str(file.relative_to(ROOT.parent)),
                        node.lineno,
                        node.name,
                        names[:8],
                    )
                )
    assert len(shapes) >= 50
    return shapes[:50]


def sources(work, shapes):
    report = work / "report.py"
    report.write_text(
        "from django.conf import settings\nfrom django.views.debug import SafeExceptionReporterFilter\n"
        "from django.views.decorators.debug import sensitive_variables\nsettings.configure(DEBUG=False)\n"
        "reporter = SafeExceptionReporterFilter()\n"
        "def wrap(names, func, values):\n    return sensitive_variables(*names)(func)(*values)\n"
    )
    entry = work / "main.py"
    probes = [
        f"def probe_{i}({', '.join(names)}):\n    return list(reporter.get_traceback_frame_variables(None, sys._getframe()))\n"
        for i, (_, _, _, names) in enumerate(shapes)
    ]
    entry.write_text(
        "import sys\nfrom report import reporter, wrap, settings\n"
        + "\n".join(probes)
        + "\nprobes = ["
        + ", ".join(f"probe_{i}" for i in range(len(probes)))
        + "]\n"
        + (FIXTURES / "django_frame_driver.py").read_text()
    )
    return report, entry


def native_report(report):
    src = (ROOT / "views/decorators/debug.py").read_text()
    wrapper = next(
        n
        for n in ast.walk(ast.parse(src))
        if isinstance(n, ast.FunctionDef) and n.name == "sensitive_variables_wrapper"
    )
    # Lift the wrapper and pass its three closed-over names explicitly.
    body = "\n".join(
        line[8:]
        for line in src.splitlines()[wrapper.body[0].lineno - 1 : wrapper.end_lineno]
    )
    report.write_text(
        # The Django 5.2 filter also consults coroutine metadata. The test
        # only registers synchronous probes, so the coroutine registry is empty.
        f"class inspect:\n    CO_COROUTINE = {inspect.CO_COROUTINE}\n"
        "coroutine_functions_to_sensitive_variables = {}\n"
        # Builtin hash is unavailable in this subset. Fail if a synchronous
        # frame is misclassified instead of silently taking the async path.
        "def hash(value):\n    assert False, 'unexpected coroutine frame'\n"
        "class Settings:\n    DEBUG = False\nsettings = Settings()\nclass MultiValueDict:\n    pass\n"
        + class_slice(
            ROOT / "views/debug.py",
            "SafeExceptionReporterFilter",
            {
                "cleansed_substitute",
                "is_active",
                "get_traceback_frame_variables",
                "cleanse_special_types",
                "get_cleansed_multivaluedict",
            },
        )
        + "\nreporter = SafeExceptionReporterFilter()\n"
        + "def sensitive_variables_wrapper(variables, func, sensitive_variables_wrapper, *func_args, **func_kwargs):\n"
        + body
        + "\n"
        + "def wrap(names, func, values):\n    return sensitive_variables_wrapper(names, func, sensitive_variables_wrapper, *values)\n"
    )


def warning_check(work, baseline):
    import warnings

    source = Path(warnings.__file__).read_text()
    nodes = {
        n.name: n for n in ast.parse(source).body if isinstance(n, ast.FunctionDef)
    }
    warning_source = work / "warning_source.py"
    warning_source.write_text(
        "import warnings\nfrom warnings import warn, filterwarnings\nwarnings.resetwarnings()\n"
        "def show(message, category, filename, lineno, file=None, line=None):\n"
        "    print((str(message), category.__name__, filename.split('/')[-1], lineno))\n"
        "warnings.showwarning = show\n"
    )
    entry = work / "frame_warnings.py"
    shutil.copyfile(FIXTURES / entry.name, entry)
    expected = subprocess.check_output([sys.executable, entry])
    # Route the final display callback to stdout. Update the module's version
    # counter through f_globals when the original filter registration code calls back.
    warning_source.write_text(
        'import sys\nfilters = []\nonceregistry = {}\ndefaultaction = "default"\n_filters_version = 1\n'
        'def _filters_mutated():\n    ns = sys._getframe().f_globals\n    ns["_filters_version"] = ns["_filters_version"] + 1\n'
        + class_slice(Path(warnings.__file__), "WarningMessage", {"__init__"})
        + '\ndef _showwarnmsg(item):\n    print((str(item.message), item.category.__name__, item.filename.split("/")[-1], item.lineno))\n'
        + "\n".join(
            ast.get_source_segment(source, nodes[name])
            for name in (
                "_add_filter",
                "filterwarnings",
                "_is_internal_filename",
                "_is_filename_to_skip",
                "_is_internal_frame",
                "_next_external_frame",
                "warn_explicit",
                "warn",
            )
            if name in nodes
        )
    )
    binary = work / "frame-warnings"
    compile_native(entry, binary, baseline)
    actual = subprocess.check_output([binary])
    assert actual == expected, (actual, expected)
    return binary, expected


def check(args, work):
    assert django.get_version() == "5.2.15"
    shapes = names_from_django()
    report, entry = sources(work, shapes)
    masks = [(73 * i) % 256 for i in range(250)]
    rows = []
    for i, (_, _, _, names) in enumerate(shapes):
        for mask in masks:
            marked = [n for j, n in enumerate(names) if mask & (1 << j)]
            rows.append(f"{i}\tactive\t{','.join(marked)}")
    rows.extend(["0\tdebug\t", "0\tplain\t", "0\tdebug\t" + shapes[0][3][0]])
    data = ("\n".join(rows) + "\n").encode()
    expected = subprocess.check_output([sys.executable, entry], input=data)
    native_report(report)
    binary = work / "django-frame-filter"
    compile_native(entry, binary, args.baseline)
    result = subprocess.run([binary], input=data, capture_output=True)
    assert result.returncode == 0, result.stderr[-2000:]
    assert result.stdout == expected, next(
        (
            (i, a, b)
            for i, (a, b) in enumerate(
                zip(result.stdout.splitlines(), expected.splitlines())
            )
            if a != b
        ),
        "output length",
    )
    results = expected.decode().splitlines()
    assert len(results) == len(rows)
    ledger = ["case\tDjango source\tfunction\tmarked parameters\tframe local\toutcome"]
    counts = Counter()
    for i, (path, line, name, params) in enumerate(shapes):
        for j, mask in enumerate(masks):
            fields = ast.literal_eval(results[i * len(masks) + j])
            assert [k for k, v in fields] == params
            marked = [p for bit, p in enumerate(params) if mask & (1 << bit)]
            for bit, (p, value) in enumerate(fields):
                hidden = value == "********************"
                assert hidden == (not marked or p in marked)
                assert hidden or value == bit + 1
                outcome = "redacted" if hidden else "visible"
                counts[outcome] += 1
                ledger.append(
                    f"{len(ledger)}\t{path}:{line}\t{name}\t{','.join(marked) or '__ALL__'}\t{p}\t{outcome}"
                )
    assert len(ledger) == 100001
    text = "\n".join(ledger) + "\n"
    if args.write_ledger:
        LEDGER.write_text(text)
    else:
        assert text == LEDGER.read_text()
    control = work / "frame_checks.py"
    shutil.copyfile(FIXTURES / "frame_exports.py", work / "frame_exports.py")
    shutil.copyfile(FIXTURES / "frame_checks.py", control)
    checks = work / "frame-checks"
    compile_native(control, checks, args.baseline)
    env = {**os.environ, "PYTHONWARNINGS": "", "PYTHONDEVMODE": ""}
    control_output = subprocess.check_output([sys.executable, control], env=env)
    assert subprocess.check_output([checks], env=env) == control_output
    options = {**env, "PYTHONWARNINGS": "ignore,always,ignore,,default", "PYTHONDEVMODE": "1"}
    options_output = subprocess.check_output([sys.executable, control], env=options)
    assert subprocess.check_output([checks], env=options) == options_output
    warning_binary, warning_output = warning_check(work, args.baseline)
    if args.save:
        args.save.mkdir(exist_ok=True, parents=True)
        for exe in (binary, checks, warning_binary):
            shutil.copy2(exe, args.save / exe.name)
        (args.save / "warnings.expected").write_bytes(warning_output)
        (args.save / "input").write_bytes(data)
        (args.save / "expected").write_bytes(expected)
        (args.save / "checks.expected").write_bytes(control_output)
        (args.save / "options.expected").write_bytes(options_output)
        (args.save / "replay.sh").write_text(
            """set -eu
cd "$(dirname "$0")"
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
./django-frame-filter < input > "$tmp"
cmp expected "$tmp"
PYTHONWARNINGS='' PYTHONDEVMODE='' ./frame-checks > "$tmp"
cmp checks.expected "$tmp"
PYTHONWARNINGS='ignore,always,ignore,,default' PYTHONDEVMODE=1 ./frame-checks > "$tmp"
cmp options.expected "$tmp"
./frame-warnings > "$tmp"
cmp warnings.expected "$tmp"
"""
        )
    print(
        "100,000 frame-local decisions matched installed Django",
        dict(counts),
        flush=True,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as directory:
        check(parser.parse_args(), Path(directory))
