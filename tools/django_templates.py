"""Lower reachable nodes from the configured DjangoTemplates engine."""
from dataclasses import dataclass

from django_bound_fields import bound_field_source, form_layout_source

from django.conf import settings
from django.template import TemplateDoesNotExist, context_processors as processors, defaultfilters as filters
from django.template.backends.django import DjangoTemplates
from django.template.base import TextNode, VariableNode
from django.template.defaulttags import LoadNode, AutoEscapeControlNode, CommentNode, FirstOfNode, ForNode, IfNode, URLNode, WithNode
from django.template.loader import get_template, select_template
from django.template.loader_tags import BlockNode, ExtendsNode, IncludeNode
from django.utils.safestring import SafeData
from django.templatetags.static import PrefixNode, StaticNode
from django.http import HttpRequest


class UnsupportedTemplate(ValueError):
    pass


ESCAPE_SOURCE = """def aot_escape(value):
    return str(value).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;").replace("'", "&#x27;")
"""


@dataclass(frozen=True)
class Term:
    code: str
    kind: object
    safe: str = "False"


SCALARS = {"str", "int", "bool", "NoneType", "optional_str", "optional_int", "optional_bool", "scalar"}


class TemplateCompiler:
    def __init__(self, name, using, fields, reverse, namespace):
        try:
            loaded = select_template(name, using=using) if isinstance(name, tuple) else get_template(name, using=using)
        except TemplateDoesNotExist as error:
            raise UnsupportedTemplate(f"template does not exist: {name}") from error
        if type(loaded.backend) is not DjangoTemplates:
            raise UnsupportedTemplate(f"{name}: expected DjangoTemplates")
        self.template = loaded.template
        self.builtins = {s: Term(s, type(v).__name__) for s, v in (("True", True), ("False", False), ("None", None))}
        implicit = {}
        for fn in self.template.engine.template_context_processors:
            if fn is processors.csrf:
                continue
            if fn is processors.request:
                implicit["request"] = Term("request", "request")
            elif fn in (processors.static, processors.media, processors.tz, processors.i18n):
                for k, value in fn(HttpRequest()).items():
                    if type(value) in (str, bool):
                        implicit[k] = Term(repr(value), type(value).__name__)
                    elif k == "LANGUAGES":
                        implicit[k] = Term(repr(tuple((str(code), str(label)) for code, label in value)), ("sequence", "tuple"))
            elif fn is not processors.debug or settings.DEBUG and settings.INTERNAL_IPS:
                raise UnsupportedTemplate(f"unsupported request context processor: {fn.__module__}.{fn.__name__}")
        self.context = {**self.builtins, **implicit, **{k: Term(f"context[{k!r}]", kind) for k, kind in fields.items()}}
        self.helpers = {}
        self.dependencies = {self.template.name}
        self.active = [self.template.origin]
        self.blocks = {}
        self.super_blocks = ()
        self.lines = []
        self.serial = 0
        self.frame = "vars0"
        self.reverse = reverse
        self.namespace = namespace

    def fail(self, node, message):
        raise UnsupportedTemplate(f"{node.origin.name}:{node.token.lineno}: {message}")

    def lookup(self, var, scope, node):
        if not var.lookups:
            if var.translate or type(var.literal) not in (int, str):
                self.fail(node, f"unsupported template literal {var}")
            return Term(repr(var.literal), type(var.literal).__name__)
        name, *tail = var.lookups
        if name == "block":
            self.fail(node, "expected an unfiltered block.super output")
        if name == "csrf_token" and name not in scope:
            self.fail(node, "implicit CSRF tokens require the CSRF context processor")
        term = scope.get(name)
        for key in tail:
            if term is None:
                return None
            if isinstance(term.kind, tuple) and term.kind[0] == "form":
                if key in dict(term.kind[1]):
                    term = Term(term.code, ("boundfield", term.kind[3], term.kind[4], key))
                elif key in {"as_p", "as_ul", "as_div", "as_table", "render"}:
                    term = self.form_layout(term, key, node)
                elif key == "is_bound":
                    term = Term(f"{term.code}.bound", "bool")
                else:
                    self.fail(node, f"unsupported form attribute {key}")
                continue
            if isinstance(term.kind, tuple) and term.kind[0] == "boundfield":
                term = self.field_output(term, key, node)
                continue
            if isinstance(term.kind, tuple) and term.kind[0] == "view":
                fields = dict(term.kind[2])
                if key in fields:
                    term = Term(f"{term.code}[{key!r}]", fields[key])
                    continue
                self.fail(node, f"unsupported TemplateView attribute {key}")
            if term.kind == "request" and key in ("method", "path", "path_info"):
                term = Term(f"{term.code}.{key}", "str")
                continue
            if not isinstance(term.kind, tuple) or term.kind[0] not in {"mapping", "model", "kwargs"}:
                self.fail(node, f"unsupported template lookup {var}")
            fields = dict(term.kind[1])
            if key not in fields:
                # Django tries attribute lookup after dictionary lookup.
                if term.kind[0] == "model" or hasattr(dict, key):
                    self.fail(node, f"unsupported callable template lookup {var}")
                return None
            term = Term(f"{term.code}[{key!r}]", fields[key])
        if term is not None and isinstance(term.kind, tuple) and term.kind[0] == "template_queryset":
            return Term(f"{term.kind[1]}({term.code})", ("sequence", term.kind[2]))
        if term is not None and isinstance(term.kind, tuple) and term.kind[0] == "boundfield":
            return self.field_output(term, "widget", node)
        return term

    def form_layout(self, term, attr, node):
        cls, symbol = term.kind[3:]
        name = f"{symbol}_layout_{attr}"
        def output(key, method):
            field = Term("form", ("boundfield", cls, symbol, key))
            return self.field_output(field, method, node).code
        if name not in self.helpers:
            try:
                self.helpers[name] = form_layout_source(cls, attr, name, output)
            except ValueError as error:
                self.fail(node, str(error))
        return Term(f"{name}({term.code})", "str", "True")

    def field_output(self, term, attr, node):
        _, cls, symbol, field = term.kind
        name = f"{symbol}_bound_{field}_{attr}"
        if name not in self.helpers:
            try:
                self.helpers[name] = bound_field_source(cls, field, attr, name)
            except ValueError as error:
                self.fail(node, str(error))
        return Term(f"{name}({term.code})", "scalar" if attr == "value" else "str",
                    "True" if attr in {"label_tag", "widget", "errors"} else "False")

    def expression(self, expr, scope, node, conditional=False):
        if expr.is_var:
            term = self.lookup(expr.var, scope, node)
        else:
            term = Term(repr(str(expr.var)), "str", str(isinstance(expr.var, SafeData)))
        if term is None:
            invalid = self.template.engine.string_if_invalid
            if not conditional and invalid:
                return Term(repr(invalid % expr.var if "%s" in invalid else invalid), "str")
            term = Term("None", "NoneType") if conditional else Term("''", "str")
        for fn, args in expr.filters:
            if fn in (filters.default, filters.default_if_none) and len(args) == 1:
                lookup, arg = args[0]
                alt = self.lookup(arg, scope, node) if lookup else Term(repr(str(arg)), "str", "True")
                if alt is None or alt.kind not in SCALARS or term.kind not in SCALARS:
                    self.fail(node, f"unsupported default in {expr}")
                keep = f"({term.code} is not None)" if fn is filters.default_if_none else term.code
                term = Term(f"({term.code} if {keep} else {alt.code})", "scalar",
                            f"({term.safe} if {keep} else {alt.safe})")
            elif fn is filters.length and not args:
                if isinstance(term.kind, tuple) and term.kind[0] == "page_range":
                    code = term.code
                elif term.kind in ("str", "optional_str") or isinstance(term.kind, tuple) and term.kind[0] in ("sequence", "mapping"):
                    code = f"len({term.code} or [])"
                elif term.kind in ("NoneType", "int", "bool"):
                    code = "0"
                else:
                    self.fail(node, f"unsupported length operand in {expr}")
                term = Term(code, "int")
            elif fn in (filters.first, filters.last) and not args and (
                    term.kind == "str" or isinstance(term.kind, tuple) and term.kind[0] == "sequence"):
                kind = "str" if term.kind == "str" else term.kind[1]
                if kind not in SCALARS:
                    self.fail(node, f"expected scalar items for {expr}")
                index = 0 if fn is filters.first else -1
                term = Term(f"({term.code}[{index}] if {term.code} else '')", "str" if kind == "str" else "scalar",
                            term.safe if fn.is_safe else "False")
            elif fn is filters.yesno and len(args) <= 1 and (not args or not args[0][0]):
                choices = str(args[0][1]) if args else None
                if choices is None or len(choices.split(",")) >= 2:
                    yes, no, maybe = (filters.yesno(v, choices) for v in (True, False, None))
                    term = Term(f"({maybe!r} if {term.code} is None else {yes!r} if {term.code} else {no!r})", "str")
            elif fn is filters.pluralize and len(args) <= 1 and (not args or not args[0][0]):
                suffix = str(args[0][1]) if args else "s"
                one, many = (filters.pluralize(v, suffix) for v in (1, 2))
                if isinstance(term.kind, tuple) and term.kind[0] in ("mapping", "sequence", "page_range"):
                    count = term.code if term.kind[0] == "page_range" else f"len({term.code})"
                    term = Term(f"({one!r} if {count} == 1 else {many!r})", "str")
                elif term.kind in SCALARS:
                    self.helpers["pluralize"] = """def aot_pluralize(value, one, many):
    try:
        return one if float(value) == 1 else many
    except (ValueError, TypeError):
        return ''"""
                    term = Term(f"aot_pluralize({term.code}, {one!r}, {many!r})", "str")
                else:
                    self.fail(node, f"unsupported pluralize operand in {expr}")
            elif fn in (filters.upper, filters.lower, filters.safe, filters.escape_filter) and not args and term.kind in SCALARS:
                if fn is filters.safe:
                    term = Term(f"str({term.code})", "str", "True")
                elif fn is filters.escape_filter:
                    term = Term(self.display(term, True, node), "str", "True")
                else:
                    method = "upper" if fn is filters.upper else "lower"
                    term = Term(f"str({term.code}).{method}()", "str", term.safe if fn.is_safe else "False")
            else:
                self.fail(node, f"unsupported template filter in {expr}")
        return term

    def display(self, term, autoescape, node):
        if isinstance(term.kind, tuple) and term.kind[0] == "form":
            term = self.form_layout(term, "render", node)
        if term.kind not in SCALARS or (term.kind in {"int", "scalar"} and settings.USE_THOUSAND_SEPARATOR):
            self.fail(node, f"unsupported template display type {term.kind}")
        plain = f"str({term.code})"
        if not autoescape or term.safe == "True":
            return plain
        escaped = f"aot_escape({term.code})"
        return escaped if term.safe == "False" else f"({plain} if {term.safe} else {escaped})"

    def condition(self, cond, scope, node):
        if cond.id == "literal":
            return self.expression(cond.value, scope, node, conditional=True).code
        if cond.id == "not":
            return f"(not {self.condition(cond.first, scope, node)})"
        if cond.id in {"and", "or", "==", "!=", "is", "is not"}:
            left = self.condition(cond.first, scope, node)
            right = self.condition(cond.second, scope, node)
            return f"({left} {cond.id} {right})"
        if cond.id in {"<", ">", "<=", ">=", "in", "not in"}:
            name = {"<": "lt", ">": "gt", "<=": "le", ">=": "ge", "in": "in", "not in": "not_in"}[cond.id]
            helper = f"aot_template_{name}"
            self.helpers[helper] = (f"def {helper}(left, right):\n    try:\n        return left {cond.id} right\n"
                                    "    except (TypeError, ValueError):\n        return False")
            return f"{helper}({self.condition(cond.first, scope, node)}, {self.condition(cond.second, scope, node)})"
        self.fail(node, f"unsupported template conditional {cond.id}")

    def scoped_nodes(self, nodes, scope, autoescape, indent):
        previous = self.frame
        self.serial += 1
        self.frame = f"vars{self.serial}"
        self.lines.append("    " * indent + self.frame + " = {}")
        try:
            self.nodes(nodes, scope.copy(), autoescape, indent)
        finally:
            self.frame = previous

    def assign_tag(self, scope, name, term, prefix, node):
        previous = scope.get(name, Term("''", "str"))
        if previous.kind not in SCALARS:
            self.fail(node, f"cannot rebind non-scalar template variable {name}")
        slot = f"{self.frame}[{name!r}]"
        self.lines.append(f"{prefix}{slot} = ({term.code}, {term.safe})")
        scope[name] = Term(f"({slot}[0] if {name!r} in {self.frame} else {previous.code})", "scalar",
                           f"({slot}[1] if {name!r} in {self.frame} else {previous.safe})")

    def nested_template(self, node, scope, autoescape, indent):
        extends = type(node) is ExtendsNode
        expr = node.parent_name if extends else node.template
        if expr.is_var or expr.filters or not isinstance(expr.var, str):
            self.fail(node, "expected a literal template dependency")
        name = str(expr.var)
        try:
            template, origin = self.template.engine.find_template(name, skip=self.active if extends else None)
        except TemplateDoesNotExist as error:
            self.fail(node, f"template dependency {error} could not be loaded")
        if origin in self.active:
            self.fail(node, f"recursive template dependency {name}")
        self.dependencies.add(name)
        previous_blocks, previous_super = self.blocks, self.super_blocks
        if extends:
            self.blocks = self.blocks.copy()
            for key, block in node.blocks.items():
                self.blocks[key] = (*self.blocks.get(key, ()), block)
        else:
            self.blocks = {}
            extra = {k: self.expression(v, scope, node) for k, v in node.extra_context.items()}
            scope = {**(self.builtins if node.isolated_context else scope), **extra}
        self.super_blocks = ()
        self.active.append(origin)
        try:
            self.scoped_nodes(template.nodelist, scope, autoescape, indent)
        finally:
            self.active.pop()
            self.blocks, self.super_blocks = previous_blocks, previous_super

    def block(self, blocks, scope, autoescape, indent):
        if blocks:
            previous = self.super_blocks
            self.super_blocks = blocks[1:]
            try:
                self.scoped_nodes(blocks[0].nodelist, scope, autoescape, indent)
            finally:
                self.super_blocks = previous

    def nodes(self, nodes, scope, autoescape, indent):
        prefix = "    " * indent
        start = len(self.lines)
        for node in nodes:
            if type(node) is TextNode:
                self.lines.append(f"{prefix}parts.append({node.s!r})")
            elif type(node) is PrefixNode or type(node) is StaticNode:
                if type(node) is PrefixNode:
                    url = node.handle_simple(node.name)
                    term = Term(repr(url), "str")
                else:
                    if node.path.is_var or node.path.filters:
                        self.fail(node, "expected a literal static asset path")
                    url = node.handle_simple(str(node.path.var))
                    term = Term(self.display(Term(repr(url), "str"), autoescape, node), "str", str(autoescape))
                if node.varname:
                    self.assign_tag(scope, node.varname, term, prefix, node)
                else:
                    self.lines.append(f"{prefix}parts.append({term.code})")
            elif type(node) in (CommentNode, LoadNode):
                continue
            elif type(node) is AutoEscapeControlNode:
                self.nodes(node.nodelist, scope, node.setting, indent)
            elif type(node) is VariableNode:
                expr = node.filter_expression
                if getattr(expr.var, "lookups", None) == ("block", "super") and not expr.filters:
                    self.block(self.super_blocks, scope, autoescape, indent)
                    continue
                value = self.display(self.expression(node.filter_expression, scope, node), autoescape, node)
                self.lines.append(f"{prefix}parts.append({value})")
            elif type(node) is FirstOfNode:
                value, safe = "''", "False"
                for expr in reversed(node.vars):
                    term = self.expression(expr, scope, node, conditional=True)
                    value = f"({self.display(term, autoescape, node)} if {term.code} else {value})"
                    safe = f"({term.safe} if {term.code} else {safe})"
                if node.asvar:
                    self.assign_tag(scope, node.asvar, Term(value, "str", "True" if autoescape else safe), prefix, node)
                else:
                    self.lines.append(f"{prefix}parts.append({value})")
            elif type(node) is IfNode:
                for i, (condition, branch) in enumerate(node.conditions_nodelists):
                    statement = "else" if condition is None else (
                        ("if " if i == 0 else "elif ") + self.condition(condition, scope, node))
                    self.lines.append(f"{prefix}{statement}:")
                    self.nodes(branch, scope, autoescape, indent + 1)
            elif type(node) is WithNode:
                local = {k: self.expression(v, scope, node) for k, v in node.extra_context.items()}
                self.scoped_nodes(node.nodelist, {**scope, **local}, autoescape, indent)
            elif type(node) is URLNode:
                if node.view_name.is_var or node.view_name.filters:
                    self.fail(node, "expected a literal URL tag name with direct output")
                args = [self.expression(v, scope, node).code for v in node.args]
                kwargs = {k: self.expression(v, scope, node).code for k, v in node.kwargs.items()}
                try:
                    url = self.reverse.call(str(node.view_name.var), args, kwargs, self.namespace)
                except ValueError as error:
                    self.fail(node, str(error))
                if node.asvar:
                    self.assign_tag(scope, node.asvar, Term(f"({url} or '')", "str"), prefix, node)
                else:
                    value = self.display(Term(f"aot_require_url({url})", "str"), autoescape, node)
                    self.lines.append(f"{prefix}parts.append({value})")
            elif type(node) in (IncludeNode, ExtendsNode):
                self.nested_template(node, scope, autoescape, indent)
            elif type(node) is BlockNode:
                self.block((*self.blocks.get(node.name, ()), node), scope, autoescape, indent)
            elif type(node) is ForNode:
                seq = self.expression(node.sequence, scope, node, conditional=True)
                if len(node.loopvars) != 1 or not isinstance(seq.kind, tuple) or seq.kind[0] not in ("sequence", "page_range"):
                    self.fail(node, "expected a single loop variable and a known sequence")
                self.serial += 1
                values, item, i = (f"loop_{part}_{self.serial}" for part in ("values", "item", "index"))
                length = values if seq.kind[0] == "page_range" else f"len({values})"
                index = f"{length} - 1 - {i}" if node.is_reversed else i
                element = f"{index} + 1" if seq.kind[0] == "page_range" else f"{values}[{index}]"
                self.lines.extend([f"{prefix}{values} = {seq.code}", f"{prefix}if {values}:",
                                   f"{prefix}    for {i} in range({length}):",
                                   f"{prefix}        {item} = {element}"])
                meta = f"loop_meta_{self.serial}"
                parent = scope.get("forloop", Term("{}", ("mapping", ())))
                self.lines.append(f"{prefix}        {meta} = {{'counter': {i}+1, 'counter0': {i}, "
                                  f"'first': {i} == 0, 'last': {i}+1 == {length}, "
                                  f"'revcounter': {length}-{i}, 'revcounter0': {length}-{i}-1, "
                                  f"'parentloop': {parent.code}}}")
                meta_fields = tuple((k, "bool" if k in ("first", "last") else "int")
                                    for k in ("counter", "counter0", "first", "last", "revcounter", "revcounter0")) + (("parentloop", parent.kind),)
                local = {node.loopvars[0]: Term(item, seq.kind[1]), "forloop": Term(meta, ("mapping", meta_fields))}
                self.nodes(node.nodelist_loop, {**scope, **local}, autoescape, indent + 2)
                if node.nodelist_empty:
                    self.lines.append(f"{prefix}else:")
                    self.nodes(node.nodelist_empty, scope, autoescape, indent + 1)
            else:
                self.fail(node, f"unsupported reachable template tag {node.token.contents}")
        if start == len(self.lines):
            self.lines.append(f"{prefix}pass")

    def function(self, function_name):
        self.lines.append("    vars0 = {}")
        self.nodes(self.template.nodelist, self.context, self.template.engine.autoescape, 1)
        return "\n".join([f"def {function_name}(request, context):", "    parts = []", *self.lines, '    return "".join(parts)'])
