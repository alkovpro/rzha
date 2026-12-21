"""Specialize cookie formatting using the pinned Django and stdlib HTTP implementations."""
import ast
import inspect
from http import cookies

from django.http import HttpResponse
from django_headers import HEADER_METHODS, header_source


REPLY_SOURCE = """class AotResponse:
    def __init__(self, parts):
        self.parts = parts
        self.cookies = {}

    def finish(self):
        headers = self.parts[2]
        for key, cookie in self.cookies.items():
            value, attrs = cookie
            suffix = ''.join([attrs[k] for k in aot_cookie_order if k in attrs])
            headers = headers + ((b'Set-Cookie', (key + '=' + value + suffix).encode('latin-1')),)
        return (self.parts[0], self.parts[1], headers, self.parts[3])
"""


def cookie_source(reads, writes, headers):
    octal = {f"{i:03o}": chr(i) for i in range(256)}
    parsing = [f"aot_octal = {octal!r}", COOKIE_PARSE] if reads else []
    reply = REPLY_SOURCE if writes else """class AotResponse:
    def __init__(self, parts):
        self.parts = parts
    def finish(self):
        return self.parts"""
    if headers:
        parsing.extend(header_source())
        reply = reply.replace("self.parts = parts", "self.parts = parts\n        self.header_map = None")
        reply = reply.replace("headers = self.parts[2]", "headers = self.wire_headers()").replace(
            "return self.parts", "return (self.parts[0], self.parts[1], self.wire_headers(), self.parts[3])")
        reply += HEADER_METHODS
    if not writes:
        return [*parsing, reply]
    translations = {chr(i): chr(i).translate(cookies._Translator) for i in range(256)
                    if chr(i).translate(cookies._Translator) != chr(i)}
    return [*parsing, f"aot_cookie_order = {tuple(sorted(cookies.Morsel._reserved))!r}", reply,
            f"aot_cookie_legal = {cookies._LegalChars!r}", f"aot_cookie_trans = {translations!r}",
            """def aot_set_cookie(response, key, value, updates):
    value = str(value)
    quote = not value
    parts = []
    for char in value:
        if char not in aot_cookie_legal:
            quote = True
        parts.append(aot_cookie_trans.get(char, char))
    if quote:
        value = '"' + ''.join(parts) + '"'
    attrs = {}
    if key in response.cookies:
        attrs = response.cookies[key][1]
    for k, v in updates.items():
        attrs[k] = v
    response.cookies[key] = (value, attrs)
"""]


def cookie_call(response, name, node, convert, literal):
    if any(k.arg is None for k in node.keywords):
        raise ValueError("cookie keyword unpacking is unsupported")
    proto = HttpResponse()
    method = getattr(proto, name)
    args = inspect.signature(method).bind(*node.args, **{k.arg: k.value for k in node.keywords}).arguments
    key = ast.literal_eval(args.pop("key"))
    if not isinstance(key, str):
        raise ValueError("expected a literal cookie name")
    expr, kind = convert(args.pop("value")) if "value" in args else (literal(""), "str")
    if kind not in ("str", "int", "bool", "NoneType"):
        raise ValueError("expected a scalar cookie value")
    options = {k: ast.literal_eval(v) for k, v in args.items()}
    if name == "set_cookie" and options.get("max_age") is not None and not options.get("expires"):
        raise ValueError("relative cookie expiry requires the request clock")
    proto.cookies[key] = "probe"
    old = proto.cookies[key]
    for attr in old:
        old[attr] = "aot-untouched"
    if name == "set_cookie":
        method(key, "probe", **options)
    else:
        method(key, **options)
    morsel = proto.cookies[key]
    prefix = f"{key}={morsel.coded_value}"
    updates = {attr: morsel.OutputString(attrs=[attr])[len(prefix):] for attr, v in morsel.items() if v != "aot-untouched"}
    if any("\r" in v or "\n" in v or "\0" in v for v in updates.values()):
        raise ValueError("invalid cookie header")
    return ast.Call(ast.Name("aot_set_cookie", ast.Load()), [response, literal(key), expr, literal(updates)], [])


COOKIE_PARSE = r"""def aot_unquote_cookie(value):
    if len(value) < 2 or value[0] != '"' or value[-1] != '"':
        return value
    text = value[1:-1]
    i = 0
    out = []
    while i < len(text):
        if text[i] == '\\' and i+1 < len(text) and text[i+1] != '\n':
            octal = text[i+1:i+4]
            if octal in aot_octal:
                out.append(aot_octal[octal])
                i = i+4
            else:
                out.append(text[i+1])
                i = i+2
        else:
            out.append(text[i])
            i = i+1
    return ''.join(out)

def aot_parse_cookies(text):
    result = {}
    for chunk in text.split(';'):
        pair = chunk.split('=', 1)
        if len(pair) == 1:
            key = ''
            value = pair[0].strip()
        else:
            key = pair[0].strip()
            value = pair[1].strip()
        if key or value:
            result[key] = aot_unquote_cookie(value)
    return result
"""
