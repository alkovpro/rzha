"""Specialize Django's reverse table for literal, unnamespaced route names."""
import re
from urllib.parse import quote_from_bytes

from django.urls import get_resolver, get_script_prefix
from django.urls.converters import DEFAULT_CONVERTERS
from django.urls.resolvers import get_ns_resolver
from django.utils.http import RFC3986_SUBDELIMS


class ReverseCompiler:
    def __init__(self):
        self.functions = {}
        self.patterns = {}

    @staticmethod
    def possibilities(name, current_app):
        namespaces = name.split(":")
        target = namespaces.pop()
        resolver = get_resolver()
        current = iter(current_app.split(":") if current_app else ())
        pattern = ""
        converters = {}
        for ns in namespaces:
            hint = next(current, None)
            apps = resolver.app_dict.get(ns, [])
            if hint in apps:
                ns = hint
            elif apps and ns not in apps:
                ns = apps[0]
            if hint != ns:
                current = iter(())
            if ns not in resolver.namespace_dict:
                return []
            prefix, resolver = resolver.namespace_dict[ns]
            pattern += prefix
            converters.update(resolver.pattern.converters)
        if pattern:
            resolver = get_ns_resolver(pattern, resolver, tuple(converters.items()))
        return resolver.reverse_dict.getlist(target)

    def call(self, name, args, kwargs, current_app=None):
        if not isinstance(name, str):
            raise ValueError("reverse requires a literal route name")
        if args and kwargs:
            raise ValueError("reverse cannot mix positional and keyword route arguments")
        key = name, len(args), tuple(kwargs), current_app
        if key not in self.functions:
            fn = f"aot_reverse_{len(self.functions)}"
            params = [f"v{i}" for i in range(len(args) + len(kwargs))]
            lines = [f"def {fn}({', '.join(params)}):"]
            prefix = get_script_prefix()
            for choices, pattern, defaults, converters in self.possibilities(name, current_app):
                for fmt, names in choices:
                    if args and len(args) != len(names):
                        continue
                    if not args and (set(kwargs) ^ set(names)) - defaults.keys():
                        continue
                    values = dict(zip(names if args else kwargs, params))
                    if not values.keys() >= set(names):
                        raise ValueError(f"reverse defaulted capture is unsupported for {name!r}")
                    checks = []
                    if not args:
                        for k, default in defaults.items():
                            if k in values and k not in names:
                                if type(default) not in (str, int, bool, type(None)):
                                    raise ValueError(f"unsupported URL default {k!r}")
                                checks.append(f"{values[k]} == {default!r}")
                    for k in values:
                        if k in converters and not any(converters[k] is c for c in DEFAULT_CONVERTERS.values()):
                            raise ValueError(f"custom reverse converter for {name}.{k} is unsupported")
                    mapping = "{" + ", ".join(f"{k!r}: {v}" for k, v in values.items()) + "}"
                    candidate = prefix.replace("%", "%%") + fmt
                    regex = "^" + re.escape(prefix) + re.sub(r"\(\?P<[^>]+>", "(", pattern)
                    native = self.patterns.setdefault(regex, f"aot_reverse_pattern_{len(self.patterns)}")
                    lines.append(f"    candidate = {candidate!r} % {mapping}")
                    checks.append(f"{native}.match(candidate) is not None")
                    lines.extend([f"    if {' and '.join(checks)}:", "        return aot_quote_path(candidate)"])
            lines.append("    return ''")
            self.functions[key] = fn, "\n".join(lines)
        fn = self.functions[key][0]
        return f"{fn}({', '.join([*args, *kwargs.values()])})"

    def source(self):
        if not self.functions:
            return []
        table = tuple(quote_from_bytes(bytes([n]), safe=RFC3986_SUBDELIMS + "/~:@") for n in range(256))
        return [
            *(["import re"] if self.patterns else []),
            *(f"{name} = re.compile({pattern!r})" for pattern, name in self.patterns.items()),
            f"aot_url_octets = {table!r}",
            """def aot_quote_path(value):
    encoded = []
    for octet in value.encode("utf-8"):
        encoded.append(aot_url_octets[octet])
    url = "".join(encoded)
    if url.startswith("//"):
        return "/%2F" + url[2:]
    return url""",
            """def aot_require_url(value):
    if not value:
        raise ValueError("NoReverseMatch")
    return value""",
            *(source for _, source in self.functions.values()),
        ]
