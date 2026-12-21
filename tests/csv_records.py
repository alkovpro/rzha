"""Compare streaming CSV records and dialect options with CPython's extension."""
from pathlib import Path
import subprocess
import sys
import tempfile

from django_catalog_sites import compile_native


def check(work):
    entry = work / "main.py"
    entry.write_text(r'''
import _csv
from io import StringIO

def rows(lines, **opts):
    records = _csv.reader(lines, **opts)
    for row in records:
        print((records.line_num, row))

def check_records():
    rows(['a,2\r\n', '"b,b","q""uote"\n', '\n', ',\r\n', '"two\n', 'lines",end'])
    rows(['  café;3.5;"1.0"'], delimiter=';', skipinitialspace=True)
    rows(['3.5,"2"'], quoting=2)
    rows(['abc\\,de,\\x'], escapechar='\\')
    try:
        rows(['"open'], strict=True)
    except _csv.Error as exc:
        print(str(exc))
    old = _csv.field_size_limit(2)
    try:
        rows(['abc'])
    except _csv.Error as exc:
        print(str(exc))
    _csv.field_size_limit(old)
    _csv.register_dialect("bar", delimiter="|", lineterminator="\n")
    print(_csv.get_dialect("bar").delimiter)
    buffer = StringIO()
    out = _csv.writer(buffer, "bar")
    print(out.writerow(["a|b", 'a"b', None]))
    out.writerows([[""], [], ["é", "two\nlines"]])
    print(repr(buffer.getvalue()))
    _csv.unregister_dialect("bar")
check_records()
''')
    binary = work / "csv-records"
    compile_native(entry, binary, None)
    want = subprocess.check_output([sys.executable, entry])
    got = subprocess.check_output([binary])
    assert want == got, (want, got)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
