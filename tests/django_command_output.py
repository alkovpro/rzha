"""Django management command output and process-exit differential tests."""
import argparse
import gettext
import gzip
from itertools import product
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

import django
from django_catalog_sites import FIXTURES, REPO, ROOT, class_slice, compile_native

LEDGER = REPO / "docs/django-command-output.tsv.gz"
ROUTES = ("ot", "ob", "et", "eb")
EXIT_MODES = ("lock", "inspect", "mutate", "bare", "default", "text", "tuple", "parser",
              "library", "0", "1", "255", "256", "-9", "1099511627783", str(2**90))


def messages():
    # Take a deterministic sample across three installed Django catalogs.
    strings = set()
    for lang in ("de", "es", "ja"):
        path = ROOT / f"conf/locale/{lang}/LC_MESSAGES/django.mo"
        with path.open("rb") as f:
            strings.update(gettext.GNUTranslations(f)._catalog.values())
    pool = sorted(s for s in strings if 0 < len(s) <= 80 and not any(c in s for c in "\x00\t")
                  and s.splitlines() == [s])
    assert len(pool) >= 199
    return [""] + [pool[i * (len(pool) - 1) // 198] for i in range(199)]


def prepare(work):
    base = ROOT / "core/management/base.py"
    (work / "output_slice.py").write_text(class_slice(base, "OutputWrapper", {"__init__", "write"}))
    parser = class_slice(Path(sysconfig.get_path("stdlib")) / "argparse.py", "ArgumentParser",
                         {"exit", "error", "_print_message", "print_usage"})
    (work / "parser_slice.py").write_text(
        "import sys as _sys\ndef _(msg):\n    return msg\nclass CommandError(Exception):\n    pass\n" +
        parser + '    def format_usage(self):\n        return "usage: " + self.prog + " [options]\\n"\n' +
        class_slice(base, "CommandParser", {"error"}).replace("class CommandParser:", "class CommandParser(ArgumentParser):")
    )
    (work / "cycle_provider.py").write_text(
        "def load_timezone():\n    import cycle_consumer\n    return cycle_consumer.Zone\nclass Zone:\n    pass\n"
    )
    (work / "cycle_consumer.py").write_text("from cycle_provider import Zone\n")


def check(work, options):
    assert django.get_version() == "5.2.15"
    prepare(work)
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'tmp=$(mktemp -d)', 'trap \'rm -rf "$tmp"\' EXIT']
    def compile_fixture(name, binary, replacements):
        entry = work / (name + ".py")
        source = (FIXTURES / entry.name).read_text()
        entry.write_text(source)
        compile_native(entry, work / binary, options.baseline)
        for old, new in replacements:
            assert old in source
            source = source.replace(old, new)
        oracle = work / ("oracle_" + name + ".py")
        oracle.write_text(source)
        if options.save:
            shutil.copy2(work / binary, options.save / binary)
        return oracle

    if options.save:
        options.save.mkdir(parents=True, exist_ok=True)
    def compare(binary, oracle, arg, data=b""):
        reference = subprocess.run([sys.executable, oracle, arg], input=data, capture_output=True)
        native = subprocess.run([work / binary, arg], input=data, capture_output=True)
        assert (native.returncode, native.stdout, native.stderr) == (
            reference.returncode, reference.stdout, reference.stderr
        ), (arg, native.returncode, reference.returncode, native.stderr[:500], reference.stderr[:500])
        if options.save:
            prefix = binary + "." + arg
            for suffix, content in (("out", reference.stdout), ("err", reference.stderr)):
                (options.save / f"{prefix}.{suffix}").write_bytes(content)
            reader = '< input' if data else '< /dev/null'
            replay.extend(['status=0', f'./{binary} {arg} {reader} > "$tmp/out" 2> "$tmp/err" || status=$?',
                           f'test "$status" = {reference.returncode}', f'cmp "$tmp/out" {prefix}.out',
                           f'cmp "$tmp/err" {prefix}.err'])
        return reference

    binary = "command-exit-controls"
    oracle = compile_fixture("command_exit_controls", binary, [
        ("from parser_slice import", "from django.core.management.base import"),
        ("p = CommandParser()", 'p = CommandParser(usage="%(prog)s [options]")'),
    ])
    expected_status = (0, 0, 13, 0, 0, 1, 1, 2, 0, 0, 1, 255, 0, 247, 7, 255)
    for mode, status in zip(EXIT_MODES, expected_status, strict=True):
        result = compare(binary, oracle, mode)
        assert result.returncode == status and result.stdout.endswith(b"shutdown\n"), mode
    binary = "django-command-output"
    oracle = compile_fixture("django_command_output", binary, [
        ("from output_slice import OutputWrapper", "from django.core.management.base import OutputWrapper")
    ])
    cases = [f"{msg}\t{suffix}\t{default}\t{override}\t{style}"
             for msg, suffix, default, override, style in product(messages(), range(5), range(5), range(5), range(3))]
    assert len(cases) == len(set(cases)) == 75_000
    data = ("\n".join(cases) + "\n").encode()
    if options.save:
        (options.save / "input").write_bytes(data)
    ledger = bytearray(b"case\troute\tmessage\tsuffix\tdefault\toverride\tstyle\tutf8_hex\n")
    for k, route in enumerate(ROUTES):
        ref = compare(binary, oracle, route, data)
        stream, other = (ref.stdout, ref.stderr) if route[0] == "o" else (ref.stderr, ref.stdout)
        assert not other and ref.returncode == 0
        fields = stream.split(b"\0")
        assert len(fields) == len(cases) + 1 and not fields[-1]
        for index, (case, field) in enumerate(zip(cases, fields), 1 + k * len(cases)):
            ledger.extend(f"{index}\t{route}\t{case}\t{field.hex()}\n".encode())
    if options.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if options.save:
        (options.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print(f"300,000 Django output cases and {len(EXIT_MODES)} process exits matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--save", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    with tempfile.TemporaryDirectory() as scratch:
        check(Path(scratch).resolve(), parser.parse_args())
