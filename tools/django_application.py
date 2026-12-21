"""Build a native HTTP application from a configured Django WSGI project."""
import argparse
import codecs
import ast
import builtins
import inspect
import functools
from types import ModuleType
import json
import os
from importlib import import_module
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import textwrap

from django import get_version
from django.conf import settings
from django.db import models, transaction
from django.core.handlers.wsgi import WSGIHandler
from django import forms, http
from django.http import HttpResponse, JsonResponse
from django.http.response import HttpResponseBase, MAX_URL_REDIRECT_LENGTH
from django.http.multipartparser import MAX_TOTAL_HEADER_SIZE
from django.shortcuts import redirect, render
from django.template.response import TemplateResponse
from django.urls import URLPattern, URLResolver, get_resolver, reverse
from django.urls.converters import DEFAULT_CONVERTERS
from django.urls.resolvers import RegexPattern, RoutePattern
from django.utils.encoding import iri_to_uri
from django.views import View
from django.views.generic import CreateView, DeleteView, DetailView, FormView, ListView, RedirectView, TemplateView, UpdateView
from django.views.decorators.cache import cache_control
from django.views.decorators.vary import vary_on_headers
from django.views.decorators.common import no_append_slash
from django.views.decorators.http import etag, require_GET
from django_templates import ESCAPE_SOURCE, TemplateCompiler, UnsupportedTemplate
from django_reverse import ReverseCompiler
from django_urlpatterns import bound_call, numbered_pattern, required_groups
from django_static import AssetCompiler, date_source, serve as static_serve
from django_headers import cache_header_source, check_name
from django_cookies import cookie_call, cookie_source
from django_charsets import write_charsets, write_filename_tables
from django_middleware import middleware_dispatch, header_defaults, request_helpers, write_header_defaults
from django_pagination import compile_page
from django_orm import QueryCompiler, UnsupportedQuery, check_apps
from django_model_methods import construct_model, instance_call, set_attribute, SET_FIELD
from django_syncdb import c_string, write_syncdb_plan
from django_transactions import transaction_source
from django_forms import compile_form, UnsupportedForm

ROOT = Path(__file__).resolve().parents[1]
JSON_SCALARS = {"float", "str", "int", "bool", "NoneType"}
JSON_TYPES = JSON_SCALARS | {"uuid", "json", "json_dict", "json_list", "dict", "list", "str_list", "tuple", "optional_str", "optional_int", "optional_bool"}
METHOD_WRAPPER = require_GET(lambda request: None).__code__
NO_SLASH_WRAPPER = no_append_slash(lambda request: None).__code__
ATOMIC_WRAPPER = transaction.atomic(lambda: None).__code__
ETAG_WRAPPER = etag(lambda request: None)(lambda request: None).__code__
VARY_WRAPPER = vary_on_headers("Accept")(lambda request: None).__code__
CACHE_WRAPPER = cache_control(public=True)(lambda request: None).__code__
EDIT_VIEWS = (CreateView, UpdateView, DeleteView, FormView)
CLASS_VIEW_WRAPPER = View.as_view().__code__
RESPONSE_CLASSES = (HttpResponse, JsonResponse, http.HttpResponseBadRequest, http.HttpResponseForbidden,
                    http.HttpResponseNotFound, http.HttpResponseGone, http.HttpResponseServerError,
                    http.HttpResponseNotAllowed, http.HttpResponseNotModified,
                    http.HttpResponseRedirect, http.HttpResponsePermanentRedirect)


QUERY_SOURCE = """
class AotHttp404(Exception):
    pass

class AotBadRequest(Exception):
    pass

class AotUnsupportedMedia(Exception):
    pass

def aot_checked(values):
    if values is None:
        raise AotBadRequest()
    if values is False:
        raise AotUnsupportedMedia()
    return values

def aot_get(values, key, default):
    if key in values:
        return values[key][-1]
    return default

def aot_getlist(values, key, default):
    if key in values:
        return list(values[key])
    return [] if default is None else default

def aot_query_items(values):
    return [(key, group[-1]) for key, group in values.items()]

def aot_query_values(values):
    return [group[-1] for group in values.values()]

def aot_last_values(values):
    return {key: group[-1] for key, group in values.items()}

def aot_header_name(key):
    return key.replace("_", "-").lower()
"""


class Unsupported(ValueError):
    pass


def source_function(fn):
    return ast.parse(textwrap.dedent(inspect.getsource(fn))).body[0]


def literal(value):
    return ast.parse(repr(value), mode="eval").body


def literal_option(expr, name):
    try:
        return ast.literal_eval(expr)
    except (ValueError, TypeError) as error:
        raise Unsupported(f"{name} must be a literal") from error


def json_kind(kind):
    if isinstance(kind, tuple) and kind[0] == "record_tuple" and all(json_kind(item) in JSON_TYPES for item in kind[1]):
        return "tuple"
    if kind == "string_map":
        return "dict"
    if isinstance(kind, tuple) and kind[0] == "rows" and not (isinstance(kind[1], tuple) and kind[1][0] == "model"):
        return "list"
    if isinstance(kind, tuple) and kind[0] in {"kwargs", "cleaned", "mapping"} and all(t in JSON_TYPES for _, t in kind[1]):
        return "dict"
    return kind


def response_fields(prototype):
    headers = tuple((key.encode("ascii"), value.encode("latin-1")) for key, value in prototype.items())
    reason = prototype.reason_phrase.encode("latin-1")
    if any(b in reason for b in (b"\r", b"\n", b"\0")):
        raise Unsupported("invalid HTTP reason phrase")
    for key, value in headers:
        if not re.fullmatch(rb"[!#$%&'*+.^_`|~0-9A-Za-z-]+", key) or b"\0" in value:
            raise Unsupported("invalid response header")
        if key.lower() in (b"transfer-encoding", b"content-length", b"connection"):
            raise Unsupported("HTTP framing headers are owned by the server")
    return prototype.status_code, reason, headers


class ViewSource:
    """Specialize direct Python calls using the types provided by the URL dispatcher."""
    def __init__(self, project):
        self.project = project
        self.functions = {}
        self.definitions = []
        self.responses = {}
        self.origins = []
        self.integer_helper = False
        self.uses_json = False
        self.reads_cookies = False
        self.writes_cookies = False
        self.mutable_headers = False
        self.cache_decorators = set()
        self.uses_atomic = False
        self.writes_model_fields = False
        self.request_fields = set()
        self.accept_offers = []
        self.unwrapped = set()
        self.templates = {}
        self.template_helpers = set()
        self.template_names = set()
        self.reverse = ReverseCompiler()
        self.namespace = ""
        self.forms = {}
        self.orm = QueryCompiler()
        self.assets = AssetCompiler(project)
        self.common = "django.middleware.common.CommonMiddleware" in settings.MIDDLEWARE
        if self.common or ("django.middleware.security.SecurityMiddleware" in settings.MIDDLEWARE and
                           (settings.SECURE_SSL_REDIRECT or settings.SECURE_HSTS_SECONDS and settings.SECURE_PROXY_SSL_HEADER)):
            self.request_fields.update(("headers", "raw_query", "server_host"))

    def ensure_form(self, cls):
        if cls not in self.forms:
            symbol = f"AotForm{len(self.forms)}"
            try:
                code, fields, model_type, uses_int = compile_form(cls, symbol, self.orm)
            except UnsupportedForm as error:
                raise Unsupported(str(error)) from error
            if uses_int:
                self.integer(literal(""))
            self.definitions.extend(code)
            self.forms[cls] = symbol, ("form", tuple(fields.items()), model_type, cls, symbol)
        return self.forms[cls]

    def integer(self, expr):
        if not self.integer_helper:
            limit = sys.get_int_max_str_digits()
            lines = ["def aot_as_int(text):"]
            if limit:
                lines.extend([f"    if len(text) > {limit}:", '        digits = text.strip().replace("_", "")',
                              '        if digits[:1] in ("+", "-"):', "            digits = digits[1:]",
                              f"        if len(digits) > {limit}:", '            raise ValueError("integer digit limit exceeded")'])
            lines.append("    return int(text)")
            self.definitions.append("\n".join(lines))
            self.integer_helper = True
        return ast.Call(ast.Name("aot_as_int", ast.Load()), [expr], [])

    def json_data(self, args, keywords, convert):
        try:
            bound = inspect.signature(JsonResponse).bind(*args, **keywords).arguments
        except TypeError as error:
            raise Unsupported(f"invalid JsonResponse call: {error}") from error
        body, kind = convert(bound["data"])
        if kind == "query":
            body, kind = ast.Call(ast.Name("aot_last_values", ast.Load()), [body], []), "dict"
        kind = json_kind(kind)
        safe = bound.get("safe", ast.Constant(True))
        if not isinstance(safe, ast.Constant) or type(safe.value) is not bool:
            raise Unsupported("JsonResponse safe must be a literal bool")
        if safe.value and kind == "json":
            body = ast.Call(ast.Name("aot_json_object", ast.Load()), [body], [])
        elif safe.value and kind not in ("dict", "json_dict"):
            raise Unsupported("JsonResponse requires a dict or safe=False")
        if kind not in JSON_TYPES:
            raise Unsupported(f"unsupported JsonResponse data type: {kind}")
        if "encoder" in bound:
            raise Unsupported("custom JsonResponse encoders are unsupported")
        params = literal_option(bound["json_dumps_params"], "json_dumps_params") if "json_dumps_params" in bound else {}
        if params is None:
            params = {}
        if type(params) is not dict or set(params) - {"indent", "separators", "sort_keys", "ensure_ascii", "allow_nan", "skipkeys"}:
            raise Unsupported("unsupported json_dumps_params option")
        self.uses_json = True
        encoded = ast.Call(ast.Name("aot_json_dumps", ast.Load()), [body], [ast.keyword(k, literal(v)) for k, v in params.items()] + [ast.keyword("default", ast.Name("aot_json_default", ast.Load()))])
        return encoded, bound.get("kwargs", {})

    def render(self, target, call, convert):
        if any(kw.arg is None for kw in call.keywords):
            raise Unsupported("render keyword unpacking is unsupported")
        try:
            args = inspect.signature(target).bind(*call.args, **{kw.arg: kw.value for kw in call.keywords}).arguments
        except TypeError as error:
            raise Unsupported(f"invalid render call: {error}") from error
        request, request_type = convert(args["request"])
        if request_type != "request":
            raise Unsupported("render requires the current request")
        name = literal_option(args["template" if target is TemplateResponse else "template_name"], "template name")
        if isinstance(name, list):
            name = tuple(name)
        using = literal_option(args["using"], "template backend") if "using" in args else None
        context = args.get("context", literal(None))
        if isinstance(context, ast.Constant) and context.value is None:
            context = ast.Dict([], [])
        if not (isinstance(name, str) or isinstance(name, tuple) and all(isinstance(n, str) for n in name)) or not isinstance(context, ast.Dict):
            raise Unsupported("render requires a literal template name and a statically keyed context")
        def template_value(value):
            if isinstance(value, ast.Dict):
                shape = {}
                for i, key in enumerate(value.keys):
                    if not isinstance(key, ast.Constant) or type(key.value) is not str:
                        raise Unsupported("render requires literal string context keys")
                    value.values[i], shape[key.value] = template_value(value.values[i])
                return value, ("mapping", tuple(shape.items()))
            if isinstance(value, (ast.List, ast.Tuple)):
                items = [template_value(item) for item in value.elts]
                value.elts = [expr for expr, _ in items]
                types = {kind for _, kind in items}
                return value, ("sequence", types.pop() if len(types) == 1 else "scalar" if types <= JSON_SCALARS else "unknown")
            expr, kind = convert(value)
            if isinstance(kind, tuple) and kind[0] == "rows":
                return expr, ("sequence", kind[1])
            if isinstance(kind, tuple) and kind[0] == "queryset":
                symbol, rows = self.orm.materializer(kind[1], convert)
                return expr, ("template_queryset", symbol, rows[1])
            return expr, ("sequence", "str") if kind == "str_list" else kind

        fields = {}
        for i, key in enumerate(context.keys):
            if not isinstance(key, ast.Constant) or type(key.value) is not str:
                raise Unsupported("render requires literal string context keys")
            context.values[i], fields[key.value] = template_value(context.values[i])
        options = [ast.keyword(k, args[k]) for k in ("content_type", "status", "headers", "charset") if k in args]
        return self.template_reply(name, using, request, context, fields, options)

    def template_reply(self, name, using, request, context, fields, options):
        signature = name, using, tuple(fields.items()), self.namespace
        if signature not in self.templates:
            if not self.templates:
                self.definitions.append(ESCAPE_SOURCE)
            function = f"aot_template_{len(self.templates)}"
            try:
                compiler = TemplateCompiler(name, using, fields, self.reverse, self.namespace)
                source = compiler.function(function)
                for helper, definition in compiler.helpers.items():
                    if helper not in self.template_helpers:
                        self.definitions.append(definition)
                        self.template_helpers.add(helper)
                self.definitions.append(source)
                self.template_names.update(compiler.dependencies)
            except UnsupportedTemplate as error:
                raise Unsupported(str(error)) from error
            self.templates[signature] = function
        content = ast.Call(ast.Name(self.templates[signature], ast.Load()), [request, context], [])
        reply = ast.Call(ast.Name("HttpResponse", ast.Load()), [content], options)
        return self.reply(HttpResponse, reply, lambda expr: (expr, "str"))

    def redirect(self, node, convert):
        if any(kw.arg is None for kw in node.keywords):
            raise Unsupported("redirect keyword unpacking is unsupported")
        try:
            args = inspect.signature(redirect).bind(*node.args, **{kw.arg: kw.value for kw in node.keywords}).arguments
        except TypeError as error:
            raise Unsupported(f"invalid redirect call: {error}") from error
        target = literal_option(args["to"], "redirect destination")
        if not isinstance(target, str):
            raise Unsupported("redirect requires a literal URL or view name")
        options = {k: literal_option(args[k], k) for k in ("permanent", "preserve_request") if k in args}
        if not args.get("args") and not args.get("kwargs"):
            response = redirect(target, **options)
            return literal((*response_fields(response), response.content)), "response"
        route_args = [ast.unparse(convert(arg)[0]) for arg in args.get("args", ())]
        route_kwargs = {k: ast.unparse(convert(v)[0]) for k, v in args.get("kwargs", {}).items()}
        url = self.reverse.call(target, route_args, route_kwargs)
        return self.redirect_response(f"aot_require_url({url})", redirect("/", **options)), "response"

    def redirect_response(self, url, proto, check_length=True):
        status, reason, headers = response_fields(proto)
        name = f"aot_redirect_{status}" if check_length else f"aot_redirect_encoded_{status}"
        if name not in self.responses:
            self.responses[name] = name
            values = ", ".join(f"({k!r}, " + ("url.encode('ascii')" if k == b"Location" else repr(v)) + ")"
                               for k, v in headers)
            guard = (f"    if len(url) > {MAX_URL_REDIRECT_LENGTH}:\n"
                     "        return (400, b'Bad Request', ((b'Content-Type', b'text/plain'),), b'Bad Request')\n") if check_length else ""
            self.definitions.append(f"def {name}(url):\n{guard}    return ({status}, {reason!r}, ({values},), b'')")
        return ast.parse(f"{name}({url})", mode="eval").body

    def reply(self, response_class, call, convert):
        keywords = {}
        for kw in call.keywords:
            if kw.arg is None:
                raise Unsupported("response keyword unpacking is unsupported")
            keywords[kw.arg] = kw.value
        if response_class is JsonResponse:
            body, keywords = self.json_data(call.args, keywords, convert)
            kind = "str"
            options = {k: literal_option(v, k) for k, v in keywords.items()}
            prototype = JsonResponse({}, **options)
        else:
            # Bind each constructor layer so positional arguments and inherited
            # keyword arguments have the same meaning as in the pinned Django.
            prefix = []
            args = call.args
            try:
                if response_class.__init__ is not HttpResponse.__init__:
                    bound = inspect.signature(response_class).bind(*args, **keywords).arguments
                    args, keywords = bound.pop("args", ()), bound.pop("kwargs", {})
                    prefix = [literal_option(v, k) for k, v in bound.items()]
                    if response_class in (http.HttpResponseRedirect, http.HttpResponsePermanentRedirect) and len(prefix) == 1:
                        prefix.append(False)
                bound = inspect.signature(HttpResponse).bind(*args, **keywords).arguments
                body_expr = bound.get("content", literal(b""))
                options = inspect.signature(HttpResponseBase.__init__).bind(
                    None, *bound.get("args", ()), **bound.get("kwargs", {})).arguments
            except TypeError as error:
                raise Unsupported(f"invalid {response_class.__name__} call: {error}") from error
            body, kind = convert(body_expr)
            if response_class is http.HttpResponseNotModified and not (
                isinstance(body_expr, ast.Constant) and not body_expr.value
            ):
                raise Unsupported("HttpResponseNotModified requires empty literal content")
            if response_class is http.HttpResponseNotModified:
                body, kind = literal(b""), "bytes"
            if kind in {"bool", "int", "NoneType"}:
                body, kind = ast.Call(ast.Name("str", ast.Load()), [body], []), "str"
            if kind not in ("str", "bytes"):
                raise Unsupported("response body must be a proven str or bytes")
            options.pop("self")
            prototype = response_class(*prefix, content=b"", **{k: literal_option(v, k) for k, v in options.items()})
        _, reason, headers = response_fields(prototype)
        if kind == "str" and codecs.lookup(prototype.charset).name not in {"utf-8", "iso8859-1", "ascii"}:
            raise Unsupported(f"unsupported response encoding: {prototype.charset}")
        signature = prototype.status_code, reason, headers, prototype.charset, kind, response_class
        if signature not in self.responses:
            name = f"aot_response_{len(self.responses)}"
            self.responses[signature] = name
            # Select the actual return expression from Django's make_bytes for
            # the proven scalar type. Bind the response's build-time charset.
            encoder = source_function(HttpResponseBase.make_bytes)
            branches = [n for n in encoder.body if isinstance(n, ast.If)]
            target = next((n for n in branches if isinstance(n.test, ast.Call)
                           and isinstance(n.test.func, ast.Name) and n.test.func.id == "isinstance"
                           and any(isinstance(t, ast.Name) and t.id == kind for t in ast.walk(n.test.args[1]))), None)
            if target is None or len(target.body) != 1 or not isinstance(target.body[0], ast.Return):
                raise Unsupported("unrecognized Django make_bytes implementation")
            class BindCharset(ast.NodeTransformer):
                def visit_Attribute(self, node):
                    if isinstance(node.value, ast.Name) and node.value.id == "self" and node.attr == "charset":
                        return literal(codecs.lookup(prototype.charset).name)
                    return self.generic_visit(node)
            enc = ast.unparse(BindCharset().visit(target.body[0].value))
            self.definitions.append(f"def {name}(value):\n    return ({prototype.status_code}, {reason!r}, {headers!r}, {enc})")
        return ast.Call(ast.Name(self.responses[signature], ast.Load()), [body], []), "response"

    def view(self, fn, request, kwargs, positional=()):
        if fn is static_serve:
            if positional:
                raise Unsupported("static view requires a named path")
            self.request_fields.update(("headers", "local_assets"))
            return self.assets.call(request, kwargs)
        wrappers = []
        wrapped = False
        while inspect.isfunction(fn) and fn.__code__ in (METHOD_WRAPPER, NO_SLASH_WRAPPER, VARY_WRAPPER, CACHE_WRAPPER, ETAG_WRAPPER, ATOMIC_WRAPPER):
            wrapped = True
            if fn.__code__ is NO_SLASH_WRAPPER:
                fn = inspect.getclosurevars(fn).nonlocals["view_func"]
                continue
            closure = inspect.getclosurevars(fn).nonlocals
            if fn.__code__ is ATOMIC_WRAPPER:
                config = closure.get("self")
                if type(config) is not transaction.Atomic or config.using not in (None, "default"):
                    raise Unsupported("expected default database transaction.atomic")
                wrappers.append(("atomic", (config.savepoint, config.durable)))
                self.uses_atomic = True
                fn = closure["func"]
                continue
            if fn.__code__ is ETAG_WRAPPER:
                callbacks = inspect.getclosurevars(closure["_pre_process_request"]).nonlocals
                if callbacks["last_modified_func"] is not None or not inspect.isfunction(callbacks["etag_func"]):
                    raise Unsupported("conditional views require a project ETag function")
                tag, tag_type = self.call(callbacks["etag_func"], [(request, "request"), *positional], kwargs)
                if tag_type not in ("str", "optional_str", "NoneType"):
                    raise Unsupported("ETag function must return text or None")
                wrappers.append(("etag", tag))
                self.cache_decorators.add("etag")
                self.request_fields.add("headers")
                self.mutable_headers = True
                fn = closure["func"]
                continue
            if fn.__code__ is VARY_WRAPPER:
                headers = tuple(check_name(h, False) if h != "*" else h for h in closure["headers"])
                wrappers.append(("vary", headers))
                self.cache_decorators.add("vary")
                fn = closure["func"]
                continue
            if fn.__code__ is CACHE_WRAPPER:
                options = closure["kwargs"]
                if not all(type(v) in (bool, int, str) for v in options.values()):
                    raise Unsupported("cache_control requires scalar directives")
                wrappers.append(("cache", options))
                self.cache_decorators.add("cache")
                fn = closure["viewfunc"]
                continue
            methods = closure["request_method_list"]
            if type(methods) not in (list, tuple) or any(type(m) is not str for m in methods):
                raise Unsupported("require_http_methods requires a fixed sequence of method names")
            wrappers.append(("methods", tuple(methods)))
            fn = closure["func"]
        if wrapped:
            self.unwrapped.add(fn)
        if inspect.isfunction(fn) and fn.__code__ is CLASS_VIEW_WRAPPER:
            closure = inspect.getclosurevars(fn).nonlocals
            call, kind = self.class_view(closure["cls"], closure["initkwargs"], request, kwargs, positional)
        else:
            call, kind = self.call(fn, [(request, "request"), *positional], kwargs)
        if kind == "response_object":
            call = ast.Call(ast.Attribute(call, "finish", ast.Load()), [], [])
            kind = "response"
        for wrapper, options in reversed(wrappers):
            if wrapper == "atomic":
                name = f"aot_atomic_view_{len(self.definitions)}"
                names = [request.id, *dict.fromkeys(v.id for v, _ in (*positional, *kwargs.values()) if isinstance(v, ast.Name))]
                self.definitions.append(f"def {name}({', '.join(names)}):\n    return {ast.unparse(call)}")
                call = ast.Call(ast.Name("aot_atomic_call", ast.Load()), [ast.Name(name, ast.Load()),
                    ast.Tuple([ast.Name(n, ast.Load()) for n in names], ast.Load()), *map(literal, options)], [])
                continue
            if wrapper == "etag":
                name = f"aot_conditional_{len(self.definitions)}"
                locals_ = [request.id, *dict.fromkeys(expr.id for expr, _ in (*positional, *kwargs.values()) if isinstance(expr, ast.Name))]
                failed = http.HttpResponse(status=412)
                unchanged = http.HttpResponseNotModified()
                self.definitions.append(f"def {name}({', '.join(locals_)}):\n"
                    f"    tag = aot_quote_etag({ast.unparse(options)})\n"
                    "    status = aot_etag_status(request, tag)\n"
                    f"    if status == 412:\n        result = {(*response_fields(failed), failed.content)!r}\n"
                    f"    elif status == 304:\n        result = {(*response_fields(unchanged), unchanged.content)!r}\n"
                    f"    else:\n        result = {ast.unparse(call)}\n"
                    "    return aot_attach_etag(request, result, tag)")
                call = ast.Call(ast.Name(name, ast.Load()), [ast.Name(n, ast.Load()) for n in locals_], [])
                continue
            if wrapper in {"cache", "vary"}:
                call = ast.Call(ast.Name("aot_" + wrapper, ast.Load()), [call, literal(options)], [])
                continue
            methods = options
            refused = http.HttpResponseNotAllowed(methods)
            allowed = ast.Compare(ast.Attribute(request, "method", ast.Load()), [ast.In()], [literal(methods)])
            call = ast.IfExp(allowed, call, literal((*response_fields(refused), refused.content)))
        return call, kind

    def class_view(self, cls, init, request, kwargs, positional):
        generic = next((base for base in (*EDIT_VIEWS, DetailView, ListView, RedirectView, TemplateView) if issubclass(cls, base)), View)
        framework_bases = generic.__mro__
        if type(cls) is not type or cls.view_is_async or any(
            not issubclass(base, View) for base in cls.__mro__ if base not in framework_bases
        ):
            raise Unsupported(f"unsupported class-based view hierarchy: {cls.__qualname__}")
        lifecycle = ("__new__", "__init__", "__getattribute__", "__setattr__", "setup", "dispatch",
                     "http_method_not_allowed", "_allowed_methods", "view_is_async")
        if hasattr(cls, "__getattr__") or any(inspect.getattr_static(cls, k) is not inspect.getattr_static(View, k)
                                              or k in init for k in lifecycle):
            raise Unsupported(f"custom View lifecycle in {cls.__qualname__}")
        if not isinstance(cls.http_method_names, (list, tuple)) or "http_method_names" in init:
            raise Unsupported("expected fixed View.http_method_names")
        capture_type = ("kwargs", tuple((k, t) for k, (_, t) in kwargs.items()))
        fields = {"request": (request, "request"), "args": (ast.Tuple([v for v, _ in positional], ast.Load()), "tuple"), "kwargs": (
            ast.Dict([literal(k) for k in kwargs], [v for v, _ in kwargs.values()]), capture_type)}
        for name, value in init.items():
            if name not in fields:
                if ((generic is not View and name == "extra_context")
                        or (generic in (DetailView, ListView) and name in {"model", "ordering"})
                        or (generic in EDIT_VIEWS and name in {"form_class", "model", "fields", "initial"})):
                    continue
                fields[name] = scalar(value, f"{cls.__qualname__}.as_view({name}=...)")
        state = ast.Dict([literal(k) for k in fields], [v for v, _ in fields.values()])
        state_type = ("view", cls, tuple((k, t) for k, (_, t) in fields.items()))
        handlers = []
        for method in cls.http_method_names:
            if type(method) is not str or method not in View.http_method_names:
                raise Unsupported(f"unsupported View HTTP method: {method!r}")
            name = "get" if method == "head" and not hasattr(cls, "head") else method
            handler = inspect.getattr_static(cls, name, None)
            if handler is not None:
                if not inspect.isfunction(handler):
                    raise Unsupported(f"unsupported handler {cls.__qualname__}.{name}")
                handlers.append((method.upper(), handler))
        allowed = [method for method, _ in handlers]
        refused = http.HttpResponseNotAllowed(allowed)
        dispatch = literal((*response_fields(refused), refused.content))
        model_pages = {}
        redirect_call = None
        for method, fn in reversed(handlers):
            if fn is View.options:
                response = HttpResponse(headers={"Allow": ", ".join(allowed)})
                status, reason, headers = response_fields(response)
                call = literal((status, reason, (*headers, (b"Content-Length", b"0")), b""))
            elif generic is RedirectView and fn in (RedirectView.get, RedirectView.post, RedirectView.head,
                    RedirectView.put, RedirectView.patch, RedirectView.delete, RedirectView.options):
                if redirect_call is None:
                    redirect_call = self.redirect_view(cls, init, kwargs, positional)
                call = redirect_call
            elif generic in EDIT_VIEWS and fn is getattr(generic, method.lower() if method != "HEAD" else "get", None):
                if generic not in model_pages:
                    model_pages[generic] = self.form_page(cls, generic, init, kwargs, request, state, state_type)
                call = model_pages[generic]
            elif fn in (DetailView.get, ListView.get):
                if fn not in model_pages:
                    model_pages[fn] = self.model_page(cls, generic, init, kwargs, request, state, state_type)
                call = model_pages[fn]
            elif fn is TemplateView.get:
                for hook in ("get_context_data", "get_template_names", "render_to_response", "response_class"):
                    if hook in init or inspect.getattr_static(cls, hook) is not inspect.getattr_static(TemplateView, hook):
                        raise Unsupported(f"custom TemplateView hook: {cls.__qualname__}.{hook}")
                name = init.get("template_name", cls.template_name)
                if not isinstance(name, str):
                    raise Unsupported("TemplateView requires a literal template name")
                values = dict(kwargs)
                values.setdefault("view", (state, state_type))
                extra_context = init.get("extra_context", cls.extra_context)
                for k, v in (extra_context or {}).items():
                    values[k] = scalar(v, f"TemplateView.extra_context[{k!r}]")
                context = ast.Dict([literal(k) for k in values], [v for v, _ in values.values()])
                opts = [ast.keyword("content_type", literal(init.get("content_type", cls.content_type)))]
                call, _ = self.template_reply(name, init.get("template_engine", cls.template_engine), request,
                                               context, {k: t for k, (_, t) in values.items()}, opts)
            else:
                call, kind = self.call(fn, [(state, state_type), (request, "request"), *positional], kwargs)
                if kind == "response_object":
                    call = ast.Call(ast.Attribute(call, "finish", ast.Load()), [], [])
                    kind = "response"
                if kind != "response":
                    raise Unsupported(f"{fn.__qualname__} must return HttpResponse")
            matches = ast.Compare(ast.Attribute(request, "method", ast.Load()), [ast.Eq()], [literal(method)])
            dispatch = ast.IfExp(matches, call, dispatch)
        return dispatch, "response"

    def redirect_view(self, cls, init, kwargs, positional):
        if cls.get is not RedirectView.get or cls.get_redirect_url is not RedirectView.get_redirect_url:
            raise Unsupported("custom RedirectView hooks require runtime dispatch")
        url = init.get("url", cls.url)
        pattern = init.get("pattern_name", cls.pattern_name)
        permanent = init.get("permanent", cls.permanent)
        with_query = init.get("query_string", cls.query_string)
        response_class = http.HttpResponsePermanentRedirect if permanent else http.HttpResponseRedirect
        if url:
            if not isinstance(url, str) or "%" in url and not url.startswith("/"):
                raise Unsupported("RedirectView requires a fixed destination or an interpolated absolute path")
            response_class(url)
            values = ast.Dict([literal(k) for k in kwargs], [expr for expr, _ in kwargs.values()])
            target = f"{url!r} % {ast.unparse(values)}"
        elif isinstance(pattern, str) and pattern:
            route = self.reverse.call(pattern, [ast.unparse(expr) for expr, _ in positional],
                                      {k: ast.unparse(expr) for k, (expr, _) in kwargs.items()})
            target = f"aot_require_url({route})"
        else:
            gone = http.HttpResponseGone()
            return literal((*response_fields(gone), gone.content))
        name = f"aot_redirect_view_{len(self.definitions)}"
        self.request_fields.add("raw_query")
        self.definitions.append(f"def {name}(target, query):\n"
            f"    if {bool(with_query)!r} and query:\n        target = target + '?' + query\n"
            f"    if len(target) > {MAX_URL_REDIRECT_LENGTH}:\n        raise AotBadRequest()\n"
            "    return ''.join([aot_query_bytes[b] for b in target.encode('utf-8')])")
        return self.redirect_response(f"{name}({target}, request.raw_query)", response_class("/"), check_length=False)

    def detail_filters(self, view, kwargs):
        pk, slug = kwargs.get(view.pk_url_kwarg), kwargs.get(view.slug_url_kwarg)
        filters = {"pk": pk} if pk else {}
        if slug and (not pk or view.query_pk_and_slug):
            filters[view.slug_field] = slug
        if not filters:
            raise Unsupported("object lookup requires a captured primary key or slug")
        return filters

    def form_page(self, cls, base, init, kwargs, request, state, state_type):
        hooks = ["get_initial", "get_prefix", "get_form_class", "get_form", "get_form_kwargs",
                 "get_context_data", "get_success_url", "form_valid", "form_invalid", "get_template_names",
                 "render_to_response", "response_class", "post"]
        if base is not FormView:
            hooks += ["get_object", "get_queryset", "get_context_object_name", "get_slug_field"]
        if any(k in init or inspect.getattr_static(cls, k) is not inspect.getattr_static(base, k) for k in hooks):
            raise Unsupported(f"custom {base.__name__} lifecycle on {cls.__qualname__}")
        view = cls(**init)
        if view.initial or view.prefix is not None and type(view.prefix) is not str:
            raise Unsupported(f"{base.__name__} requires default initial data and a fixed prefix")
        values = {}
        record = literal(None)
        record_type = "NoneType"
        if base is not FormView:
            if view.queryset is not None or view.model is None or view.template_name_field:
                raise Unsupported(f"{base.__name__} requires a fixed model and template")
            view.object = None
            if base in (UpdateView, DeleteView):
                model = view.model
                view.object = object.__new__(model)
                record, record_type = self.orm.generic(model, model._default_manager, self.detail_filters(view, kwargs), None, True)
                for name in ("object", view.get_context_object_name(view.object)):
                    if name:
                        values[name] = ast.Name("record", ast.Load()), record_type
            state_type = ("view", cls, (*state_type[2], ("object", record_type)))
        form_cls = view.get_form_class()
        if not isinstance(form_cls, type) or not issubclass(form_cls, forms.BaseForm):
            raise Unsupported(f"{base.__name__} requires a fixed form class")
        if base in (CreateView, UpdateView) and (not issubclass(form_cls, forms.ModelForm) or form_cls._meta.model is not view.model):
            raise Unsupported("generic model editing requires a matching ModelForm")
        if type(view.success_url) is not str or not view.success_url:
            raise Unsupported(f"{base.__name__} requires an explicit success URL")
        form, form_type = self.ensure_form(form_cls)
        values.update(form=(ast.Name("form", ast.Load()), form_type), view=(ast.Name("state", ast.Load()), state_type))
        for k, v in (view.extra_context or {}).items():
            values[k] = scalar(v, "extra_context")
        context = ast.Dict([literal(k) for k in values], [v for v, _ in values.values()])
        display, _ = self.template_reply(tuple(view.get_template_names()), view.template_engine, ast.Name("request", ast.Load()),
            context, {k: t for k, (_, t) in values.items()}, [ast.keyword("content_type", literal(view.content_type))])
        raw_url = view.success_url
        if base is not FormView and ("{" in raw_url or "}" in raw_url):
            pk = view.model._meta.pk.attname
            token = "{" + pk + "}"
            if not raw_url.startswith("/") or raw_url.startswith("//") or any(ch in raw_url.replace(token, "") for ch in "{}"):
                raise Unsupported("model redirect interpolation requires a fixed local path and primary key")
            prototype = http.HttpResponseRedirect(raw_url.replace(token, "0"))
            raw_parts = [iri_to_uri(v) for v in raw_url.split(token)]
            url = (" + str(record[" + repr(pk) + "]) + ").join(map(repr, raw_parts))
            success = ast.unparse(self.redirect_response(url, prototype))
        else:
            response = http.HttpResponseRedirect(raw_url)
            success = repr((*response_fields(response), response.content))
        self.require_upload_handlers()
        self.request_fields.add("POST")
        symbol = f"aot_form_page_{len(self.definitions)}"
        prefix = view.prefix if view.prefix is not None else form_cls.prefix
        lines = [f"def {symbol}(request, state, record):"]
        if base is not FormView:
            lines.append("    state['object'] = record")
        if base is DeleteView:
            delete, _ = instance_call(self.orm, view.model, ast.Name("record", ast.Load()), "delete", ast.parse("delete()").body[0].value)
            lines.extend(["    if request.method == 'DELETE':", f"        response = {success}",
                          f"        {ast.unparse(delete)}", "        return response"])
        instance = ", record" if base in (CreateView, UpdateView) else ""
        lines.extend(["    bound = request.method in ('POST', 'PUT')",
            f"    form = {form}(aot_checked(request.POST) if bound else None, {prefix!r}{instance})",
            "    if bound and form.is_valid():"])
        if base in (CreateView, UpdateView):
            lines.append("        record = form.save()")
        lines.append(f"        response = {success}")
        if base is DeleteView:
            lines.append(f"        {ast.unparse(delete)}")
        lines += ["        return response", "    return " + ast.unparse(display)]
        self.definitions.append("\n".join(lines))
        return ast.Call(ast.Name(symbol, ast.Load()), [request, state, record], [])

    def require_upload_handlers(self):
        if list(settings.FILE_UPLOAD_HANDLERS) != [
                "django.core.files.uploadhandler.MemoryFileUploadHandler",
                "django.core.files.uploadhandler.TemporaryFileUploadHandler"]:
            raise Unsupported("custom file upload handlers require runtime hooks")

    def model_page(self, cls, base, init, kwargs, request, state, state_type):
        detail = base is DetailView
        hooks = ["get_context_data", "get_queryset", "get_context_object_name", "get_template_names",
                 "render_to_response", "response_class"]
        hooks += ["get_object", "get_slug_field"] if detail else ["get_ordering", "get_paginate_by", "get_allow_empty", "get_paginate_orphans", "get_paginator", "paginate_queryset"]
        if any(k in init or inspect.getattr_static(cls, k) is not inspect.getattr_static(base, k) for k in hooks):
            raise Unsupported(f"custom {base.__name__} hooks require runtime specialization")
        view = cls(**init)
        if view.queryset is not None or view.model is None:
            raise Unsupported(f"{base.__name__} requires a fixed model and its default manager")
        model = view.model
        filters = {}
        if detail:
            if view.template_name_field:
                raise Unsupported("per-object template names require runtime template selection")
            filters = self.detail_filters(view, kwargs)
            view.object = object.__new__(model)
            name = view.get_context_object_name(view.object)
            ordering = None
        else:
            ordering = view.get_ordering()
            if isinstance(ordering, str):
                ordering = (ordering,)
            view.object_list = model._default_manager.all()
            name = view.get_context_object_name(view.object_list)
        paginated = not detail and bool(view.paginate_by)
        bounds = [ast.Name(n, ast.Load()) for n in ("limit", "offset")] if paginated else []
        value, kind = self.orm.generic(model, model._default_manager, filters, ordering, detail, bounds)
        context_key = "object" if detail else "object_list"
        data = ast.Name("records", ast.Load())
        if not detail:
            kind = ("sequence", kind[1])
        values = {context_key: (data, kind)}
        if name:
            values[name] = (data, kind)
        page_lines = []
        if paginated:
            try:
                page_lines, pagination = compile_page(self, view, model, value, kwargs, kind)
            except ValueError as error:
                raise Unsupported(str(error)) from error
            values.update(pagination)
        elif not detail:
            for key, v in (("is_paginated", False), ("page_obj", None), ("paginator", None)):
                values[key] = scalar(v, key)
        values.setdefault("view", (ast.Name("state", ast.Load()), ("view", cls, (*state_type[2], (context_key, kind)))))
        for key, v in (view.extra_context or {}).items():
            values[key] = scalar(v, "extra_context")
        context = ast.Dict([literal(k) for k in values], [v for v, _ in values.values()])
        req = ast.Name("request", ast.Load())
        call, _ = self.template_reply(tuple(view.get_template_names()), view.template_engine, req, context,
                                      {k: t for k, (_, t) in values.items()},
                                      [ast.keyword("content_type", literal(view.content_type))])
        symbol = f"aot_model_page_{len(self.definitions)}"
        params = "request, state" if paginated else "request, state, records"
        lines = [f"def {symbol}({params}):", *page_lines, f"    state[{context_key!r}] = records"]
        if not detail and not view.get_allow_empty():
            lines += ["    if not records:", "        raise AotHttp404()"]
        lines.append("    return " + ast.unparse(ast.fix_missing_locations(call)))
        self.definitions.append("\n".join(lines))
        return ast.Call(ast.Name(symbol, ast.Load()), [request, state] if paginated else [request, state, value], [])

    def call(self, fn, positional, keywords):
        signature = inspect.signature(fn)
        if any(p.kind == p.VAR_POSITIONAL for p in signature.parameters.values()):
            raise Unsupported(f"variadic positional parameters in {fn.__qualname__}")
        try:
            bound = signature.bind(*positional, **keywords)
        except TypeError as error:
            raise Unsupported(f"cannot bind {fn.__qualname__}: {error}") from error
        values = []
        for key, parameter in signature.parameters.items():
            if parameter.kind == parameter.VAR_KEYWORD:
                extra = bound.arguments.get(key, {})
                mapping = ast.Dict([literal(k) for k in extra], [expr for expr, _ in extra.values()])
                values.append((mapping, ("kwargs", tuple((k, kind) for k, (_, kind) in extra.items()))))
            elif key in bound.arguments:
                values.append(bound.arguments[key])
            else:
                values.append(scalar(parameter.default, f"default for {fn.__qualname__}.{key}"))
        name, kind = self.function(fn, [kind for _, kind in values])
        return ast.Call(ast.Name(name, ast.Load()), [expr for expr, _ in values], []), kind

    def function(self, fn, types):
        key = fn, tuple(types), self.namespace
        if key in self.functions:
            cached = self.functions[key]
            if cached is None:
                raise Unsupported(f"recursive call to {fn.__qualname__}")
            return cached
        if not inspect.isfunction(fn) or fn.__closure__ or not Path(inspect.getfile(fn)).resolve().is_relative_to(self.project):
            raise Unsupported(f"callback outside the application source: {fn!r}")
        tree = source_function(fn)
        if fn in self.unwrapped and isinstance(tree, ast.FunctionDef):
            tree.decorator_list = []
        if not isinstance(tree, ast.FunctionDef) or tree.decorator_list or tree.args.vararg:
            raise Unsupported(f"unsupported callable signature: {fn.__qualname__}")
        # Calls have already been bound with the source signature. Internal
        # specialized functions always take arguments in declaration order.
        args = tree.args.posonlyargs + tree.args.args + tree.args.kwonlyargs
        if tree.args.kwarg:
            args.append(tree.args.kwarg)
        tree.args = ast.arguments(posonlyargs=[], args=args, vararg=None, kwonlyargs=[],
                                  kw_defaults=[], kwarg=None, defaults=[])
        if len(args) != len(types):
            raise Unsupported(f"argument count mismatch for {fn.__qualname__}")
        self.functions[key] = None
        name = f"aot_function_{len(self.functions)}"
        env = dict(zip((a.arg for a in args), types))
        returns = set()

        def unsupported(node, message):
            raise Unsupported(f"{inspect.getfile(fn)}:{fn.__code__.co_firstlineno + node.lineno - 1} ({fn.__qualname__}): {message}")

        def header_method(obj, name, key, value=None):
            self.mutable_headers = True
            try:
                checked = literal(check_name(literal_option(key, "header name"), name in ("set_header", "setdefault_header", "delete_header")))
            except ValueError as error:
                unsupported(key, str(error))
            return ast.Call(ast.Attribute(obj, name, ast.Load()), [checked] if value is None else [checked, value], [])

        def convert(node):
            expr, kind = convert_expr(node)
            if kind == "response":
                return ast.Call(ast.Name("AotResponse", ast.Load()), [expr], []), "response_object"
            return expr, kind

        def materialize(value, kind):
            if isinstance(kind, tuple) and kind[0] == "queryset":
                symbol, rows = self.orm.materializer(kind[1], convert)
                return ast.Call(ast.Name(symbol, ast.Load()), [value], []), rows
            return value, kind

        def bind_iteration(target, iterable):
            source, kind = materialize(*convert(iterable))
            if isinstance(kind, tuple) and kind[0] == "rows":
                item = kind[1]
            elif kind in ("str", "str_list", "upload_list"):
                item = "upload" if kind == "upload_list" else "str"
            else:
                unsupported(iterable, "expected typed rows or a sequence of strings or uploads")
            if isinstance(target, ast.Name):
                env[target.id] = item
            elif (isinstance(target, ast.Tuple) and isinstance(item, tuple) and item[0] == "record_tuple"
                  and len(target.elts) == len(item[1]) and all(isinstance(t, ast.Name) for t in target.elts)):
                env.update((t.id, kind) for t, kind in zip(target.elts, item[1]))
            else:
                unsupported(target, "iteration target must match the shape of each row")
            return source

        def global_object(expr):
            if isinstance(expr, ast.Name) and expr.id not in fn.__code__.co_varnames:
                return fn.__globals__.get(expr.id)
            if isinstance(expr, ast.Attribute):
                owner = global_object(expr.value)
                if isinstance(owner, ModuleType):
                    return getattr(owner, expr.attr, None)

        def register_commit(node):
            if any(k.arg is None for k in node.keywords):
                unsupported(node, "on_commit keyword unpacking requires runtime dispatch")
            options = inspect.signature(transaction.on_commit).bind(*node.args, **{k.arg: k.value for k in node.keywords}).arguments
            if ("using" in options and literal_option(options["using"], "database") not in (None, "default")
                    or "robust" in options and literal_option(options["robust"], "robust") is not False):
                unsupported(node, "on_commit requires the default database and robust=False")
            callback = options["func"]
            pos, named, runtime = [], {}, []
            def capture(expr):
                value, kind = convert(expr)
                local = ast.Name(f"arg{len(runtime)}", ast.Load())
                runtime.append(value)
                return local, kind
            if isinstance(callback, ast.Call) and global_object(callback.func) is functools.partial and callback.args:
                if any(k.arg is None for k in callback.keywords):
                    unsupported(node, "partial callback requires fixed argument names")
                pos = [capture(arg) for arg in callback.args[1:]]
                named = {k.arg: capture(k.value) for k in callback.keywords}
                callback = callback.args[0]
            action = global_object(callback)
            if not inspect.isfunction(action):
                unsupported(node, "on_commit requires a project function or a partial of one")
            call, _ = self.call(action, pos, named)
            wrapper = f"aot_commit_hook_{len(self.definitions)}"
            params = ", ".join(f"arg{i}" for i in range(len(runtime)))
            self.definitions.append(f"def {wrapper}({params}):\n    return {ast.unparse(call)}")
            self.uses_atomic = True
            return ast.Call(ast.Name("aot_on_commit", ast.Load()), [ast.Name(wrapper, ast.Load()), ast.Tuple(runtime, ast.Load())], []), "NoneType"

        def convert_expr(node):
            if isinstance(node, ast.Call) and global_object(node.func) is transaction.on_commit:
                return register_commit(node)
            query = self.orm.compile(node, fn, convert, env)
            if query is not None:
                return query
            if isinstance(node, ast.Constant) and type(node.value) in (str, bytes, int, float, bool, type(None)):
                return node, type(node.value).__name__
            if isinstance(node, ast.IfExp):
                node.test, _ = materialize(*convert(node.test))
                node.body, yes = convert(node.body)
                node.orelse, no = convert(node.orelse)
                if yes == no:
                    return node, yes
                for scalar_kind in ("str", "int", "bool"):
                    optional = "optional_" + scalar_kind
                    if {yes, no} <= {scalar_kind, optional, "NoneType"}:
                        return node, optional
                unsupported(node, "incompatible conditional expression branches")
            if isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.USub, ast.UAdd)) and isinstance(node.operand, ast.Constant) and type(node.operand.value) in (int, float):
                return literal(ast.literal_eval(node)), type(node.operand.value).__name__
            if isinstance(node, ast.ListComp):
                before = env.copy()
                for gen in node.generators:
                    if gen.is_async:
                        unsupported(node, "async comprehension")
                    gen.iter = bind_iteration(gen.target, gen.iter)
                    gen.ifs = [materialize(*convert(test))[0] for test in gen.ifs]
                node.elt, kind = convert(node.elt)
                env.clear()
                env.update(before)
                return node, ("rows", kind)
            if isinstance(node, (ast.List, ast.Tuple)):
                items = [convert(item) for item in node.elts]
                if items and isinstance(items[0][1], tuple) and items[0][1][0] == "model" and all(t == items[0][1] for _, t in items):
                    node.elts = [v for v, _ in items]
                    return node, ("rows", items[0][1])
                if any(json_kind(kind) not in JSON_TYPES for _, kind in items):
                    unsupported(node, "unsupported JSON array element")
                node.elts = [expr for expr, _ in items]
                return node, "list" if isinstance(node, ast.List) else "tuple"
            if isinstance(node, ast.Dict):
                for index, key in enumerate(node.keys):
                    if key is None:
                        unsupported(node, "dictionary unpacking is unsupported")
                    node.keys[index], key_type = convert(key)
                    node.values[index], value_type = convert(node.values[index])
                    if key_type not in JSON_SCALARS or json_kind(value_type) not in JSON_TYPES:
                        unsupported(node, "unsupported JSON object key or value")
                return node, "dict"
            if isinstance(node, ast.Name):
                if node.id in env:
                    return node, env[node.id]
                if node.id in fn.__code__.co_varnames:
                    unsupported(node, f"possibly unbound local {node.id}")
                value = fn.__globals__.get(node.id)
                if node.id in fn.__globals__ and type(value) in (str, bytes, int, bool, type(None)):
                    return literal(value), type(value).__name__
            if isinstance(node, ast.Subscript):
                node.value, shape = convert(node.value)
                if shape in {"json", "json_dict", "json_list"}:
                    node.slice, key_type = convert(node.slice)
                    if key_type in ("str", "int"):
                        return node, "json"
                if isinstance(shape, tuple) and shape[0] == "record_tuple":
                    idx = literal_option(node.slice, "tuple index")
                    if type(idx) is int and -len(shape[1]) <= idx < len(shape[1]):
                        return node, shape[1][idx]
                if isinstance(shape, tuple) and shape[0] == "model_map":
                    node.slice, key = convert(node.slice)
                    if key != shape[1]:
                        unsupported(node, "model map lookup requires the keyed field type")
                    return node, shape[2]
                if shape in {"str_list", "upload_list"}:
                    node.slice, index_type = convert(node.slice)
                    if index_type == "int":
                        return node, "upload" if shape == "upload_list" else "str"
                if shape in {"response_object", "response_headers"}:
                    return header_method(node.value, "header", node.slice), "str"
                if shape in {"headers", "string_map"}:
                    key, key_type = convert(node.slice)
                    if key_type == "str":
                        node.slice = ast.Call(ast.Name("aot_header_name", ast.Load()), [key], []) if shape == "headers" else key
                        return node, "str"
                if shape in {"query", "files"}:
                    node.slice, key_type = convert(node.slice)
                    if key_type == "str":
                        return ast.Subscript(node, literal(-1), ast.Load()), "upload" if shape == "files" else "str"
                if isinstance(node.slice, ast.Constant) and isinstance(shape, tuple) and shape[0] in {"kwargs", "cleaned", "mapping"} and node.slice.value in dict(shape[1]):
                    return node, dict(shape[1])[node.slice.value]
            if isinstance(node, ast.Attribute):
                node.value, kind = convert(node.value)
                if kind in {"upload", "optional_upload"} and node.attr in {"name", "size", "content_type"}:
                    return ast.Subscript(node.value, literal(node.attr), ast.Load()), "int" if node.attr == "size" else "str"
                if isinstance(kind, tuple) and kind[0] == "model" and node.attr in dict(kind[1]):
                    return ast.Subscript(node.value, literal(node.attr), ast.Load()), dict(kind[1])[node.attr]
                if isinstance(kind, tuple) and kind[0] == "model":
                    related = self.orm.related(kind[2], node.attr, node.value)
                    if related is not None:
                        return related
                if isinstance(kind, tuple) and kind[0] == "form":
                    if node.attr == "instance" and kind[2] is not None:
                        return ast.Attribute(node.value, "saved", ast.Load()), kind[2]
                    if node.attr == "errors":
                        return ast.Call(ast.Attribute(node.value, "get_errors", ast.Load()), [], []), "dict"
                    if node.attr == "cleaned_data":
                        return node, ("cleaned", kind[1])
                    if node.attr == "is_bound":
                        return ast.Attribute(node.value, "bound", ast.Load()), "bool"
                if isinstance(kind, tuple) and kind[0] == "view":
                    cls, fields = kind[1], dict(kind[2])
                    if node.attr in fields:
                        return ast.Subscript(node.value, literal(node.attr), ast.Load()), fields[node.attr]
                    return scalar(inspect.getattr_static(cls, node.attr, Ellipsis), f"{cls.__qualname__}.{node.attr}")
                if kind == "request" and node.attr in {"method", "path", "path_info"}:
                    return node, "str"
                if kind == "request" and node.attr == "body":
                    self.request_fields.add("body")
                    return ast.Call(ast.Name("aot_checked", ast.Load()), [node], []), "bytes"
                if kind == "response_object" and node.attr == "headers":
                    return node.value, "response_headers"
                if kind == "request" and node.attr == "scheme":
                    self.request_fields.add("headers")
                    return ast.Call(ast.Name("aot_scheme", ast.Load()), [node.value], []), "str"
                if kind == "request" and node.attr == "COOKIES":
                    self.reads_cookies = True
                    self.request_fields.add("headers")
                    return ast.Attribute(node.value, "COOKIES", ast.Load()), "string_map"
                if kind == "request" and node.attr == "headers":
                    self.request_fields.add("headers")
                    return node, "headers"
                if kind == "request" and node.attr in ("content_type", "encoding", "content_params"):
                    self.request_fields.add(node.attr)
                    return node, {"content_type": "str", "encoding": "optional_str", "content_params": "string_map"}[node.attr]
                if kind == "request" and node.attr in ("GET", "POST", "FILES"):
                    if node.attr in ("POST", "FILES"):
                        self.require_upload_handlers()
                    self.request_fields.add(node.attr)
                    return ast.Call(ast.Name("aot_checked", ast.Load()), [node], []), "files" if node.attr == "FILES" else "query"
                if kind == "uuid" and node.attr in {"hex", "urn", "int", "bytes"}:
                    return node, {"int": "int", "bytes": "bytes"}.get(node.attr, "str")
            if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Mult):
                node.left, left = convert(node.left)
                node.right, right = convert(node.right)
                for sequence, factor in ((left, right), (right, left)):
                    if factor in ("int", "bool") and (sequence in {"list", "tuple", "str", "str_list", "bytes"}
                            or isinstance(sequence, tuple) and sequence[0] == "rows"):
                        return node, sequence
                if left in {"int", "bool"} and right in {"int", "bool"}:
                    return node, "int"
            if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
                node.left, left = convert(node.left)
                node.right, right = convert(node.right)
                if left == right and left in {"str", "bytes", "int"}:
                    return node, left
            if isinstance(node, ast.Compare) and len(node.ops) == 1:
                node.left, left = convert(node.left)
                node.comparators[0], right = convert(node.comparators[0])
                if left == "str" and right in {"query", "files", "string_map"} and isinstance(node.ops[0], (ast.In, ast.NotIn)):
                    return node, "bool"
                if left == "str" and right == "headers" and isinstance(node.ops[0], (ast.In, ast.NotIn)):
                    node.left = ast.Call(ast.Name("aot_header_name", ast.Load()), [node.left], [])
                    return node, "bool"
                if isinstance(node.ops[0], (ast.Eq, ast.NotEq)) and isinstance(left, str) and isinstance(right, str):
                    if left.removeprefix("optional_") == right.removeprefix("optional_") and left.removeprefix("optional_") in JSON_SCALARS:
                        return node, "bool"
                if left == right and left in {"str", "bytes", "int", "bool"}:
                    return node, "bool"
                if (left == "NoneType" or right == "NoneType") and isinstance(node.ops[0], (ast.Is, ast.IsNot)):
                    return node, "bool"
            if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
                node.operand, _ = materialize(*convert(node.operand))
                return node, "bool"
            if isinstance(node, ast.BoolOp):
                operands = [convert(item) for item in node.values]
                node.values = [item for item, _ in operands]
                kinds = {kind for _, kind in operands}
                if len(kinds) == 1 and not any(isinstance(k, tuple) and k[0] == "queryset" for k in kinds):
                    return node, operands[-1][1]
                if kinds <= {"str", "optional_str", "NoneType"}:
                    return node, "str" if isinstance(node.op, ast.Or) and operands[-1][1] == "str" else "optional_str"
            if isinstance(node, ast.JoinedStr):
                for part in node.values:
                    if isinstance(part, ast.FormattedValue):
                        part.value, kind = convert(part.value)
                        if kind not in {"str", "int", "bool", "uuid"} or part.format_spec:
                            unsupported(part, "unsupported format field")
                return node, "str"
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute):
                if (isinstance(node.func.value, ast.Name) and node.func.value.id not in fn.__code__.co_varnames
                        and fn.__globals__.get(node.func.value.id) is json and node.func.attr == "loads" and len(node.args) == 1 and not node.keywords):
                    arg, t = convert(node.args[0])
                    if t in ("bytes", "str"):
                        self.uses_json = True
                        return ast.Call(ast.Name("aot_json_loads", ast.Load()), [arg], []), "json"
                node.func.value, kind = convert(node.func.value)
                if isinstance(kind, tuple) and kind[0] == "model" and node.func.attr in ("save", "delete", "refresh_from_db"):
                    return instance_call(self.orm, kind[2], node.func.value, node.func.attr, node)
                if isinstance(kind, tuple) and kind[0] == "model_map":
                    if node.func.attr in {"values", "keys"} and not node.args and not node.keywords:
                        return node, ("rows", kind[2] if node.func.attr == "values" else kind[1])
                    if node.func.attr == "get" and len(node.args) == 1 and not node.keywords:
                        node.args[0], key = convert(node.args[0])
                        if key == kind[1]:
                            return node, kind[2]
                if kind == "json_dict" and node.func.attr == "get" and len(node.args) in (1, 2) and not node.keywords:
                    node.args = [convert(arg)[0] for arg in node.args]
                    return node, "json"
                if isinstance(kind, tuple) and kind[0] == "form" and kind[2] is not None and node.func.attr == "save":
                    bound = inspect.signature(forms.ModelForm.save).bind(None, *node.args, **{k.arg: k.value for k in node.keywords})
                    commit = literal_option(bound.arguments["commit"], "ModelForm.save commit") if "commit" in bound.arguments else True
                    if type(commit) is not bool:
                        unsupported(node, "ModelForm.save commit requires a boolean")
                    node.args, node.keywords = [literal(commit)], []
                    return node, kind[2]
                if isinstance(kind, tuple) and kind[0] == "form" and node.func.attr == "is_valid" and not node.args and not node.keywords:
                    return node, "bool"
                if isinstance(kind, tuple) and kind[0] == "view" and node.func.attr not in dict(kind[2]):
                    method = inspect.getattr_static(kind[1], node.func.attr, None)
                    if inspect.isfunction(method) and all(kw.arg is not None for kw in node.keywords):
                        return self.call(method, [(node.func.value, kind), *(convert(arg) for arg in node.args)],
                                         {kw.arg: convert(kw.value) for kw in node.keywords})
                if kind in {"response_object", "response_headers"} and not node.keywords:
                    if node.func.attr == "get" and 1 <= len(node.args) <= 2:
                        alt, t = convert(node.args[1]) if len(node.args) == 2 else (literal(None), "NoneType")
                        if t in ("str", "NoneType"):
                            return header_method(node.func.value, "header_or", node.args[0], alt), "str" if t == "str" else "optional_str"
                    if node.func.attr == "has_header" and len(node.args) == 1:
                        return header_method(node.func.value, "has_header", node.args[0]), "bool"
                if kind == "request" and node.func.attr in ("accepts", "get_preferred_type") and len(node.args) == 1 and not node.keywords:
                    options = literal_option(node.args[0], "offered media types")
                    if node.func.attr == "accepts":
                        options = [options]
                    if type(options) not in (list, tuple) or any(type(o) is not str for o in options):
                        unsupported(node, "expected fixed media type strings")
                    options = tuple(options)
                    if options not in self.accept_offers:
                        self.accept_offers.append(options)
                    self.request_fields.add("accept")
                    value = ast.Subscript(ast.Attribute(node.func.value, "accept", ast.Load()),
                                          literal(self.accept_offers.index(options)), ast.Load())
                    if node.func.attr == "accepts":
                        return ast.Compare(value, [ast.IsNot()], [literal(None)]), "bool"
                    return value, "optional_str"
                if kind == "request" and node.func.attr == "is_secure" and not node.args and not node.keywords:
                    self.request_fields.add("headers")
                    return ast.Compare(ast.Call(ast.Name("aot_scheme", ast.Load()), [node.func.value], []), [ast.Eq()], [literal("https")]), "bool"
                if kind == "request" and node.func.attr in ("get_host", "get_port") and not node.args and not node.keywords:
                    self.request_fields.update(("headers", "server_host"))
                    return ast.Call(ast.Name("aot_host" if node.func.attr == "get_host" else "aot_port", ast.Load()), [node.func.value], []), "str"
                if kind == "request" and node.func.attr in ("get_full_path", "get_full_path_info") and len(node.args) <= 1:
                    opts = inspect.signature(http.HttpRequest.get_full_path).bind(None, *node.args, **{k.arg: k.value for k in node.keywords})
                    append = literal_option(opts.arguments["force_append_slash"], "force_append_slash") if "force_append_slash" in opts.arguments else False
                    self.request_fields.add("raw_query")
                    return ast.Call(ast.Name("aot_full_path", ast.Load()), [node.func.value, literal(append)], []), "str"
                if kind in {"upload", "optional_upload"} and node.func.attr == "read" and len(node.args) <= 1 and not node.keywords:
                    size, st = convert(node.args[0]) if node.args else (literal(-1), "int")
                    if st == "int":
                        return ast.Call(ast.Name("aot_read_upload", ast.Load()), [node.func.value, size], []), "bytes"
                if kind == "files" and node.func.attr == "get" and len(node.args) == 1 and not node.keywords:
                    key, kt = convert(node.args[0])
                    if kt == "str":
                        return ast.Call(ast.Name("aot_get", ast.Load()), [node.func.value, key, literal(None)], []), "optional_upload"
                if kind == "query" and node.func.attr == "dict" and not node.args and not node.keywords:
                    return ast.Call(ast.Name("aot_last_values", ast.Load()), [node.func.value], []), "dict"
                if kind in {"query", "files"} and node.func.attr == "getlist" and not node.keywords and 1 <= len(node.args) <= 2:
                    key, key_type = convert(node.args[0])
                    fallback, fallback_type = convert(node.args[1]) if len(node.args) == 2 else (literal(None), "NoneType")
                    if key_type == "str" and fallback_type in {"list", "str_list", "NoneType"}:
                        result_type = "list" if fallback_type == "list" else "upload_list" if kind == "files" else "str_list"
                        return ast.Call(ast.Name("aot_getlist", ast.Load()), [node.func.value, key, fallback], []), result_type
                if kind in {"upload", "optional_upload"} and node.func.attr == "tell" and not node.args and not node.keywords:
                    return ast.Subscript(node.func.value, literal("pos"), ast.Load()), "int"
                if kind in {"query", "headers", "string_map"} and node.func.attr == "get" and not node.keywords and 1 <= len(node.args) <= 2:
                    key, key_type = convert(node.args[0])
                    if key_type != "str":
                        unsupported(node, "expected a string lookup key")
                    default, t = convert(node.args[1]) if len(node.args) == 2 else (literal(None), "NoneType")
                    if t in {"str", "NoneType"}:
                        if kind == "query":
                            result = ast.Call(ast.Name("aot_get", ast.Load()), [node.func.value, key, default], [])
                        else:
                            if kind == "headers":
                                key = ast.Call(ast.Name("aot_header_name", ast.Load()), [key], [])
                            result = ast.Call(node.func, [key, default], [])
                        return result, "str" if t == "str" else "optional_str"
                if kind == "str" and node.func.attr in {"upper", "lower", "strip"} and not node.args and not node.keywords:
                    return node, "str"
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id not in fn.__code__.co_varnames:
                target = fn.__globals__.get(node.func.id, getattr(builtins, node.func.id, None))
                if target is isinstance and len(node.args) == 2 and not node.keywords and isinstance(node.args[1], ast.Name):
                    cls_name = node.args[1].id
                    if (cls_name in ("str", "int", "bool", "float", "dict", "list") and cls_name not in fn.__code__.co_varnames
                            and fn.__globals__.get(cls_name, getattr(builtins, cls_name)) is getattr(builtins, cls_name)):
                        node.args[0], _ = convert(node.args[0])
                        return node, "bool"
                if inspect.isclass(target) and issubclass(target, models.Model):
                    return construct_model(self.orm, target, node, convert)
                if inspect.isclass(target) and issubclass(target, (forms.Form, forms.ModelForm)):
                    if any(kw.arg is None for kw in node.keywords):
                        unsupported(node, "form keyword unpacking is unsupported")
                    try:
                        args = inspect.signature(target).bind(*node.args, **{kw.arg: kw.value for kw in node.keywords}).arguments
                    except TypeError as error:
                        unsupported(node, str(error))
                    if set(args) - ({"data", "prefix", "instance"} if issubclass(target, forms.ModelForm) else {"data", "prefix"}):
                        unsupported(node, "unsupported form constructor options")
                    data, dtype = convert(args.get("data", literal(None)))
                    if dtype not in {"query", "NoneType"}:
                        unsupported(node, "expected request.GET or request.POST as form data")
                    prefix = literal_option(args["prefix"], "form prefix") if "prefix" in args else target.prefix
                    if prefix is not None and type(prefix) is not str:
                        unsupported(node, "expected a string form prefix")
                    symbol, form_type = self.ensure_form(target)
                    inputs = [data, literal(prefix)]
                    if "instance" in args:
                        instance, kind = convert(args["instance"])
                        if kind != "NoneType" and not (isinstance(kind, tuple) and kind[0] == "model" and kind[2] is target._meta.model):
                            unsupported(node, "incompatible ModelForm instance")
                        inputs.append(instance)
                    return ast.Call(ast.Name(symbol, ast.Load()), inputs, []), form_type
                if target is json.loads and len(node.args) == 1 and not node.keywords:
                    value, kind = convert(node.args[0])
                    if kind not in ("bytes", "str"):
                        unsupported(node, "json.loads expects a string or bytes")
                    self.uses_json = True
                    return ast.Call(ast.Name("aot_json_loads", ast.Load()), [value], []), "json"
                if target is redirect:
                    return self.redirect(node, convert)
                if target is reverse:
                    if any(kw.arg is None for kw in node.keywords):
                        unsupported(node, "reverse keyword unpacking is unsupported")
                    try:
                        bound = inspect.signature(reverse).bind(*node.args, **{kw.arg: kw.value for kw in node.keywords}).arguments
                        if set(bound) - {"viewname", "args", "kwargs"}:
                            unsupported(node, "unsupported reverse options")
                        route = literal_option(bound["viewname"], "reverse viewname")
                        pos = bound.get("args", ast.Tuple([], ast.Load()))
                        named = bound.get("kwargs", ast.Dict([], []))
                        if not isinstance(pos, (ast.Tuple, ast.List)) or not isinstance(named, ast.Dict):
                            unsupported(node, "reverse requires explicit route arguments")
                        args = [ast.unparse(convert(x)[0]) for x in pos.elts]
                        kwargs = {literal_option(k, "reverse keyword"): ast.unparse(convert(v)[0])
                                  for k, v in zip(named.keys, named.values)}
                        result = self.reverse.call(route, args, kwargs)
                    except (ValueError, TypeError) as error:
                        unsupported(node, str(error))
                    return ast.parse(f"aot_require_url({result})", mode="eval").body, "str"
                if target is render or target is TemplateResponse:
                    return self.render(target, node, convert)
                if target is list and len(node.args) == 1 and not node.keywords:
                    source = node.args[0]
                    operation = "keys"
                    if isinstance(source, ast.Call) and isinstance(source.func, ast.Attribute) and not source.args and not source.keywords:
                        operation = source.func.attr
                        source = source.func.value
                    if operation in {"keys", "values", "items", "lists"}:
                        value, source_type = convert(source)
                        if source_type == "query":
                            if operation in ("keys", "lists"):
                                method = "keys" if operation == "keys" else "items"
                                groups = ast.Call(ast.Attribute(value, method, ast.Load()), [], [])
                                result = ast.Call(ast.Name("list", ast.Load()), [groups], [])
                            else:
                                result = ast.Call(ast.Name("aot_query_" + operation, ast.Load()), [value], [])
                            return result, "str_list" if operation in ("keys", "values") else "list"
                if target is dict and len(node.args) == 1 and not node.keywords:
                    value, source_type = convert(node.args[0])
                    if source_type == "query":
                        return ast.Call(ast.Name("dict", ast.Load()), [value], []), "dict"
                if node.func.id == "len" and fn.__globals__.get("len", len) is len and len(node.args) == 1 and not node.keywords:
                    node.args[0], kind = convert(node.args[0])
                    if kind in {"str", "bytes", "list", "str_list", "upload_list", "tuple", "dict", "headers", "query", "string_map"}:
                        return node, "int"
                if any(target is cls for cls in RESPONSE_CLASSES):
                    return self.reply(target, node, convert)
                if node.func.id == "str" and fn.__globals__.get("str", builtins.str) is str and len(node.args) == 1 and not node.keywords:
                    node.args[0], kind = convert(node.args[0])
                    if kind in {"int", "bool", "str", "uuid", "exception"}:
                        return node, "str"
                if node.func.id == "int" and fn.__globals__.get("int", builtins.int) is int and len(node.args) == 1 and not node.keywords:
                    value, kind = convert(node.args[0])
                    if kind == "str":
                        return self.integer(value), "int"
                if inspect.isfunction(target) and all(kw.arg is not None for kw in node.keywords):
                    return self.call(target, [convert(arg) for arg in node.args],
                                     {kw.arg: convert(kw.value) for kw in node.keywords})
            unsupported(node, f"unsupported reachable expression {ast.unparse(node)}")

        def block(stmts):
            expansions = []
            for index, stmt in enumerate(stmts):
                if isinstance(stmt, (ast.Pass, ast.Break, ast.Continue)):
                    continue
                if isinstance(stmt, ast.Return) and stmt.value is None:
                    stmt.value = literal(None)
                if isinstance(stmt, ast.Return) and stmt.value:
                    stmt.value, kind = convert(stmt.value)
                    returns.add(kind)
                elif isinstance(stmt, ast.Assign) and len(stmt.targets) == 1 and isinstance(stmt.targets[0], ast.Name):
                    stmt.value, kind = convert(stmt.value)
                    env[stmt.targets[0].id] = kind
                elif isinstance(stmt, ast.Assign) and len(stmt.targets) == 1 and isinstance(stmt.targets[0], (ast.Tuple, ast.List)):
                    stmt.value, kind = convert(stmt.value)
                    targets = stmt.targets[0].elts
                    if not (isinstance(kind, tuple) and kind[0] == "record_tuple" and len(targets) == len(kind[1])
                            and all(isinstance(name, ast.Name) for name in targets)):
                        unsupported(stmt, "expected fixed-size tuple and named targets")
                    env.update({name.id: item for name, item in zip(targets, kind[1])})
                elif isinstance(stmt, ast.Assign) and len(stmt.targets) == 1 and isinstance(stmt.targets[0], ast.Attribute):
                    target = stmt.targets[0]
                    value, value_kind = convert(stmt.value)
                    obj, kind = convert(target.value)
                    if not isinstance(kind, tuple) or kind[0] != "model":
                        unsupported(stmt, "expected a model field assignment")
                    self.writes_model_fields = True
                    stmts[index] = ast.Expr(set_attribute(kind[2], obj, target.attr, value, value_kind))
                elif isinstance(stmt, (ast.Assign, ast.Delete)) and len(stmt.targets) == 1 and isinstance(stmt.targets[0], ast.Subscript):
                    target = stmt.targets[0]
                    obj, kind = convert(target.value)
                    if kind not in {"response_object", "response_headers"}:
                        unsupported(stmt, "unsupported item mutation")
                    if isinstance(stmt, ast.Assign):
                        val, t = convert(stmt.value)
                        if t not in ("str", "bytes", "bool", "int", "NoneType"):
                            unsupported(stmt, "expected a scalar header value")
                        call = header_method(obj, "set_header", target.slice, val)
                    else:
                        call = header_method(obj, "delete_header", target.slice)
                    stmts[index] = ast.Expr(call)
                elif isinstance(stmt, ast.Expr) and isinstance(stmt.value, ast.Call) and global_object(stmt.value.func) is transaction.on_commit:
                    stmt.value, _ = register_commit(stmt.value)
                elif isinstance(stmt, ast.Expr) and isinstance(stmt.value, ast.Call) and isinstance(stmt.value.func, ast.Attribute):
                    op = stmt.value.func
                    if op.attr == "append" and len(stmt.value.args) == 1 and not stmt.value.keywords:
                        receiver, kind = convert(op.value)
                        value, item = convert(stmt.value.args[0])
                        if kind != "list" or json_kind(item) not in JSON_TYPES:
                            unsupported(stmt, "append requires a list and a JSON-compatible item")
                        stmt.value = ast.Call(ast.Attribute(receiver, "append", ast.Load()), [value], [])
                        continue
                    if op.attr in ("create", "bulk_create", "bulk_update", "update", "read", "save", "refresh_from_db", "delete"):
                        stmt.value, _ = convert(stmt.value)
                        continue
                    receiver, kind = convert(op.value)
                    if kind in {"response_object", "response_headers"} and op.attr == "setdefault" and len(stmt.value.args) == 2 and not stmt.value.keywords:
                        val, t = convert(stmt.value.args[1])
                        if t not in ("str", "bytes", "bool", "int", "NoneType"):
                            unsupported(stmt, "expected a scalar header value")
                        stmt.value = header_method(receiver, "setdefault_header", stmt.value.args[0], val)
                        continue
                    if kind != "response_object" or op.attr not in {"set_cookie", "delete_cookie"}:
                        unsupported(stmt, "unsupported expression statement")
                    try:
                        self.writes_cookies = True
                        stmt.value = cookie_call(receiver, op.attr, stmt.value, convert, literal)
                    except (ValueError, TypeError) as error:
                        unsupported(stmt, str(error))
                elif isinstance(stmt, ast.With) and len(stmt.items) == 1:
                    item = stmt.items[0]
                    context = item.context_expr
                    target = context.func if isinstance(context, ast.Call) else None
                    atomic = isinstance(target, ast.Name) and fn.__globals__.get(target.id) is transaction.atomic and target.id not in fn.__code__.co_varnames
                    if isinstance(target, ast.Attribute) and isinstance(target.value, ast.Name):
                        atomic = (target.attr == "atomic" and fn.__globals__.get(target.value.id) is transaction
                                  and target.value.id not in fn.__code__.co_varnames)
                    if not atomic or item.optional_vars or any(kw.arg is None for kw in context.keywords):
                        unsupported(stmt, "expected with transaction.atomic() on the default database")
                    try:
                        options = transaction.atomic(*map(ast.literal_eval, context.args),
                            **{kw.arg: ast.literal_eval(kw.value) for kw in context.keywords})
                    except (ValueError, TypeError) as error:
                        unsupported(stmt, f"expected literal transaction.atomic arguments: {error}")
                    if options.using not in (None, "default") or type(options.savepoint) is not bool or type(options.durable) is not bool:
                        unsupported(stmt, "expected default database and boolean atomic options")
                    # A final return evaluates its expression inside the transaction and
                    # leaves the function only after a successful commit.
                    early = stmt.body[:-1] if isinstance(stmt.body[-1], ast.Return) else stmt.body
                    if any(isinstance(child, (ast.Return, ast.Break, ast.Continue)) for line in early for child in ast.walk(line)):
                        unsupported(stmt, "early control transfer inside an atomic block")
                    self.uses_atomic = True
                    block(stmt.body)
                    marker = f"aot_atomic_level_{stmt.lineno}"
                    result = f"aot_atomic_result_{stmt.lineno}"
                    if {marker, result}.intersection(fn.__code__.co_varnames):
                        unsupported(stmt, "transaction temporaries collide with local variable names")
                    capture = ast.parse(f"{marker} = aot_db_call(aot_begin, ({options.savepoint!r}, {options.durable!r}))").body[0]
                    protected = ast.parse(f"try:\n    pass\nexcept BaseException:\n    aot_db_call(aot_end, ({marker}, True))\n    raise\nelse:\n    aot_db_call(aot_end, ({marker}, False))").body[0]
                    protected.body = stmt.body
                    body = [capture, protected]
                    if isinstance(stmt.body[-1], ast.Return):
                        value = stmt.body[-1].value
                        protected.body[-1] = ast.Assign([ast.Name(result, ast.Store())], value)
                        body.append(ast.Return(ast.Name(result, ast.Load())))
                    expansions.append((index, body))
                elif isinstance(stmt, ast.Try) and stmt.handlers and not stmt.finalbody:
                    before = env.copy()
                    block(stmt.body)
                    block(stmt.orelse)
                    exits = [] if terminates(stmt.body) or terminates(stmt.orelse) else [env.copy()]
                    for handler in stmt.handlers:
                        env.clear()
                        env.update(before)
                        types = handler.type.elts if isinstance(handler.type, ast.Tuple) else [handler.type]
                        resolved = []
                        for exc in types:
                            if not isinstance(exc, (ast.Name, ast.Attribute)):
                                unsupported(stmt, "expected a named exception type")
                            model_error = self.orm.handler(exc, fn)
                            if model_error:
                                resolved.append(ast.Name(model_error, ast.Load()))
                            else:
                                name = exc.id if isinstance(exc, ast.Name) else None
                                exc_type = getattr(builtins, name or "", None)
                                if (name in fn.__code__.co_varnames or exc_type not in (ValueError, IndexError, KeyError, LookupError, TypeError, RuntimeError)
                                        or fn.__globals__.get(name, exc_type) is not exc_type):
                                    unsupported(stmt, "unsupported exception handler")
                                resolved.append(exc)
                        handler.type = ast.Tuple(resolved, ast.Load()) if isinstance(handler.type, ast.Tuple) else resolved[0]
                        if handler.name:
                            env[handler.name] = "exception"
                        block(handler.body)
                        env.pop(handler.name, None)
                        if not terminates(handler.body):
                            exits.append(env.copy())
                    env.clear()
                    if exits:
                        env.update({k: v for k, v in exits[0].items() if all(path.get(k) == v for path in exits[1:])})
                elif isinstance(stmt, ast.Raise) and stmt.cause is None:
                    exc = stmt.exc
                    target = exc.func if isinstance(exc, ast.Call) else exc
                    if not (isinstance(target, ast.Name) and target.id == "ValueError" and
                            "ValueError" not in fn.__code__.co_varnames and fn.__globals__.get("ValueError", ValueError) is ValueError):
                        unsupported(stmt, "expected raise ValueError")
                    if isinstance(exc, ast.Call):
                        if exc.keywords:
                            unsupported(stmt, "ValueError takes positional arguments")
                        exc.args = [convert(arg)[0] for arg in exc.args]
                elif isinstance(stmt, ast.For):
                    before = env.copy()
                    stmt.iter = bind_iteration(stmt.target, stmt.iter)
                    block(stmt.body)
                    after = {k: v for k, v in before.items() if env.get(k) == v}
                    env.clear()
                    env.update(after)
                    block(stmt.orelse)
                    # A break can skip the else suite, and an empty queryset can skip the body.
                    if any(isinstance(n, ast.Break) for line in stmt.body for n in ast.walk(line)):
                        for k in list(env):
                            if env[k] != after.get(k):
                                del env[k]
                elif isinstance(stmt, ast.If):
                    stmt.test, kind = materialize(*convert(stmt.test))
                    if isinstance(kind, tuple) and kind[0] == "rows":
                        kind = "list"
                    if kind not in {"bool", "str", "optional_str", "int", "bytes", "list", "str_list", "tuple", "dict", "query", "headers", "string_map"}:
                        unsupported(stmt, "unsupported condition")
                    before = env.copy()
                    negative = isinstance(stmt.test, ast.UnaryOp) and isinstance(stmt.test.op, ast.Not)
                    test = stmt.test.operand if negative else stmt.test
                    narrowed = {}
                    if (isinstance(test, ast.Call) and isinstance(test.func, ast.Name) and test.func.id == "isinstance"
                            and isinstance(test.args[0], ast.Name) and before.get(test.args[0].id) == "json"):
                        cls_name = test.args[1].id
                        narrowed[test.args[0].id] = {"dict": "json_dict", "list": "json_list"}.get(cls_name, cls_name)
                    if not negative:
                        env.update(narrowed)
                    block(stmt.body)
                    yes = env.copy()
                    env.clear()
                    env.update(before)
                    if negative:
                        env.update(narrowed)
                    block(stmt.orelse)
                    if terminates(stmt.orelse):
                        env.clear()
                        env.update(yes)
                    elif not terminates(stmt.body):
                        for var in list(env):
                            if yes.get(var) != env[var]:
                                del env[var]
                elif not (isinstance(stmt, ast.Expr) and isinstance(stmt.value, ast.Constant) and isinstance(stmt.value.value, str)):
                    unsupported(stmt, f"unsupported reachable statement {type(stmt).__name__}")

            for index, body in reversed(expansions):
                stmts[index:index+1] = body

        def terminates(stmts):
            return any(isinstance(s, (ast.Return, ast.Raise)) or (isinstance(s, ast.Try) and (terminates(s.body) or terminates(s.orelse)) and all(terminates(h.body) for h in s.handlers)) or (isinstance(s, ast.If) and terminates(s.body) and terminates(s.orelse)) for s in stmts)

        block(tree.body)
        if not terminates(tree.body):
            returns.add("NoneType")
            tree.body.append(ast.Return(literal(None)))
        if len(returns) != 1:
            raise Unsupported(f"{fn.__qualname__} must return a consistent value on every path")
        tree.name = name
        tree.returns = None
        for arg in args:
            arg.annotation = None
        self.definitions.append(ast.unparse(ast.fix_missing_locations(tree)))
        self.origins.append(f"{fn.__module__}.{fn.__qualname__}")
        self.functions[key] = name, returns.pop()
        return self.functions[key]


def scalar(value, origin):
    if type(value) not in {str, bytes, int, bool, type(None)}:
        raise Unsupported(f"unsupported {origin}: {type(value).__name__}")
    return literal(value), type(value).__name__


def routes(patterns, parents=()):
    for item in patterns:
        pattern = item.pattern
        if (type(pattern) not in (RegexPattern, RoutePattern) or type(pattern) is RoutePattern and not isinstance(pattern._route, str)
                or pattern._is_endpoint != isinstance(item, URLPattern)):
            raise Unsupported(f"unsupported URL pattern {pattern}")
        chain = (*parents, item)
        if isinstance(item, URLResolver):
            yield from routes(item.url_patterns, chain)
        elif isinstance(item, URLPattern):
            yield chain
        else:
            raise Unsupported(f"unsupported URL node {item!r}")


class RouteDispatch:
    def __init__(self, builder):
        self.builder = builder
        self.patterns = {}
        self.uses_uuid = False
        self.matchers = []
        self.dispatch = []
        self.probes = []
        self.paths = []
        self.seen = set()

    def capture(self, converter, group):
        kind = next((key for key, default in DEFAULT_CONVERTERS.items() if converter is default), None)
        if kind == "uuid":
            self.uses_uuid = True
            return f"UUID({group})", "uuid", kind
        expr = ast.parse(group, mode="eval").body
        if kind == "int":
            return ast.unparse(self.builder.integer(expr)), "int", kind
        if kind in {"str", "slug", "path"}:
            return group, "str", kind
        method = converter.to_python
        args = [(expr, "str")]
        if inspect.ismethod(method) and method.__self__ is converter:
            # A stateless method can use its input and other project helpers.
            # Reads of converter-instance attributes fail during specialization.
            method = method.__func__
            args.insert(0, (ast.Constant(None), "converter"))
        if not inspect.isfunction(method):
            raise Unsupported(f"unsupported custom converter callable: {method!r}")
        call, result = self.builder.call(method, args, {})
        if result not in {"int", "str", "bool", "bytes", "uuid"}:
            raise Unsupported(f"unsupported custom converter return type: {result}")
        return ast.unparse(call), result, f"{method.__module__}.{method.__qualname__}"

    def add(self, chain):
        self.builder.namespace = ":".join(item.namespace for item in chain if isinstance(item, URLResolver) and item.namespace)
        path = "/" + "".join(str(item.pattern) for item in chain)
        dynamic = any(type(item.pattern) is RegexPattern or item.pattern.converters for item in chain)
        # A greedy include consumes its prefix before Django tries the child.
        # Distinct resolver boundaries can therefore accept different paths.
        # Converters sharing a regex may reject different inputs in to_python.
        key = tuple((type(item.pattern), item.pattern.regex.pattern, item.pattern.regex.flags, tuple(id(c) for c in item.pattern.converters.values()))
                    for item in chain) if dynamic else path
        if key in self.seen:
            return
        self.seen.add(key)
        view = chain[-1].callback
        converters = {}
        body = []
        levels = []
        for level, item in enumerate(chain):
            pattern = item.pattern
            named, positional, defaults = [], [], {}
            levels.append((positional, named, defaults))
            if dynamic:
                regex = pattern.regex
                is_regex = type(pattern) is RegexPattern
                # Capture indices come from the actual target re compiler.
                # The native matcher uses numbered captures.
                text = numbered_pattern(regex)
                compiled = self.patterns.setdefault((text, int(regex.flags)), f"aot_pattern_{len(self.patterns)}")
                match = ("fullmatch" if pattern._is_endpoint and text.endswith("$") else "search") if is_regex else "match"
                body.extend([f"    match = {compiled}.{match}(tail)", "    if match is None:", "        return None"])
                required = required_groups(regex) if is_regex else set()
                if is_regex and not regex.groupindex:
                    for number in range(1, regex.groups + 1):
                        local = f"capture_{level}_{number}"
                        body.append(f"    {local} = match[{number}]")
                        positional.append((ast.Name(local, ast.Load()), "str" if number in required else "optional_str"))
                for name, index in regex.groupindex.items():
                    group = f"match[{index}]"
                    local = f"capture_{level}_{index}"
                    if is_regex:
                        value, result_type = group, "str"
                    elif name in pattern.converters:
                        value, result_type, converters[name] = self.capture(pattern.converters[name], group)
                    else:
                        raise Unsupported(f"unexpected named group {name!r} in converter regex for {path!r}")
                    if value == group:
                        body.append(f"    {local} = {value}")
                    else:
                        body.extend(["    try:", f"        {local} = {value}", "    except ValueError:", "        return None"])
                    named.append((name, (ast.Name(local, ast.Load()), result_type), is_regex and index not in required))
                if isinstance(item, URLResolver):
                    body.append("    tail = tail[match.end():]" if is_regex else "    tail = tail[len(match[0]):]")
            for name, value in (item.default_args if isinstance(item, URLPattern) else item.default_kwargs).items():
                if view is static_serve and name == "document_root" and isinstance(value, Path):
                    value = str(value)
                defaults[name] = scalar(value, f"URL default {name}")

        call, result = bound_call(levels, lambda args, kwargs: self.builder.view(view, ast.Name("request", ast.Load()), kwargs, args))
        if result != "response":
            raise Unsupported(f"{view.__qualname__} must return HttpResponse")
        if dynamic:
            matcher = f"aot_route_{len(self.matchers)}"
            if self.builder.common:
                body.extend(["    if request is None:", f"        return {bool(getattr(view, 'should_append_slash', True))!r}"])
                self.probes.extend([f"    valid = {matcher}(None, path[1:])", "    if valid is not None:", "        return valid"])
            body.append(f"    return {ast.unparse(call)}")
            self.matchers.append("\n".join([f"def {matcher}(request, tail):", *body]))
            self.dispatch.extend([f"    result = {matcher}(request, path[1:])",
                                  "    if result is not None:", "        return result"])
        else:
            self.probes.extend([f"    if path == {path!r}:", f"        return {bool(getattr(view, 'should_append_slash', True))!r}"])
            self.dispatch.extend([f"    if path == {path!r}:", f"        return {ast.unparse(call)}"])
        origin = getattr(view, "view_class", view)
        row = {"path": path, "view": f"{origin.__module__}.{origin.__qualname__}"}
        if any(type(item.pattern) is RegexPattern for item in chain):
            row["regex"] = True
        if converters:
            row["converters"] = converters
        self.paths.append(row)

    def source(self):
        definitions = []
        if self.patterns:
            definitions.append("import re")
        if self.uses_uuid:
            definitions.append("from uuid import UUID")
        definitions.extend(f"{name} = re.compile({regex!r}, {flags})" for (regex, flags), name in self.patterns.items())
        definitions.extend(self.matchers)
        if self.builder.common:
            definitions.append("\n".join(["def aot_probe(path):", *self.probes, "    return None"]))
        params = "method, path, extra" if self.builder.request_fields else "method, path"
        definitions.append("\n".join([f"def aot_dispatch({params}):", f"    request = AotRequest({params})",
            *self.dispatch, "    return (404, b'Not Found', ((b'Content-Type', b'text/plain'),), b'Not Found')"]))
        return definitions


def prepare(wsgi):
    if get_version() != "5.2.15":
        raise Unsupported(f"expected Django 5.2.15, found {get_version()}")
    project = wsgi.parent
    while (project / "__init__.py").is_file():
        project = project.parent
    module = ".".join(wsgi.relative_to(project).with_suffix("").parts)
    sys.path.insert(0, str(project))
    entry = import_module(module)
    if Path(entry.__file__).resolve() != wsgi or type(entry.application) is not WSGIHandler:
        raise Unsupported("expected a Django WSGIHandler in the supplied module")
    check_apps(project)
    if settings.FORCE_SCRIPT_NAME:
        raise Unsupported("this application profile requires the root script path")
    try:
        middleware_headers = header_defaults()
    except ValueError as error:
        raise Unsupported(str(error)) from error
    resolver = get_resolver()
    if any(hasattr(resolver.urlconf_module, f"handler{code}") for code in (400, 403, 404, 500)):
        raise Unsupported("custom error handlers require runtime URL resolution")
    builder = ViewSource(project)
    router = RouteDispatch(builder)
    for chain in routes(resolver.url_patterns):
        router.add(chain)
    params = "method, path, extra" if builder.request_fields else "method, path"
    request = f"class AotRequest:\n    def __init__(self, {params}):\n        self.method = method\n        self.path = path\n        self.path_info = path"
    entrypoint = "application_dispatch = aot_dispatch"
    if builder.request_fields:
        for field in sorted(builder.request_fields):
            request += f"\n        self.{field} = extra[{field!r}]"
        if builder.reads_cookies:
            request += "\n        self.COOKIES = aot_parse_cookies(self.headers.get('cookie', ''))"
    if builder.forms or builder.request_fields or builder.orm.queries:
        request += "\n" + QUERY_SOURCE
        entrypoint = f"""def aot_checked_dispatch({params}):
    try:
        return aot_dispatch({params})
    except (AotBadRequest, AotUnsupportedMedia, AotHttp404) as error:
        if isinstance(error, AotHttp404):
            return (404, b'Not Found', ((b'Content-Type', b'text/plain'),), b'Not Found')
        if isinstance(error, AotUnsupportedMedia):
            return (415, b'Unsupported Media Type', ((b'Content-Type', b'text/plain'),), b'Unsupported Media Type')
        return (400, b'Bad Request', ((b'Content-Type', b'text/plain'),), b'Bad Request')
application_dispatch = aot_checked_dispatch"""
    imports = ["from json import dumps as aot_json_dumps, loads as aot_json_loads", """def aot_json_object(value):
    if not isinstance(value, dict):
        raise TypeError('JsonResponse requires a dictionary')
    return value"""] if builder.uses_json else []
    if builder.uses_json:
        if router.uses_uuid:
            imports += ["from uuid import UUID", """def aot_json_default(value):
    if isinstance(value, UUID):
        return str(value)
    raise TypeError('unsupported JSON value')"""]
        else:
            imports.append("def aot_json_default(value):\n    raise TypeError('unsupported JSON value')")
    if "etag" in builder.cache_decorators and not builder.assets.prepared:
        imports.extend(date_source())
    if builder.cache_decorators:
        imports.extend(cache_header_source(builder.cache_decorators))
    if builder.writes_model_fields:
        imports.append(SET_FIELD)
    if builder.orm.uses_in_list:
        imports.append("from json import dumps as aot_query_json")
    if builder.orm.queries or builder.uses_atomic:
        builder.orm.ensure_database_wrapper()
        runtime = transaction_source(builder.orm)
        builder.orm.definitions.append(runtime)
        imports.append("from sqlite3 import Connection as AotConnection, connect as aot_connect, IntegrityError as aot_sql_IntegrityError, "
                       "OperationalError as aot_sql_OperationalError, DatabaseError as aot_sql_DatabaseError")
    if "FILES" in builder.request_fields:
        builder.definitions.insert(0, """def aot_read_upload(file, size):
    start = file["pos"]
    end = file["size"] if size < 0 else min(file["size"], start + size)
    file["pos"] = end
    return file["data"][start:end]
""")
    if middleware_headers:
        entrypoint += "\n" + middleware_dispatch(middleware_headers)
    program = "\n\n".join([*imports, *cookie_source(builder.reads_cookies, builder.writes_cookies, builder.mutable_headers), request, request_helpers(builder.request_fields), *builder.assets.definitions, *builder.reverse.source(), *builder.orm.definitions, *builder.definitions, *router.source(), entrypoint]) + "\n"
    return program, {"django": get_version(), "wsgi": module, "routes": router.paths, "functions": builder.origins,
                     "uses_json": builder.uses_json, "request_fields": sorted(builder.request_fields),
                     "middleware_headers": middleware_headers, "queries": builder.orm.queries, "accept_offers": builder.accept_offers, "assets": [p.relative_to(project).as_posix() for p in builder.assets.files], "templates": sorted(builder.template_names),
                     "forms": sorted(f"{cls.__module__}.{cls.__qualname__}" for cls in builder.forms),
                     "reverse_names": sorted({key[0] for key in builder.reverse.functions}),
                     "response_encoder": "django.http.response.HttpResponseBase.make_bytes"}


def build(args):
    if sys.platform not in {"darwin", "linux"}:
        raise Unsupported(f"unsupported native application platform: {sys.platform}")
    program, manifest = prepare(args.wsgi.resolve())
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out) as directory:
        work = Path(directory)
        source = work / "dispatch.py"
        source.write_text(program)
        uses_regex = "server_host" in manifest["request_fields"] or bool(manifest["reverse_names"]) or any("converters" in route or route.get("regex") for route in manifest["routes"])
        target = ["--python", sys.executable] if uses_regex or manifest["uses_json"] or manifest["queries"] else []
        translated = subprocess.run([args.compiler.resolve(), source, work, "--http-handler", "application_dispatch", *target],
                                    capture_output=True, text=True)
        if translated.returncode:
            report = work / "report.json"
            diagnostic = "\n".join(json.loads(report.read_text())["compilation_errors"]) if report.exists() else translated.stderr
            raise Unsupported(f"reachable source translation failed: {diagnostic}")
        event_lib = subprocess.check_output(["pkg-config", "--variable=libdir", "libevent"], text=True).strip()
        cc_flags = subprocess.check_output(["pkg-config", "--cflags", "libevent"], text=True).split()
        if "local_assets" in manifest["request_fields"]:
            AssetCompiler.write_mime_types(work / "asset_types.inc")
            cc_flags += ["-DAPP_LOCAL_ASSETS", "-I", str(work)]
        if manifest["middleware_headers"]:
            write_header_defaults(work / "middleware_headers.inc", manifest["middleware_headers"])
            cc_flags += ["-DAPP_MIDDLEWARE_HEADERS", "-I", str(work)]
        transport = work / "http.o"
        subprocess.run(["cc", "-O2", *cc_flags, "-c", ROOT / "src/application_http.c", "-o", transport], check=True)
        binary = work / "application"
        objects = [transport]
        syncdb = write_syncdb_plan(work / "syncdb.inc")
        db = settings.DATABASES["default"]
        postgres = db["ENGINE"] == "django.db.backends.postgresql"
        manifest["database_vendor"] = "postgresql" if postgres else "sqlite"
        if postgres:
            defaults = ", ".join(c_string(str(db[key] or "")) for key in ("NAME", "HOST", "PORT"))
            (work / "postgres_config.inc").write_text("static const char *pg_defaults[] = {" + defaults + "};\n")
            include = subprocess.check_output(["pg_config", "--includedir"], text=True).strip()
            pg_lib = subprocess.check_output(["pg_config", "--libdir"], text=True).strip()
            obj = work / "postgres.o"
            flags = ["-DAPP_SYNCDB"] if syncdb else []
            subprocess.run(["cc", "-O2", *flags, "-I", work, "-I", include, "-c",
                            ROOT / "src/application_postgres.c", "-o", obj], check=True)
            objects.append(obj)
        elif syncdb:
            obj = work / "syncdb.o"
            flags = subprocess.check_output(["pkg-config", "--cflags", "sqlite3"], text=True).split()
            subprocess.run(["cc", "-O2", *flags, "-I", work, "-c", ROOT / "src/application_syncdb.c", "-o", obj], check=True)
            objects.append(obj)
        subprocess.run(["ar", "crs", work / "libapp_transport.a", *objects], check=True)
        regex_search = []
        if uses_regex:
            regex_lib = subprocess.check_output(["pkg-config", "--variable=libdir", "libpcre2-8"], text=True).strip()
            regex_search = ["-L", f"native={regex_lib}"]
        event_link = ["-L", f"native={event_lib}", "-l", "static=event"]
        if sys.platform == "darwin":
            # Apple's linker can pick a sibling dylib for a library passed by name.
            event_link = ["-C", f"link-arg={event_lib}/libevent.a"]
            if uses_regex:
                regex_search = ["--cfg", "app_pcre2_archive", "-C", f"link-arg={regex_lib}/libpcre2-8.a"]
        request_flags = []
        if not postgres and (syncdb or manifest["queries"]):
            sqlite_lib = subprocess.check_output(["pkg-config", "--variable=libdir", "sqlite3"], text=True).strip()
            request_flags.extend(["-L", f"native={sqlite_lib}"])
        database_link = []
        if postgres:
            request_flags.extend(["--cfg", "app_postgres", "-L", f"native={pg_lib}"])
            database_link = ["-l", "pq"]
        if syncdb:
            request_flags.extend(["--cfg", "app_syncdb"])
            if not postgres:
                database_link = ["-l", "static=sqlite3" if sys.platform == "linux" else "sqlite3"]
        for field in manifest["request_fields"]:
            request_flags.extend(["--cfg", "app_" + field.lower()])
        tables = work / "charsets.rs"
        if {"GET", "POST", "FILES", "accept", "content_type", "encoding", "content_params"}.intersection(manifest["request_fields"]):
            request_flags.extend(["--cfg", "app_form"])
            write_charsets(tables)
        accept_table = work / "accept.rs"
        if manifest["accept_offers"]:
            def rust_str(value):
                return '"' + "".join(f"\\u{{{ord(c):x}}}" for c in value) + '"'
            accept_table.write_text("&[" + ",".join("&[" + ",".join(map(rust_str, opts)) + "]" for opts in manifest["accept_offers"]) + "]")
        asset_table = work / "assets.rs"
        if manifest["assets"]:
            root = args.wsgi.resolve()
            for _ in manifest["wsgi"].split("."):
                root = root.parent
            AssetCompiler.include_table(asset_table, root, manifest["assets"])
            request_flags.extend(["--cfg", "app_assets"])
        upload_tables = work / "upload.rs"
        if "FILES" in manifest["request_fields"]:
            write_filename_tables(upload_tables)
        subprocess.run(["rustc", "-C", "strip=symbols", *request_flags, *regex_search, "-L", f"native={work}", "-l", "static=app_transport",
                        *event_link, *database_link,
                        work / "main.rs", "-o", binary], check=True,
                       env={**os.environ, "DJANGO_APP_FIELD_LIMIT": str(settings.DATA_UPLOAD_MAX_NUMBER_FIELDS),
                            "DJANGO_APP_DEFAULT_CHARSET": settings.DEFAULT_CHARSET, "DJANGO_APP_CHARSET_TABLES": str(tables),
                            "DJANGO_APP_ASSETS": str(asset_table), "DJANGO_APP_ACCEPT_OFFERS": str(accept_table), "DJANGO_APP_UPLOAD_TABLES": str(upload_tables), "DJANGO_APP_INT_DIGITS": str(sys.get_int_max_str_digits()),
                            "DJANGO_APP_FILE_LIMIT": str(settings.DATA_UPLOAD_MAX_NUMBER_FILES),
                            "DJANGO_APP_PART_HEADERS": str(MAX_TOTAL_HEADER_SIZE),
                            "DJANGO_APP_BODY_LIMIT": str(settings.DATA_UPLOAD_MAX_MEMORY_SIZE)})
        # Route regexes initialize in the generated executable. Catch unsupported
        # native regex syntax before publishing the new binary.
        if uses_regex:
            subprocess.run([binary, "--check-routes"], check=True)
        (work / "application.json").write_text(json.dumps(manifest, indent=2) + "\n")
        (work / "application.json").replace(out / "application.json")
        binary.replace(out / "application")
    print(out / "application")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wsgi", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--compiler", type=Path, default=ROOT / "target/debug/rzha")
    try:
        build(parser.parse_args())
    except (Unsupported, UnsupportedQuery, subprocess.CalledProcessError) as exc:
        sys.exit(str(exc))
