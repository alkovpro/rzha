"""Embed a project's configured STATIC_ROOT for explicitly routed Django static views."""
import ast
import json
import mimetypes
from datetime import datetime, timezone
from pathlib import Path
import re

from django.conf import settings
from django.http import HttpRequest
from django.utils.http import ASCTIME_DATE, MONTHS, RFC1123_DATE, RFC850_DATE
from django.views.static import serve


def date_source():
    lines = ["import re", "from time import gmtime as aot_gmtime, time as aot_time"]
    for i, regex in enumerate((RFC1123_DATE, RFC850_DATE, ASCTIME_DATE)):
        pattern = re.sub(r"\(\?P<[^>]+>", "(", regex.pattern)
        lines.append(f"aot_date_{i} = re.compile({pattern!r})")
    lines += ["def aot_http_date(text):", "    if text is None:", "        return None"]
    for i, regex in enumerate((RFC1123_DATE, RFC850_DATE, ASCTIME_DATE)):
        lines.append(f"    match = aot_date_{i}.match(text)")
        lines.append("    if match is not None:")
        keys = ("year", "mon", "day", "hour", "min", "sec")
        params = ", ".join(f"match[{regex.groupindex[k]}]" for k in keys)
        lines.append(f"        return aot_date_value({params})")
    lines += ["    return None"]
    return ["\n".join(lines[:5]), f"aot_months = {dict(zip(MONTHS, range(1, 13)))!r}",
            """def aot_date_value(year, month, day, hour, minute, second):
    y = int(year)
    if y < 100:
        current = aot_gmtime(int(aot_time()))[0]
        y = y + current - current % 100 - (100 if y - current % 100 > 50 else 0)
    m = aot_months.get(month.lower(), 0)
    d = int(day)
    h = int(hour)
    mm = int(minute)
    s = int(second)
    if not m or d < 1 or h > 23 or mm > 59 or s > 59:
        return None
    leap = y % 4 == 0 and (y % 100 != 0 or y % 400 == 0)
    days = (31, 29 if leap else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31)
    if d > days[m-1]:
        return None
    return (y, m, d, h, mm, s)""", "\n".join(lines[5:])]


class AssetCompiler:
    def __init__(self, project):
        self.project = project
        self.files = []
        self.definitions = []
        self.prepared = False

    def call(self, request, kwargs):
        if set(kwargs) - {"document_root", "path", "show_indexes"} or "document_root" not in kwargs or "path" not in kwargs:
            raise ValueError("static.serve requires a path capture and STATIC_ROOT")
        path, kind = kwargs["path"]
        root = Path(ast.literal_eval(kwargs["document_root"][0])).resolve()
        if (kind != "str" or not settings.STATIC_ROOT or root != Path(settings.STATIC_ROOT).resolve()
                or not root.is_relative_to(self.project) or not root.is_dir()
                or "show_indexes" in kwargs and ast.literal_eval(kwargs["show_indexes"][0])):
            raise ValueError("embedded static assets require a project-local STATIC_ROOT and disabled directory indexes")
        if not self.prepared:
            rows = {}
            for file in sorted(root.rglob("*")):
                if file.is_symlink():
                    raise ValueError(f"unsupported symlink in STATIC_ROOT: {file.relative_to(root)}")
                if not file.is_file():
                    continue
                name = file.relative_to(root).as_posix()
                response = serve(HttpRequest(), name, root)
                try:
                    headers = tuple((k.encode("ascii"), v.encode("latin-1")) for k, v in response.items())
                finally:
                    response.close()
                stamp = datetime.fromtimestamp(int(file.stat().st_mtime), timezone.utc).timetuple()[:6]
                rows[name] = (stamp, len(self.files), headers)
                self.files.append(file)
            self.definitions = [*date_source(), f"aot_assets = {rows!r}", """def aot_asset(request, path):
    parts = []
    for part in path.split('/'):
        if part == '.' or not part:
            continue
        if part == '..':
            if not parts:
                raise AotBadRequest()
            parts.pop()
        else:
            parts.append(part)
    name = '/'.join(parts)
    if request.local_assets:
        return (200, b'OK', (), name)
    asset = aot_assets.get(name)
    if asset is None:
        raise AotHttp404()
    stamp, index, headers = asset
    since = aot_http_date(request.headers.get('if-modified-since'))
    if since is not None and stamp <= since:
        return (304, b'Not Modified', (), b'')
    return (200, b'OK', headers, index)
"""]
            self.prepared = True
        return ast.Call(ast.Name("aot_asset", ast.Load()), [request, path], []), "response"

    @staticmethod
    def write_mime_types(path):
        mimetypes.init()
        path.write_text("".join(
            "    {" + json.dumps(ext) + ", " + json.dumps(mime) + "},\n"
            for ext, mime in sorted(mimetypes.types_map.items())
            if ext.isascii() and mime.isascii() and mime.isprintable()))

    @staticmethod
    def include_table(path, project, files):
        def rust_path(name):
            return '"' + ''.join(f'\\u{{{ord(c):x}}}' for c in str(project / name)) + '"'
        path.write_text("&[\n" + "".join(f"include_bytes!({rust_path(name)}),\n" for name in files) + "]\n")
