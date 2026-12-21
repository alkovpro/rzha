"""Lower per-response header operations into Django's case-insensitive header map."""
from email.quoprimime import _QUOPRI_HEADER_MAP
import inspect
import re


def check_name(name, mutation):
    if not isinstance(name, str) or not re.fullmatch(r"[!#$%&'*+.^_`|~0-9A-Za-z-]+", name):
        raise ValueError("expected an ASCII header name")
    if mutation and name.lower() in {"transfer-encoding", "content-length", "connection"}:
        raise ValueError("HTTP framing headers are owned by the server")
    return name


def header_source():
    return [f"aot_latin1_chars = {''.join(map(chr, range(256)))!r}",
            f"aot_qp_table = {tuple(_QUOPRI_HEADER_MAP)!r}", """def aot_header_text(value):
    if isinstance(value, bytes):
        text = value.decode('latin-1')
    else:
        text = str(value)
    if '\\n' in text or '\\r' in text or '\\x00' in text:
        raise ValueError('invalid HTTP header value')
    wide = False
    for c in text:
        if c not in aot_latin1_chars:
            wide = True
    if not wide:
        return text
    octets = text.encode('utf-8')
    quoted = ''.join([aot_qp_table[b] for b in octets])
    if len(quoted) <= ((len(octets)+2)//3)*4:
        return '=?utf-8?q?' + quoted + '?='
    alpha = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/'
    encoded = []
    i = 0
    while i < len(octets):
        first = octets[i]
        second = octets[i+1] if i+1 < len(octets) else 0
        third = octets[i+2] if i+2 < len(octets) else 0
        encoded.append(alpha[first//4])
        encoded.append(alpha[(first%4)*16 + second//16])
        encoded.append(alpha[(second%16)*4 + third//64] if i+1 < len(octets) else '=')
        encoded.append(alpha[third%64] if i+2 < len(octets) else '=')
        i = i+3
    return '=?utf-8?b?' + ''.join(encoded) + '?='
"""]


HEADER_METHODS = """
    def fields(self):
        if self.header_map is None:
            self.header_map = {}
            for k, v in self.parts[2]:
                name = k.decode('ascii')
                self.header_map[name.lower()] = (name, v.decode('latin-1'))
        return self.header_map

    def wire_headers(self):
        if self.header_map is None:
            return self.parts[2]
        return tuple([(key.encode('ascii'), value.encode('latin-1')) for key, value in self.header_map.values()])

    def header(self, key):
        return self.fields()[key.lower()][1]

    def has_header(self, key):
        return key.lower() in self.fields()

    def header_or(self, key, default):
        if self.has_header(key):
            return self.header(key)
        return default

    def set_header(self, key, value):
        self.fields()[key.lower()] = (key, aot_header_text(value))

    def setdefault_header(self, key, value):
        if not self.has_header(key):
            self.set_header(key, value)

    def delete_header(self, key):
        self.fields().pop(key.lower(), None)
"""

def cache_header_source(operations):
    from django.utils.cache import cc_delim_re, patch_cache_control, patch_vary_headers

    lines = ["import re", f"cc_delim_re = re.compile({cc_delim_re.pattern!r})", """class AotCacheHeader:
    def __init__(self, parts, key):
        self.parts = parts
        self.key = key
        self.headers = {}
        lowered = key.lower()
        for name, value in parts[2]:
            if name.decode('ascii').lower() == lowered:
                self.headers[key] = value.decode('latin-1')

    def has_header(self, key):
        return key in self.headers

    def get(self, key):
        return self.headers.get(key)

    def finish(self):
        key = self.key.encode('ascii')
        pair = (key, self.headers[self.key].encode('latin-1'))
        headers = []
        replaced = False
        for name, value in self.parts[2]:
            if name.decode('ascii').lower() == self.key.lower():
                headers.append(pair)
                replaced = True
            else:
                headers.append((name, value))
        if not replaced:
            headers.append(pair)
        return (self.parts[0], self.parts[1], tuple(headers), self.parts[3])
"""]
    if "etag" in operations:
        from django.utils.cache import _if_match_passes, _if_none_match_passes
        lines.extend([inspect.getsource(_if_match_passes), inspect.getsource(_if_none_match_passes),
                      """aot_tag_pattern = re.compile('(?:W/)?"[^"]*"')
def aot_quote_etag(tag):
    if tag is None or aot_tag_pattern.fullmatch(tag):
        return tag
    return '"' + tag + '"'

def aot_etags(text):
    if text.strip() == '*':
        return ['*']
    tokens = [s.strip() for s in text.split(',')]
    return [s for s in tokens if aot_tag_pattern.fullmatch(s)]

def aot_etag_status(request, tag):
    matches = aot_etags(request.headers.get('if-match', ''))
    if matches:
        if not _if_match_passes(tag, matches):
            return 412
    else:
        since = aot_http_date(request.headers.get('if-unmodified-since'))
        if since is not None and since != (1970, 1, 1, 0, 0, 0):
            return 412
    excluded = aot_etags(request.headers.get('if-none-match', ''))
    if excluded and not _if_none_match_passes(tag, excluded):
        return 304 if request.method in ('GET', 'HEAD') else 412
    return 0

def aot_attach_etag(request, parts, tag):
    if tag and request.method in ('GET', 'HEAD'):
        response = AotCacheHeader(parts, 'ETag')
        if not response.has_header('ETag'):
            response.headers['ETag'] = aot_header_text(tag)
            return response.finish()
    return parts"""])
    if "vary" in operations:
        lines.extend([inspect.getsource(patch_vary_headers), """def aot_vary(parts, options):
    response = AotCacheHeader(parts, 'Vary')
    patch_vary_headers(response, options)
    return response.finish()"""])
    if "cache" in operations:
        lines.extend(["from _collections import defaultdict", inspect.getsource(patch_cache_control), """def aot_cache(parts, options):
    response = AotCacheHeader(parts, 'Cache-Control')
    patch_cache_control(response, **options)
    return response.finish()"""])
    return lines
