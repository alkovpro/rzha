"""Specialize stock middleware that adds default headers for this HTTP transport."""
from django.conf import settings
from django.http import HttpRequest, HttpResponse
from django.middleware.clickjacking import XFrameOptionsMiddleware
from django.middleware.common import CommonMiddleware
from django.middleware.security import SecurityMiddleware
from django.utils.module_loading import import_string


def header_defaults():
    request = HttpRequest()
    request.path = "/"
    groups = []
    for dotted in settings.MIDDLEWARE:
        cls = import_string(dotted)
        if cls not in (CommonMiddleware, SecurityMiddleware, XFrameOptionsMiddleware):
            raise ValueError(f"unsupported middleware: {dotted}")
        response = HttpResponse()
        del response["Content-Type"]
        if cls is not CommonMiddleware:
            response = cls(lambda req: response).process_response(request, response)
        groups.append({"class": cls.__name__, "headers": dict(response.items())})
    return groups


def write_header_defaults(path, groups):
    def c_string(raw):
        return '"' + "".join(f"\\{b:03o}" for b in raw) + '"'
    lines = []
    for index in reversed(range(len(groups))):
        layer = groups[index]
        if layer["class"] == "CommonMiddleware":
            lines.extend([f'if (layers > {index} && !evhttp_find_header(headers, "Content-Length")) {{',
                          '    char length[32];', '    snprintf(length, sizeof(length), "%zu", count);',
                          '    evhttp_add_header(headers, "Content-Length", length);', '}'])
        for name, value in layer["headers"].items():
            key, content = c_string(name.encode("ascii")), c_string(value.encode("latin-1"))
            lines.append(f"if (layers > {index} && !evhttp_find_header(headers, {key})) evhttp_add_header(headers, {key}, {content});")
    path.write_text("\n".join(lines) + "\n")


def request_helpers(fields):
    from django.http.request import host_validation_re
    from django.utils.encoding import escape_uri_path, iri_to_uri

    lines = []
    if "headers" in fields:
        config = settings.SECURE_PROXY_SSL_HEADER
        lines.append("def aot_scheme(request):")
        if config:
            if len(config) != 2 or not isinstance(config[0], str) or not config[0].startswith("HTTP_"):
                raise ValueError("SECURE_PROXY_SSL_HEADER requires an HTTP header name and value")
            key = config[0][5:].lower().replace("_", "-")
            lines.extend([f"    header = request.headers.get({key!r})",
                          f"    if header is not None and header.split(',', 1)[0].strip() == {config[1]!r}:",
                          "        return 'https'"])
        lines.append("    return 'http'")
    if "server_host" in fields:
        allowed = tuple(settings.ALLOWED_HOSTS or ((".localhost", "127.0.0.1", "[::1]") if settings.DEBUG else ()))
        lines.extend(["import re", f"aot_host_pattern = re.compile({host_validation_re.pattern!r})",
                      "def aot_port(request):"])
        if settings.USE_X_FORWARDED_PORT:
            lines.append("    return request.headers.get('x-forwarded-port', request.server_host[1])")
        else:
            lines.append("    return request.server_host[1]")
        lines.append("def aot_host(request):")
        if settings.USE_X_FORWARDED_HOST:
            lines.extend(["    raw = request.headers.get('x-forwarded-host')",
                          "    if raw is None:", "        raw = request.headers.get('host')"])
        else:
            lines.append("    raw = request.headers.get('host')")
        lines += ["    if raw is None:", "        raw = request.server_host[0]", "        port = aot_port(request)",
                  "        if port != ('443' if aot_scheme(request) == 'https' else '80'):", "            raw = raw + ':' + port"]
        lines += ["    match = aot_host_pattern.fullmatch(raw.lower())", "    if match is not None:",
                  "        domain = match[1]", "        if domain.endswith('.'):",
                  "            domain = domain[:-1]", "        if domain:"]
        checks = []
        for pattern in allowed:
            pattern = pattern.lower()
            if pattern == "*":
                checks.append("True")
            elif pattern.startswith("."):
                checks.extend([f"domain == {pattern[1:]!r}", f"domain.endswith({pattern!r})"])
            elif pattern:
                checks.append(f"domain == {pattern!r}")
        lines += ["            if " + (" or ".join(checks) or "False") + ":", "                return raw",
                  "    raise AotBadRequest()"]
    if "raw_query" in fields:
        path_table = tuple(escape_uri_path(bytes([i])) for i in range(256))
        query_table = tuple(iri_to_uri(bytes([i])) for i in range(256))
        lines.extend([f"aot_path_bytes = {path_table!r}", f"aot_query_bytes = {query_table!r}", """def aot_full_path(request, append):
    parts = []
    for b in request.path.encode('utf-8'):
        parts.append(aot_path_bytes[b])
    if append and not request.path.endswith('/'):
        parts.append('/')
    if request.raw_query:
        parts.append('?')
        for b in request.raw_query.encode('utf-8'):
            parts.append(aot_query_bytes[b])
    return ''.join(parts)"""])
    return "\n".join(lines)


def middleware_dispatch(groups):
    from django.http import HttpResponsePermanentRedirect

    proto = HttpResponsePermanentRedirect("/")
    headers = tuple((k.encode("ascii"), v.encode("latin-1")) for k, v in proto.items() if k.lower() != "location")
    lines = [f"""def aot_middleware_redirect(url, layers):
    return ({proto.status_code}, {proto.reason_phrase.encode()!r}, {headers!r} + ((b'Location', url.encode('ascii')),), b'', layers)
"""]
    current = "aot_checked_dispatch"
    for index in reversed(range(len(groups))):
        name = groups[index]["class"]
        symbol = f"aot_layer_{index}"
        if name == "CommonMiddleware":
            lines.extend(common_dispatch(symbol, current, index))
        elif name == "SecurityMiddleware" and (settings.SECURE_SSL_REDIRECT or settings.SECURE_HSTS_SECONDS and settings.SECURE_PROXY_SSL_HEADER):
            lines.extend(security_dispatch(symbol, current, index))
        else:
            continue
        current = symbol
    if current != "aot_checked_dispatch":
        lines.append("application_dispatch = " + current)
    return "\n".join(lines)


def denied(status, layers):
    from http import HTTPStatus
    phrase = HTTPStatus(status).phrase.encode("ascii")
    return repr((status, phrase, ((b"Content-Type", b"text/plain"),), phrase, layers))


def regex_helpers(patterns, prefix):
    import re
    definitions, names = [], []
    for i, pattern in enumerate(patterns):
        regex = re.compile(pattern)
        if regex.flags & ~(re.UNICODE | re.ASCII | re.IGNORECASE | re.MULTILINE | re.DOTALL | re.VERBOSE):
            raise ValueError(f"unsupported middleware regex flags for {regex.pattern!r}")
        name = f"aot_{prefix}_re_{i}"
        names.append(name)
        definitions.append(f"{name} = re.compile({regex.pattern!r}, {int(regex.flags)!r})")
    return definitions, names


def common_dispatch(symbol, inner, index):
    patterns, agents = regex_helpers(settings.DISALLOWED_USER_AGENTS, f"agent_{index}")
    lines = [*patterns, f"def {symbol}(method, path, extra):", "    request = AotRequest(method, path, extra)"]
    if agents:
        lines += ["    agent = request.headers.get('user-agent')", "    if agent is not None:"]
        for regex in agents:
            lines += [f"        if {regex}.search(agent) is not None:", f"            return {denied(403, index)}"]
    lines += ["    try:", "        host = aot_host(request)", "    except AotBadRequest:",
              f"        return {denied(400, index)}"]
    check = "not path.endswith('/') and aot_probe(path) is None and aot_probe(path + '/')"
    def append_path(indent):
        prefix = " " * indent
        body = ["url = aot_full_path(request, True)", "if url.startswith('//'):", "    url = '/%2F' + url[2:]"]
        if settings.DEBUG:
            body.extend(["if method in ('POST', 'PUT', 'PATCH', 'DELETE'):", "    return " + denied(500, index)])
        return [prefix + line for line in body]
    if settings.PREPEND_WWW:
        lines.append("    if host and not host.startswith('www.'):")
        if settings.APPEND_SLASH:
            lines += ["        if " + check + ":", *append_path(12), "        else:", "            url = aot_full_path(request, False)"]
        else:
            lines.append("        url = aot_full_path(request, False)")
        lines.append(f"        return aot_middleware_redirect(aot_scheme(request) + '://www.' + host + url, {index+1})")
    lines.append(f"    result = {inner}(method, path, extra)")
    if settings.APPEND_SLASH:
        lines += ["    if result[0] == 404 and " + check + ":", *append_path(8),
                  f"        return aot_middleware_redirect(url, {index})"]
    lines += ["    return result"]
    return lines


def security_dispatch(symbol, inner, index):
    from django.middleware.security import SecurityMiddleware
    middleware = SecurityMiddleware(lambda req: None)
    definitions, exempt = regex_helpers(middleware.redirect_exempt, f"secure_{index}")
    lines = [*definitions, f"def {symbol}(method, path, extra):", "    request = AotRequest(method, path, extra)"]
    if middleware.redirect:
        check = "aot_scheme(request) != 'https'"
        if exempt:
            lines.append("    relative = path.lstrip('/')")
            check += " and " + " and ".join(f"{p}.search(relative) is None" for p in exempt)
        lines.append("    if " + check + ":")
        if middleware.redirect_host:
            lines.append(f"        host = {middleware.redirect_host!r}")
        else:
            lines.extend(["        try:", "            host = aot_host(request)", "        except AotBadRequest:",
                          "            return " + denied(400, index)])
        lines.append(f"        return aot_middleware_redirect('https://' + host + aot_full_path(request, False), {index+1})")
    lines.append(f"    result = {inner}(method, path, extra)")
    if middleware.sts_seconds:
        value = f"max-age={middleware.sts_seconds}" + ("; includeSubDomains" if middleware.sts_include_subdomains else "") + ("; preload" if middleware.sts_preload else "")
        lines += ["    if aot_scheme(request) == 'https':", "        for pair in result[2]:",
                  "            if pair[0].decode('ascii').lower() == 'strict-transport-security':",
                  "                return result", f"        headers = result[2] + ((b'Strict-Transport-Security', {value.encode()!r}),)",
                  "        return (result[0], result[1], headers, result[3]) + result[4:]"]
    return lines + ["    return result"]
