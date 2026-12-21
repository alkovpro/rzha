"""Compare Django class initializers and admindocs callable lookups with CPython."""

import argparse
import ast
import builtins
from collections import Counter, defaultdict
from dataclasses import dataclass
from functools import lru_cache
from itertools import groupby
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from textwrap import indent
from types import CellType, CodeType, FunctionType

from django_call_sites import COMPILER, REPO, ROOT, RESERVED, path_of, scalar
import django
from django.contrib.admindocs.utils import get_view_name

LEDGER = REPO / "docs/django-definition-sites.md"
BATCH = 64


@dataclass
class Site:
    loc: str
    module: str
    owner: str
    name: str
    kind: str
    source: str
    operands: dict
    example_args: str | None = None


def field_operands(node, role, found):
    path = path_of(node)
    if path:
        if path[0] in vars(builtins) or path[0] in RESERVED or path[0].startswith("__"):
            return False
        return found.setdefault(path, role) == role
    if role == "call":
        return False
    if scalar(node):
        return True
    if isinstance(node, (ast.Tuple, ast.List)):
        return all(field_operands(v, "value", found) for v in node.elts)
    if isinstance(node, ast.Dict):
        return all(
            isinstance(k, ast.Constant) and isinstance(k.value, str) for k in node.keys
        ) and all(field_operands(v, "value", found) for v in node.values)
    if isinstance(node, ast.Call):
        return (
            field_operands(node.func, "call", found)
            and all(field_operands(a, "value", found) for a in node.args)
            and all(
                k.arg and field_operands(k.value, "value", found) for k in node.keywords
            )
        )
    return False


def callable_source(node, kind):
    # Keep the actual parameter list and docstring. A simple return without
    # external dependencies can be retained in full in this isolated module.
    args = node.args
    params = (
        args.posonlyargs
        + args.args
        + args.kwonlyargs
        + [a for a in (args.vararg, args.kwarg) if a]
    )
    if (
        any(a.annotation or a.arg in RESERVED for a in params)
        or node.returns
        or not all(
            scalar(d) for d in args.defaults + [d for d in args.kw_defaults if d]
        )
    ):
        return
    definition = f"def {node.name}({ast.unparse(args)}):\n"
    doc = ast.get_docstring(node, clean=False)
    if doc is not None:
        definition += "    " + repr(doc) + "\n"
    body = node.body[int(doc is not None) :]
    names = {p.arg for p in params}
    if len(body) == 1 and isinstance(body[0], ast.Return):
        value = body[0].value
        if (
            value is None
            or scalar(value)
            or isinstance(value, ast.Name)
            and value.id in names
        ):
            positional = args.posonlyargs + args.args
            if kind == "classmethod":
                positional = positional[1:]
            inputs = [repr(a.arg) for a in positional]
            inputs.extend(f"{a.arg}={a.arg!r}" for a in args.kwonlyargs)
            return definition + "    " + ast.unparse(body[0]), ", ".join(inputs)
    return definition + "    pass", None


def inventory():
    used = set()
    for batch in (
        "type",
        "collection",
        "mapping",
        "constructor",
        "method",
        "super",
        "call",
    ):
        file = REPO / "docs" / f"django-{batch}-sites.md"
        used.update(re.findall(r"^\d+\. `django/([^`]+)`", file.read_text(), re.M))
    fields, callbacks = [], []
    for path in sorted(ROOT.rglob("*.py")):
        rel = path.relative_to(ROOT)
        module = ".".join(("django", *rel.with_suffix("").parts)).removesuffix(
            ".__init__"
        )
        tree = ast.parse(path.read_text())
        for outer in tree.body:
            cls = outer.name if isinstance(outer, ast.ClassDef) else ""
            members = outer.body if cls else [outer]
            for n in members:
                loc = f"{rel}:{n.lineno}:{n.col_offset + 1}"
                if loc in used:
                    continue
                if (
                    cls
                    and isinstance(n, ast.Assign)
                    and len(n.targets) == 1
                    and isinstance(n.targets[0], ast.Name)
                ):
                    field = n.targets[0].id
                    if field.startswith("__") or isinstance(n.value, ast.Constant):
                        continue
                    operands = {}
                    if not field_operands(n.value, "value", operands):
                        continue
                    if any(
                        p[:i] in operands for p in operands for i in range(1, len(p))
                    ):
                        continue
                    fields.append(
                        Site(
                            loc,
                            module,
                            cls,
                            field,
                            "class assignment",
                            ast.unparse(n),
                            operands,
                        )
                    )
                elif isinstance(n, ast.FunctionDef):
                    if (
                        not all(part.isidentifier() for part in module.split("."))
                        or n.name in RESERVED
                        or n.name.startswith("__")
                        and n.name != "__init__"
                    ):
                        continue
                    decorators = [ast.unparse(d) for d in n.decorator_list]
                    if decorators and (
                        not cls or decorators not in (["classmethod"], ["staticmethod"])
                    ):
                        continue
                    kind = (
                        decorators[0] if decorators else "method" if cls else "function"
                    )
                    projection = callable_source(n, kind)
                    if (
                        projection is None
                        or cls
                        and kind != "staticmethod"
                        and not (n.args.posonlyargs or n.args.args)
                    ):
                        continue
                    source, example_args = projection
                    if decorators:
                        source = "@" + decorators[0] + "\n" + source
                    callbacks.append(
                        Site(loc, module, cls, n.name, kind, source, {}, example_args)
                    )
    # Keep one definition per actual module/qualified name. Prefer broad package
    # coverage before taking more definitions from heavily represented modules.
    selected = list(fields)
    grouped = defaultdict(list)
    names = set()
    for s in callbacks:
        key = (s.module, s.owner, s.name)
        if key not in names:
            grouped[s.module].append(s)
            names.add(key)
    for depth in range(max(map(len, grouped.values()))):
        for group in grouped.values():
            if len(group) > depth:
                selected.append(group[depth])
        if len(selected) >= 5000:
            break
    selected = selected[:5000]
    assert len(selected) == len({s.loc for s in selected}) == 5000
    return fields, sorted(
        selected[len(fields) :], key=lambda s: (s.module, s.owner, s.name)
    )


@lru_cache(maxsize=8)
def original_code(file):
    # Compile the unmodified module without executing its imports or app startup.
    suite = compile((ROOT / file).read_bytes(), file, "exec", dont_inherit=True)
    pending = [suite]
    definitions = defaultdict(list)
    while pending:
        code = pending.pop()
        definitions[code.co_qualname].append(code)
        pending.extend(v for v in code.co_consts if isinstance(v, CodeType))
    return definitions


def original_metadata(site):
    file, line, _ = site.loc.rsplit(":", 2)
    qualname = ".".join(filter(None, (site.owner, site.name)))
    code = max(
        (
            code
            for code in original_code(file)[qualname]
            if code.co_firstlineno <= int(line)
        ),
        key=lambda c: c.co_firstlineno,
    )
    closure = tuple(CellType(None) for _ in code.co_freevars) or None
    target = FunctionType(code, {"__name__": site.module}, closure=closure)
    return [
        get_view_name(target),
        repr((target.__name__, target.__module__, target.__qualname__, target.__doc__)),
    ]


def write_module(work, module, package, source):
    path = work
    parts = module.split(".")
    for part in parts if package else parts[:-1]:
        path = path / part
        path.mkdir(exist_ok=True)
        (path / "__init__.py").touch()
    target = path / ("__init__.py" if package else parts[-1] + ".py")
    target.write_text(source)


def render_field(site, idx):
    lines = [
        "class Holder:\n    pass",
        "def observe(*args, **kwargs):\n    return (args, kwargs)",
    ]
    paths = {p[:i] for p in site.operands for i in range(1, len(p) + 1)}
    for i, path in enumerate(sorted(paths, key=lambda p: (len(p), p))):
        role = site.operands.get(path)
        val = (
            "Holder()"
            if role is None
            else "observe"
            if role == "call"
            else repr(f"value-{idx}-{i}")
        )
        lines.append(".".join(path) + " = " + val)
    lines.extend(
        [
            "class FieldFixture:\n" + indent(site.source, "    "),
            f"result = FieldFixture.{site.name}",
        ]
    )
    return "\n".join(lines) + "\n"


def compile_py(compiler, entry, out):
    result = subprocess.run([compiler, entry, out], capture_output=True)
    if result.returncode:
        import json

        raise AssertionError(
            (
                entry,
                json.loads((out / "report.json").read_text())["compilation_errors"][:5],
            )
        )


def verify_old_callbacks(compiler, work, size):
    # Each native invocation starts with a fresh module state. The Rust test
    # driver observes Result so that one failed lookup cannot hide the next.
    entry, out = work / "before.py", work / "old"
    entry.write_text(
        "def probe(index):\n    import registry\n    import helpers\n    return helpers.get_view_name(registry.targets[index])\n"
    )
    compile_py(compiler, entry, out)
    symbol = "__pyr_" + "__main__".encode().hex() + "_probe"
    name = "py_" + symbol.encode().hex()
    with (out / "main.rs").open("a") as f:
        f.write(f"""
#[test]
fn baseline() {{
    for index in 0..{size} {{
        match {name}(&State::new(), Value::Int(index.to_string())) {{
            Err(e) if e == "UnsupportedOperation: reflected calendar attributes only" => (),
            _ => panic!("unexpected baseline result for index {{}}", index),
        }}
    }}
}}
""")
    subprocess.run(
        ["rustc", "--test", out / "main.rs", "-o", work / "baseline"], check=True
    )
    subprocess.run([work / "baseline"], check=True, stdout=subprocess.DEVNULL)


def callbacks_batch(work, sites):
    names = []
    callback_sources = []
    for idx, (module, group) in enumerate(groupby(sites, key=lambda s: s.module)):
        members = list(group)
        definitions = []
        for cls, group in groupby(members, key=lambda s: s.owner):
            items = list(group)
            body = "\n".join(s.source for s in items)
            definitions.append(
                f"class {cls}:\n" + indent(body, "    ") if cls else body
            )
            for site in items:
                names.append(f"mod{idx}." + (cls + "." if cls else "") + site.name)
        write_module(
            work,
            module,
            members[0].loc.split(":")[0].endswith("__init__.py"),
            "\n".join(definitions) + "\n",
        )
        callback_sources.append(f"import {module} as mod{idx}")
    (work / "registry.py").write_text(
        "\n".join(callback_sources) + "\ntargets = (" + ", ".join(names) + ",)\n"
    )
    invoke = []
    for idx, site in enumerate(sites):
        if site.example_args is not None:
            invoke.extend(
                [
                    f"selected = registry.targets[{idx}]",
                    f"print(selected({site.example_args}))",
                ]
            )
    return (
        "import registry\nfrom helpers import get_view_name\n"
        "for cb in registry.targets:\n    print(get_view_name(cb))\n"
        "    print((cb.__name__, cb.__module__, cb.__qualname__, cb.__doc__))\n"
        + "\n".join(invoke)
        + "\n"
    )


def integration_fixture(work):
    oracle = (ROOT / "db/backends/oracle/utils.py").read_text()
    mapper = next(
        n
        for n in ast.parse(oracle).body
        if isinstance(n, ast.ClassDef) and n.name == "BulkInsertMapper"
    )
    (work / "mapper.py").write_text(ast.get_source_segment(oracle, mapper) + "\n")
    middleware = (ROOT / "contrib/admindocs/middleware.py").read_text()
    cls = next(
        n
        for n in ast.parse(middleware).body
        if isinstance(n, ast.ClassDef) and n.name == "XViewMiddleware"
    )
    (work / "xview.py").write_text(
        "from helpers import get_view_name\n"
        "class MiddlewareMixin:\n    pass\n"
        "class ImproperlyConfigured(Exception):\n    pass\n"
        "class Settings:\n    INTERNAL_IPS=['127.0.0.1']\nsettings=Settings()\n"
        "class HttpResponse:\n    def __init__(self):\n        self.headers={}\n"
        + ast.get_source_segment(middleware, cls)
        + "\n"
    )
    (work / "script_mode.py").write_text(
        "if '__main__' == __name__:\n    import missing_script_only_dependency\n"
        "else:\n    mode=__name__\n"
    )
    return r"""
from xview import XViewMiddleware
from mapper import BulkInsertMapper
print(BulkInsertMapper.types)
import script_mode
if __name__ == '__main__':
    print(script_mode.mode)
class User:
    is_staff=False
    is_active=True
class Request:
    def __init__(self):
        self.method="HEAD"
        self.user=User()
        self.META={}
class Page:
    def get(self):
        "Original docs."
        return 42
def callback():
    "Source documentation."
    return 3
request=Request()
middleware=XViewMiddleware()
for ip,staff in (("127.0.0.1",False),("127.0.0.2",True),("127.0.0.2",False)):
    request.META["REMOTE_ADDR"]=ip
    request.user.is_staff=staff
    r=middleware.process_view(request,callback,(),{})
    print(r.headers if r is not None else None)
request.user.is_staff=True
callback.view_class=Page
print(middleware.process_view(request,callback,(),{}).headers)
request.method="GET"
print(middleware.process_view(request,callback,(),{}))
method=Page().get
print((method.__module__,method.__qualname__,method.__doc__,method.__func__(Page())))

callback.__doc__="Custom docs."
callback.__qualname__="renamed"
print((callback.__doc__,callback.__qualname__,callback.__dict__["view_class"].__name__))
def external(self):
    return self.answer()
class Ordered:
    bound=external
    first=["a"]
    second=first
    first=("b",)
    def answer(self):
        return 7
    alias=answer
    captured=answer(None)
Ordered.second.append("c")
print((Ordered.first,Ordered.second,Ordered().alias(),Ordered().bound(),Ordered.captured))
def decode(data):
    return data.decode()
def check(data):
    try:
        result=decode(data)
    except UnicodeDecodeError as exc:
        return (type(exc).__name__,exc.encoding,exc.start,exc.end,exc.reason,exc.object[exc.start:exc.end],str(exc),exc.args)
    else:
        return result
for data in (b"", b"ASCII", b"\xce\xb1", b"abc\xff", b"\xe2\x82", b"p\xe2\x82!", b"\xed\xa0\x80"):
    print(check(data))
def catch_parent(data):
    try:
        text=decode(data)
    except ValueError:
        return 'caught via ValueError'
    return text
print(catch_parent(b"\xff"))
"""


def run(opts):
    assert django.get_version() == "5.2.15"
    fields, callbacks = inventory()
    source = (ROOT / "contrib/admindocs/utils.py").read_text()
    helper = next(
        n
        for n in ast.parse(source).body
        if isinstance(n, ast.FunctionDef) and n.name == "get_view_name"
    )
    ledger = [
        "# 5,000 Django class initializers and callable lookups",
        "",
        "Each class assignment runs with fixture operands. Each callable case runs the original Django admindocs get_view_name() and checks its name, defining module, qualified name, and raw docstring. The callback fixtures retain the original location in the module/class hierarchy, parameter list, supported decorator, and docstring. Callback bodies and package initialization are isolated. Locations use one-based lines and byte columns.",
        "",
    ]
    expected_all = bytearray()
    batch = 0
    for group in (fields, callbacks):
        for start in range(0, len(group), BATCH):
            sites = group[start : start + BATCH]
            with tempfile.TemporaryDirectory() as tmp:
                work = Path(tmp)
                entry, out = work / "entry.py", work / "out"
                (work / "helpers.py").write_text(
                    ast.get_source_segment(source, helper) + "\n"
                )
                if group is fields:
                    lines = []
                    for idx, s in enumerate(sites):
                        module = work / f"field{idx}.py"
                        module.write_text(render_field(s, idx))
                        if opts.baseline:
                            old = subprocess.run(
                                [opts.baseline, module, out], capture_output=True
                            )
                            assert old.returncode == 2, (s.loc, old)
                        lines.extend(
                            [f"import field{idx}", f"print(field{idx}.result)"]
                        )
                    entry.write_text("\n".join(lines) + "\n")
                else:
                    entry.write_text(callbacks_batch(work, sites))
                    if opts.baseline:
                        verify_old_callbacks(opts.baseline, work, len(sites))
                if batch == 0:
                    with entry.open("a") as extra:
                        extra.write(integration_fixture(work))
                expected = subprocess.check_output([sys.executable, entry])
                if group is callbacks:
                    assert expected.decode().splitlines()[: 2 * len(sites)] == [
                        value for site in sites for value in original_metadata(site)
                    ]
                compile_py(COMPILER, entry, out)
                binary = work / "native"
                subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
                actual = subprocess.check_output([binary])
                assert actual == expected, (
                    sites[0].loc,
                    [
                        (a, b)
                        for a, b in zip(actual.splitlines(), expected.splitlines())
                        if a != b
                    ][:2],
                )
                if opts.save:
                    opts.save.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(binary, opts.save / f"batch-{batch:03d}")
                expected_all.extend(expected)
            for s in sites:
                idx = len(ledger) - 3
                qual = ".".join(filter(None, (s.module, s.owner, s.name)))
                detail = f" — `{s.source}`" if group is fields else ""
                ledger.append(f"{idx}. `django/{s.loc}` · {s.kind} · `{qual}`{detail}")
            batch += 1
            print(f"Verified {len(ledger) - 4} / 5000", flush=True)
    if opts.save:
        (opts.save / "expected").write_bytes(expected_all)
    content = "\n".join(ledger) + "\n"
    if opts.ledger:
        opts.ledger.write_text(content)
    else:
        assert LEDGER.read_text() == content
    print(
        sum(s.example_args is not None for s in callbacks),
        "original return bodies invoked",
    )
    print(
        Counter(s.kind for s in fields + callbacks),
        len({s.module for s in fields + callbacks}),
        "modules",
        batch,
        "binaries",
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for option in ("--baseline", "--ledger", "--save"):
        parser.add_argument(option, type=Path)
    run(parser.parse_args())
