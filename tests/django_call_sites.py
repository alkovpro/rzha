"""Differential tests of Django 5.2.15 call sites, signatures and attribute reads."""

import argparse
import ast
import builtins
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from textwrap import dedent, indent

import django

ROOT = Path(django.__file__).parent
REPO = Path(__file__).resolve().parents[1]
COMPILER = REPO / "target/debug/rzha"
LEDGER = REPO / "docs/django-call-sites.md"
RESERVED = {"print", "str", "len", "divmod"}
# These record fields and list.append already had dedicated lowering.
KNOWN = set(
    "year month day hour minute second microsecond fold tzinfo days seconds microseconds major minor micro releaselevel serial args append".split()
)


@dataclass
class Site:
    kind: str
    location: str
    owner: str
    source: str
    node: ast.AST
    leaves: dict


def path_of(node):
    if isinstance(node, ast.Name):
        return (node.id,)
    if isinstance(node, ast.Attribute) and not node.attr.startswith("__"):
        path = path_of(node.value)
        if path:
            return (*path, node.attr)


def scalar(node):
    return isinstance(node, ast.Constant) and isinstance(
        node.value, (int, str, bool, type(None))
    )


def record(node, role, leaves):
    path = path_of(node)
    if path:
        if path[0] in RESERVED or leaves.setdefault(path, role) != role:
            return False
        return True
    if role != "value":
        return False
    if scalar(node):
        return True
    if isinstance(node, (ast.Tuple, ast.List)):
        return all(record(n, "value", leaves) for n in node.elts)
    if isinstance(node, ast.Dict):
        return all(
            isinstance(k, ast.Constant) and isinstance(k.value, str) for k in node.keys
        ) and all(record(v, "value", leaves) for v in node.values)
    return False


def call_inputs(node):
    if not (node.keywords or any(isinstance(a, ast.Starred) for a in node.args)):
        return
    target = path_of(node.func)
    if (
        not target
        or target[0] in vars(builtins)
        or any(n.startswith("__") for n in target)
    ):
        return
    leaves = {target: "callback"}
    for arg in node.args:
        if isinstance(arg, ast.Starred):
            if not record(arg.value, "positional", leaves):
                return
        elif not record(arg, "value", leaves):
            return
    for kw in node.keywords:
        if not record(kw.value, "value" if kw.arg else "keywords", leaves):
            return
    if any(path[:i] in leaves for path in leaves for i in range(1, len(path))):
        return
    return leaves


def signature_ok(fn):
    args = fn.args
    params = (
        args.posonlyargs
        + args.args
        + args.kwonlyargs
        + [a for a in (args.vararg, args.kwarg) if a]
    )
    return (
        (args.kwonlyargs or args.vararg or args.kwarg)
        and all(not a.annotation and a.arg not in RESERVED for a in params)
        and all(scalar(v) for v in args.defaults + list(filter(None, args.kw_defaults)))
    )


def inventory():
    old = set()
    for name in ("type", "collection", "mapping", "constructor", "method", "super"):
        old.update(
            re.findall(
                r"^\d+\. `django/([^`]+)`",
                (REPO / f"docs/django-{name}-sites.md").read_text(),
                re.M,
            )
        )
    candidates = defaultdict(list)
    for file in sorted(ROOT.rglob("*.py")):
        text = file.read_text()
        lines = text.encode().splitlines(keepends=True)
        tree = ast.parse(text)
        parent = {
            id(child): node
            for node in ast.walk(tree)
            for child in ast.iter_child_nodes(node)
        }
        declared = {
            n.attr
            for n in ast.walk(tree)
            if isinstance(n, ast.Attribute) and isinstance(n.ctx, ast.Store)
        }
        declared.update(
            n.name for n in ast.walk(tree) if isinstance(n, ast.FunctionDef)
        )
        for node in ast.walk(tree):
            if not isinstance(node, (ast.Call, ast.Attribute, ast.FunctionDef)):
                continue
            loc = f"{file.relative_to(ROOT)}:{node.lineno}:{node.col_offset + 1}"
            if loc in old:
                continue
            ancestor = node
            owners = []
            fn = None
            while ancestor is not None:
                if isinstance(
                    ancestor, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)
                ):
                    owners.append(ancestor.name)
                    if fn is None and not isinstance(ancestor, ast.ClassDef):
                        fn = ancestor
                ancestor = parent.get(id(ancestor))
            owner = ".".join(reversed(owners)) or "(module)"
            leaves = {}
            if isinstance(node, ast.Call):
                leaves = call_inputs(node)
                if not leaves:
                    continue
                kind = "call"
            elif isinstance(node, ast.FunctionDef):
                if not signature_ok(node):
                    continue
                kind = "signature"
            else:
                path = path_of(node)
                outer = parent.get(id(node))
                if (
                    not fn
                    or not path
                    or not isinstance(node.ctx, ast.Load)
                    or path[0] in RESERVED
                    or any(k.startswith("tm_") or k in KNOWN for k in path[1:])
                    or isinstance(outer, ast.Attribute)
                    or isinstance(outer, ast.Call)
                    and outer.func is node
                ):
                    continue
                if path[0] not in {
                    a.arg
                    for a in fn.args.args + fn.args.posonlyargs + fn.args.kwonlyargs
                }:
                    continue
                if all(k in declared for k in path[1:]):
                    continue
                leaves = {path: "value"}
                kind = "attribute"
            if kind == "signature":
                source = f"def {node.name}({ast.unparse(node.args)})"
            elif node.lineno == node.end_lineno:
                source = lines[node.lineno - 1][
                    node.col_offset : node.end_col_offset
                ].decode()
            else:
                source = (
                    lines[node.lineno - 1][node.col_offset :]
                    + b"".join(lines[node.lineno : node.end_lineno - 1])
                    + lines[node.end_lineno - 1][: node.end_col_offset]
                ).decode()
            candidates[kind].append(Site(kind, loc, owner, source, node, leaves))
    # Spread field reads over the package and favor distinct expressions in each file.
    # Each source coordinate counts once, including calls that start at an attribute.
    chosen = []
    used = old.copy()

    def take(site):
        if site.location not in used:
            chosen.append(site)
            used.add(site.location)

    for kind in ("call", "signature"):
        for s in candidates[kind]:
            take(s)
    by_file = defaultdict(list)
    unique = set()
    for s in candidates["attribute"]:
        file = s.location.split(":")[0]
        if (file, s.source) in unique:
            continue
        unique.add((file, s.source))
        by_file[file].append(s)
    for i in range(max(map(len, by_file.values()))):
        for sites in by_file.values():
            if i < len(sites):
                take(sites[i])
            if len(chosen) == 5000:
                return chosen
    raise AssertionError(f"found {len(chosen)} eligible locations")


def sample(site, idx):
    name = f"site_{idx}"
    if site.kind == "signature":
        args = site.node.args
        pos = [a.arg for a in args.posonlyargs + args.args]
        kwonly = [a.arg for a in args.kwonlyargs]
        captures = [a.arg for a in (args.vararg, args.kwarg) if a]
        names = pos + kwonly + captures
        body = f"def {name}({ast.unparse(args)}):\n    return ({', '.join(names)},)"
        calls = []
        for full in (False, True):
            # Exercise missing defaults, positional-only slots and extra arguments.
            count = len(pos) if full else len(pos) - len(args.defaults)
            inputs = [str(i + 1) for i in range(count)]
            if full and args.vararg:
                inputs += ["'extra'", "42"]
            inputs += [
                f"{k}={k!r}"
                for k, d in zip(kwonly, args.kw_defaults)
                if full or d is None
            ]
            if full and args.kwarg:
                key = "supplied_extra"
                while key in names:
                    key += "_"
                inputs.append(key + "='extra'")
            calls.append(f"print({name}({', '.join(inputs)}))")
        return body, calls
    roots = sorted({p[0] for p in site.leaves})
    body = f"def {name}({', '.join(roots)}):\n    return (" + site.source + "\n    )"
    calls = []
    paths = sorted(
        {p[:i] for p in site.leaves for i in range(1, len(p) + 1)},
        key=lambda p: (len(p), p),
    )
    for variant in range(2):
        bindings = {}
        for i, path in enumerate(paths):
            var = f"input_{i}"
            bindings[path] = var
            role = site.leaves.get(path)
            if role is None:
                value = "Receiver()"
            elif role == "callback":
                value = "observe"
            elif role == "positional":
                value = "()" if not variant else "(3, 'spread')"
            elif role == "keywords":
                key = f"spread_key_{i}"
                while any(k.arg == key for k in site.node.keywords):
                    key += "_"
                value = "{}" if not variant else repr({key: i})
            else:
                value = str(i + idx) if not variant else repr(f"value-{idx}-{i}")
            calls.append(f"{var} = {value}")
            if len(path) > 1:
                calls.append(f"setattr({bindings[path[:-1]]}, {path[-1]!r}, {var})")
        calls.append(f"print({name}({', '.join(bindings[(r,)] for r in roots)}))")
    return body, calls


def dispatch_fixture():
    source = (ROOT / "views/generic/base.py").read_text()
    views = {c.name: c for c in ast.parse(source).body if isinstance(c, ast.ClassDef)}

    def methods(cls, names):
        return "\n".join(
            indent(dedent(ast.get_source_segment(source, m, padded=True)), "    ")
            for m in views[cls].body
            if isinstance(m, ast.FunctionDef) and m.name in names
        )

    return (
        """class Request:
    def __init__(self, method):
        self.method = method
class BaseView:
    def get(self, request, *args, **kwargs):
        return (request.method, args, kwargs)
    def http_method_not_allowed(self, request, *args, **kwargs):
        return 405
"""
        + methods("View", {"setup", "dispatch"})
        + """
class ForwardView(BaseView):
"""
        + methods("RedirectView", {"head", "post", "options", "delete", "put", "patch"})
        + """
for method in ("GET", "HEAD", "POST", "OPTIONS", "DELETE", "PUT", "PATCH", "TRACE", "MISSING"):
    req = Request(method)
    view = ForwardView()
    view.http_method_names = ["get","head","post","options","delete","put","patch","trace"]
    view.setup(req, "slug", page=2)
    print(view.dispatch(view.request, *view.args, **view.kwargs))
plain = BaseView()
plain.http_method_names=["get","head"]
plain.setup(Request("HEAD"))
print(plain.dispatch(plain.request))
"""
    )


def dependency_fixture(work):
    shortcuts = (ROOT / "shortcuts.py").read_text()
    functions = [
        ast.get_source_segment(shortcuts, f)
        for f in ast.parse(shortcuts).body
        if isinstance(f, ast.FunctionDef)
        and f.name in {"_get_queryset", "get_list_or_404"}
    ]
    response = (ROOT / "http/response.py").read_text()
    http404 = next(
        c
        for c in ast.parse(response).body
        if isinstance(c, ast.ClassDef) and c.name == "Http404"
    )
    assert len(functions) == 2
    (work / "lookup.py").write_text(
        "\n".join([ast.get_source_segment(response, http404), *functions])
    )
    (work / "tracker.py").write_text("attempts = []\n")
    (work / "first_use.py").write_text(
        "import tracker\ntracker.attempts.append(1)\nprint('initializing')\n"
        "if len(tracker.attempts)==1:\n    raise ValueError('retry')\nlabel='ready'\n"
    )
    (work / "first_copy.py").write_text("print('loaded copy')\nitems=[]\n")
    (work / "second_copy.py").symlink_to("first_copy.py")
    return """
import builtins
import sys
print(builtins.dict(answer=42))
print(sys.byteorder)
class Query:
    def filter(self, *args, **kwargs):
        return [args, kwargs]
class Lookup:
    def many(self, query, *args, **kwargs):
        import lookup
        return lookup.get_list_or_404(query, *args, **kwargs)
print(Lookup().many(Query(), "active", published=True))

def read_label():
    import first_use as loaded
    return loaded.label
def retry():
    try:
        label = read_label()
    except ValueError:
        label = read_label()
    return label
print("before first use")
print(retry())
import first_use
print(read_label())

def observed(label):
    print(label)
    return label
def bind(a, /, b=1, *, c, **extra):
    return (a, b, c, extra)
def binding_errors():
    try:
        v = bind(*7, c=observed("keyword before rejected spread"))
    except TypeError:
        print("invalid spread")
    try:
        v = bind(1, **{"c": 1}, c=observed("first"), other=observed("second"))
    except TypeError:
        print("duplicate")
    try:
        v = bind(1, 2, b=4, c=5)
    except TypeError:
        print("multiple values")
    try:
        v = bind(1, b=2)
    except TypeError:
        print("missing keyword-only")
binding_errors()
print(bind(1, a=3, c=4))
class Alias:
    def read(self):
        return self.x
a=Alias()
a.x=7
a.alias=a.read
d=a.__dict__
del a
retained=d.pop("alias")
del d
print(retained())
holder=Alias()
setattr(holder, "append", observed)
setattr(holder, "get", observed)
print(holder.append("append field"))
print(holder.get("get field"))
def copies():
    import first_copy as unit
    unit.items.append(1)
    import second_copy as unit
    return unit.items
print(copies())
"""


def run(opts):
    assert django.get_version() == "5.2.15"
    sites = inventory()
    ledger = [
        "# 5,000 Django call, signature, and attribute sites",
        "",
        "Django 5.2.15 source locations use one-based lines and byte columns. Call and field fixtures retain the expression and supply its operands. Signature fixtures exercise the original parameter list with a body that returns the bound values. Each site runs twice against CPython.",
        "",
    ]
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        entry, out, binary = work / "entry.py", work / "out", work / "native"
        expected_all = bytearray()
        for start in range(0, len(sites), 64):
            program = [
                "class Receiver:\n    pass",
                "def observe(*args, **kwargs):\n    return (args, kwargs)",
            ]
            if not start:
                program.extend([dispatch_fixture(), dependency_fixture(work)])
            for idx, site in enumerate(sites[start : start + 64], start + 1):
                body, calls = sample(site, idx)
                if opts.baseline:
                    entry.write_text(body + "\n")
                    old = subprocess.run(
                        [opts.baseline, entry, out], capture_output=True
                    )
                    assert old.returncode == 2, (idx, site, old)
                program.extend([body, *calls])
                ledger.append(
                    f"{idx}. `django/{site.location}` · {site.kind} · `{site.owner}` — `{' '.join(site.source.split())}`"
                )
            entry.write_text("\n".join(program) + "\n")
            expected = subprocess.check_output([sys.executable, entry])
            command = [COMPILER, entry, out]
            if not start:
                command.extend(["--python", sys.executable])
            result = subprocess.run(command, capture_output=True)
            if result.returncode:
                import json

                raise AssertionError(
                    (
                        start,
                        json.loads((out / "report.json").read_text())[
                            "compilation_errors"
                        ][:5],
                    )
                )
            subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
            result = subprocess.run([binary], capture_output=True)
            assert result.returncode == 0, (
                start,
                result.stderr,
                len(result.stdout.splitlines()),
            )
            assert result.stdout == expected, (
                start,
                [
                    (x, y)
                    for x, y in zip(result.stdout.splitlines(), expected.splitlines())
                    if x != y
                ][:3],
            )
            expected_all.extend(expected)
            if opts.save:
                opts.save.mkdir(exist_ok=True, parents=True)
                shutil.copy2(binary, opts.save / f"batch-{start:04}")
            print(f"Verified {min(start + 64, len(sites))} / {len(sites)}", flush=True)
        if opts.save:
            (opts.save / "expected").write_bytes(expected_all)
    report = "\n".join(ledger) + "\n"
    if opts.ledger:
        opts.ledger.write_text(report)
    else:
        assert report == LEDGER.read_text()
    print(
        Counter(s.kind for s in sites),
        len({s.location.split(":")[0] for s in sites}),
        "files",
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for flag in ("--baseline", "--save", "--ledger"):
        parser.add_argument(flag, type=Path)
    run(parser.parse_args())
