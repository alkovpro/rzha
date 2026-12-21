"""Compare readiness-gated Django WSGI reads on actual kernel descriptors."""
import argparse
import ast
import gzip
import inspect
import os
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

import django
from django.core.handlers.wsgi import LimitedStream
from django_catalog_sites import FIXTURES, REPO, ROOT, class_slice, compile_native

LEDGER = REPO / "docs/django-selector-reads.tsv.gz"


def prepare(work):
    source = Path(os.__file__).read_text()
    fn = next(n for n in ast.parse(source).body if getattr(n, "name", "") == "fdopen")
    (work / "fd.py").write_text(ast.get_source_segment(source, fn) + "\n")
    (work / "limited.py").write_text("from io import IOBase\n" + inspect.getsource(LimitedStream))
    stdlib = Path(sysconfig.get_path("stdlib")) / "selectors.py"
    source = stdlib.read_text()
    subclass = next(n for n in ast.walk(ast.parse(source)) if isinstance(n, ast.ClassDef) and n.name == "PollSelector")
    methods = class_slice(stdlib, "_PollLikeSelector", {"select"})
    # Keep the target's PollSelector class and its polling loop. Supply a
    # descriptor registry limited to the integer keys used by this fixture.
    (work / "poll_slice.py").write_text(
        "import select\nimport math\nEVENT_READ = 1\nEVENT_WRITE = 2\n"
        "class Key:\n    def __init__(self, events):\n        self.events = events\n"
        + methods +
        "    def __init__(self):\n        self._selector = self._selector_cls()\n        self.keys = {}\n"
        "    def watch(self, fd, events, data):\n        self.keys[fd] = Key(events)\n"
        "        mask = (self._EVENT_READ if events & 1 else 0) | (self._EVENT_WRITE if events & 2 else 0)\n"
        "        self._selector.register(fd, mask)\n"
        "    def forget(self, fd):\n        self._selector.unregister(fd)\n        del self.keys[fd]\n"
        "    def _key_from_fd(self, fd):\n        return self.keys.get(fd)\n" +
        ast.get_source_segment(source, subclass) + "\n"
    )
    (work / "reference.py").write_text(
        "from selectors import PollSelector as Base\nclass PollSelector(Base):\n"
        "    watch = Base.register\n    forget = Base.unregister\n"
    )
    fixture = (FIXTURES / "django_selector_reads.py").read_text()
    entry = work / "main.py"
    entry.write_text(fixture)
    oracle = work / "oracle.py"
    oracle.write_text(fixture.replace("from limited import", "from django.core.handlers.wsgi import")
                      .replace("from fd import", "from os import").replace("from poll_slice import", "from reference import"))
    return entry, oracle


def verify(work, opts):
    assert django.get_version() == "5.2.15"
    entry, oracle = prepare(work)
    binary = work / "django-selector-reads"
    compile_native(entry, binary, opts.baseline)
    # 1,500 offsets x 5 limits x 5 read sizes x 4 masks x 2 implementations.
    rows = [f"{i}\t{limit}\t{ask}\t{mask}" for i in range(1500) for limit in (0, 1, 4, 8, 15)
            for ask in (-1, 0, 2, 7, 11) for mask in range(4)]
    data = ("\n".join(rows) + "\n").encode()
    assert len(set(rows)) == 150_000
    body = work / "body"
    body.write_bytes((ROOT / "core/handlers/wsgi.py").read_bytes()[:1510])
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'd=$(mktemp -d)', """trap 'rm -rf "$d"' EXIT""",
              'mkfifo "$d/fifo"', 'exec 3<>body 4<>"$d/fifo"']
    if opts.save:
        opts.save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, opts.save / binary.name)
        shutil.copy2(body, opts.save / "body")
        (opts.save / "input").write_bytes(data)
    controls = work / "selector-controls"
    control_source = FIXTURES / "selector_controls.py"
    compile_native(control_source, controls, opts.baseline)
    # A regular file gives a stable zero-timeout readiness result on Linux and macOS.
    with body.open("rb") as f:
        expected = subprocess.check_output([sys.executable, control_source], stdin=f)
        f.seek(0)
        actual = subprocess.check_output([controls], stdin=f)
    assert expected == actual, (expected,actual)
    if opts.save:
        shutil.copy2(controls, opts.save / controls.name)
        (opts.save / "controls.expected").write_bytes(expected)
        replay.extend(['./selector-controls < body > "$d/control"', 'cmp "$d/control" controls.expected'])
    ledger = bytearray(b"case\tbackend\toffset\tlimit\tread_size\tmask\tready_bytes_consumed_position\n")
    count = 0
    reader, writer = os.pipe()
    try:
        with body.open("r+b") as f:
            descriptors = (f.fileno(), reader)
            for mode in ("select", "poll"):
                args = [*map(str, descriptors), mode]
                expected = subprocess.check_output([sys.executable, oracle, *args], pass_fds=descriptors, input=data)
                actual = subprocess.check_output([binary, *args], pass_fds=descriptors, input=data)
                for row, want, got in zip(rows, expected.splitlines(), actual.splitlines(), strict=True):
                    assert want == got, (mode, row, want, got)
                    count += 1
                    ledger.extend(f"{count}\t{mode}\t{row}\t".encode() + want + b"\n")
                assert expected == actual
                if opts.save:
                    (opts.save / f"{mode}.expected").write_bytes(expected)
                    replay.extend([f'./{binary.name} 3 4 {mode} < input > "$d/output"', f'cmp "$d/output" {mode}.expected'])
    finally:
        os.close(reader)
        os.close(writer)
    assert count == 300_000
    if opts.write_ledger:
        LEDGER.write_bytes(gzip.compress(ledger, mtime=0))
    else:
        assert gzip.decompress(LEDGER.read_bytes()) == ledger
    if opts.save:
        (opts.save / "replay.sh").write_text("\n".join(replay) + "\n")
    print(f"{count:,} Django readiness-gated reads matched CPython")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--write-ledger", action="store_true")
    parser.add_argument("--save", type=Path)
    with tempfile.TemporaryDirectory() as temp:
        verify(Path(temp), parser.parse_args())
