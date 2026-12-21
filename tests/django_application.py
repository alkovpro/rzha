"""Compare real HTTP requests to the native executable and the Django WSGI application."""
import argparse
from contextlib import contextmanager
import http.client
import json
import os
from pathlib import Path
import shutil
import sqlite3
from contextlib import closing
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PROJECT = ROOT / "examples/django_hello"
DRIVER = ROOT / "tools/django_application.py"


@contextmanager
def server(binary, cwd=None, env=None):
    process = subprocess.Popen([binary, "127.0.0.1:0"], stderr=subprocess.PIPE, text=True, cwd=cwd, env=env)
    try:
        line = process.stderr.readline()
        assert line.startswith("Listening on "), (line, process.poll())
        yield int(line.split()[-1])
    finally:
        process.terminate()
        process.communicate(timeout=10)


def request(port, method, target, payload="", content_type="application/octet-stream", headers=None):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
    try:
        headers = dict(headers or {})
        if payload:
            headers["Content-Type"] = content_type
        connection.request(method, target, body=bytes.fromhex(payload) if payload else None, headers=headers)
        response = connection.getresponse()
        headers = dict((k.lower(), v) for k, v in response.getheaders())
        return [response.status, response.reason, headers.get("content-type"), headers.get("x-view"),
                headers.get("location"), headers.get("allow"), response.headers.get_all("Set-Cookie", []),
                [headers.get(k) for k in ("x-frame-options", "referrer-policy", "cross-origin-opener-policy", "x-content-type-options", "strict-transport-security", "cache-control", "vary", "etag")],
                response.read().hex()]
    finally:
        connection.close()


def oracle(project, cases, env=None):
    code = """
import json, sys
import hello.wsgi
from django.test import Client
client = Client(raise_request_exception=False)
rows = []
for method, path, *extra in json.loads(sys.argv[1]):
    payload, content_type, headers = (extra + ["", "application/octet-stream", {}][len(extra):])
    r = client.generic(method, path, data=bytes.fromhex(payload), content_type=content_type, headers=headers)
    rows.append([r.status_code, r.reason_phrase, r.get('Content-Type'), r.get('X-View'),
                 r.get('Location'), r.get('Allow'), [m.OutputString() for m in r.cookies.values()],
                 [r.get(k) for k in ("x-frame-options", "referrer-policy", "cross-origin-opener-policy", "x-content-type-options", "strict-transport-security", "cache-control", "vary", "etag")],
                 (b"".join(r.streaming_content) if r.streaming else r.content).hex()])
print(json.dumps(rows))
"""
    return json.loads(subprocess.check_output([sys.executable, "-c", code, json.dumps(cases)], cwd=project, env=env))


def build(project, output):
    return subprocess.run([sys.executable, DRIVER, project / "hello/wsgi.py", output],
                          text=True, capture_output=True, timeout=180)


def compare(project, binary, cases):
    expected = oracle(project, cases)
    with server(binary) as port:
        actual = [request(port, *case) for case in cases]
    for case, reference, native in zip(cases, expected, actual):
        assert reference == native, (case[0], case[1][:100], repr(reference)[:250], repr(native)[:250])



def check_converters(project, tmp):
    (project / "hello/converters.py").write_text("""
class Release:
    regex = "([0-9]{2})([0-9]{2})"
    def to_python(self, value):
        year = int(value)
        if year < 2000:
            raise ValueError("older release")
        return year

class AnyRelease:
    regex = Release.regex
    def to_python(self, value):
        return "old-" + value

class Upper:
    regex = "[a-z]+"
    def to_python(self, value):
        return value.upper()
""")
    (project / "hello/urls.py").write_text("""
from django.urls import include, path, re_path, register_converter
from .converters import Release, AnyRelease, Upper
register_converter(Release, "release")
register_converter(AnyRelease, "anyrelease")
register_converter(Upper, "upper")
from . import views
urlpatterns = [
    re_path(r"^re/(\w+)/(\d+)/$", views.two),
    re_path(r"^maybe/(?P<a>[^/]+)(?:/(?P<b>[^/]+))?/$", views.optional),
    re_path(r"section/(\w+)/", include([re_path(r"^child/(\w+)/$", views.two)])),
    re_path(r"^ignored/(\w+)/", include([re_path(r"^child/(?P<value>\w+)/$", views.text)])),
    path("pair/<int:number>-<slug:label>/", views.pair),
    path("custom/<release:number>-<upper:label>/", views.pair),
    path("custom/<str:value>/", views.fallback),
    path("years/<release:value>/", views.number),
    path("years/<anyrelease:value>/", views.fallback),
    path("keys/<int:id>/<str:label>/", views.named),
    path("json/<int:id>/<str:label>/", views.captures),
    path("errors/<str:value>/", views.error),
    path("errors/<path:value>/", views.fallback),
    path("adj/<a><b>/", views.two),
    path("str/<value>/", views.text),
    path("slug/<slug:value>/", views.text),
    path("u/<uuid:value>/", views.identifier),
    path("u/<str:value>/", views.fallback),
    path("i/<int:value>/", views.number),
    path("i/<str:value>/", views.fallback),
    path("tree/<path:value>.txt", views.text),
    path("special.+/<str:value>/", views.text),
    path("nest/<int:num>/", include([
        path("<slug:name>/", views.nested),
        path("override/<slug:num>/", views.child),
    ]), {"note": "parent"}),
    path("override/<int:num>/", views.child, {"num": "url-default"}),
    path("greedy/<path:value>/", include([path("child/", views.text)])),
    path("greedy/<path:value>/child/", views.fallback),
]
""")
    views = project / "hello/views.py"
    views.write_text("""
from django.http import HttpResponse, JsonResponse

def combine(label, n=1):
    return f"{label}:{n}"

def pair(request, label, *, number):
    return HttpResponse(combine(n=number + 1, label=label))

def optional(request, a, b="fallback"):
    return HttpResponse(a + "/" + b)

def two(request, a, b):
    return HttpResponse(a + "|" + b)

def text(request, value):
    return HttpResponse("text:" + value)

def identifier(request, value):
    return HttpResponse(f"{value}/{value.hex}/{value.int}")

def number(request, value):
    return HttpResponse(f"int:{value + 1}")

def fallback(request, value):
    return HttpResponse("fallback:" + value)

def error(request, value):
    if value == "fail":
        raise ValueError("view error")
    return HttpResponse(value)

def named(request, **kwargs):
    return HttpResponse(f"{kwargs['label']}:{kwargs['id'] + 1}")

def captures(request, **kwargs):
    return JsonResponse(kwargs)

def nested(request, name, *, note, num):
    return HttpResponse(f"{name}|{num + 1}|{note}")

def child(request, num, note="view-default"):
    return HttpResponse(num + "|" + note)
""")
    output = tmp / "routes"
    built = build(project, output)
    assert built.returncode == 0, built.stderr
    uid = "01234567-89ab-cdef-8123-456789abcdef"
    cases = ["/re/one/03/", "/maybe/alpha/", "/maybe/alpha/beta/", "/prefix/section/X/child/Y/",
             "/ignored/parent/child/B/", "/pair/0007-blue_9/", "/adj/abc/", "/str/%C3%A9%20%2B/", "/str/%0A/",
             "/slug/a_Z-2/", "/pair/1-test", "/u/" + uid + "/", "/u/" + uid.upper() + "/", "/u/junk/",
             "/i/0000/", "/i/" + "9" * 64 + "/", "/i/-1/", "/i/%D9%A1/",
             "/tree/a%2Fb/c.txt", "/tree/x.txt.txt", "/special.+/ok/",
             "/nest/002/foo/", "/nest/002/override/new/", "/override/12/",
             "/greedy/a/b/child/", "/custom/2025-test/", "/custom/1999-test/", "/custom/17-test/",
             "/years/2024/", "/years/1982/", "/keys/09/gamma/", "/json/007/blue/"]
    limit = sys.get_int_max_str_digits()
    if 0 < limit < 7000:
        cases.extend(["/i/" + "0" * limit + "/", "/i/" + "0" * (limit + 1) + "/"])
    compare(project, output / "application", [("GET", path) for path in cases])
    misses = ["/pair/1-a.b/", "/slug/%C3%A9/", "/slug//", "/str/a%2Fb/", "/tree/.txt",
              "/tree/a%0Ab.txt", "/specialXX/ok/", "/str/x/trailing"]
    misses.append("/errors/fail/")
    expected = oracle(project, [("GET", path) for path in misses])
    with server(output / "application") as port:
        for path, row in zip(misses, expected):
            expected_status = 500 if path == "/errors/fail/" else 404
            assert request(port, "GET", path)[0] == row[0] == expected_status, path

    for code, diagnostic in [
        ('from django.urls import path\nfrom .views import pair\nurlpatterns=[path("<int:wrong>/", pair)]', "cannot bind"),
        ('''from django.urls import path, register_converter
from .views import text
class Upper:
    regex = "[a-z]+"
    def to_python(self, value):
        return self.prefix + value
register_converter(Upper, "upper")
urlpatterns = [path("<upper:value>/", text)]''', "unsupported reachable expression"),
    ]:
        (project / "hello/urls.py").write_text(code)
        rejected = build(project, tmp / "invalid-routes")
        assert rejected.returncode and diagnostic in rejected.stderr, rejected.stderr
        assert not (tmp / "invalid-routes/application").exists()


def check_responses(project, tmp):
    constructors = [
        "HttpResponse()", "HttpResponse(content=request.method)", "HttpResponse(17, 'text/plain', 202)",
        "HttpResponseBadRequest(request.path)", "HttpResponseForbidden()", "HttpResponseNotFound('absent')",
        "HttpResponseGone()", "HttpResponseServerError()", "HttpResponseNotModified()",
        "HttpResponseNotAllowed(['GET', 'HEAD'], content='no')",
        "HttpResponseRedirect('/café/?q=1')", "HttpResponseRedirect('/new/', preserve_request=True)",
        "HttpResponsePermanentRedirect('/new/')", "HttpResponsePermanentRedirect('/new/', True)",
    ]
    (project / "hello/views.py").write_text("from django.http import *\n" + "\n".join(
        f"def view{i}(request):\n    return {expr}\n" for i, expr in enumerate(constructors)) + """
from django.views.decorators.http import require_safe, require_GET
@require_safe
@require_GET
def guarded(request):
    return HttpResponse(content=request.method)

def metadata(request):
    h = request.headers
    if "X_TAG" in h:
        return JsonResponse({"tag": h["x-TaG"], "kind": h.get("Content_Type"), "size": h.get("content-length")})
    return HttpResponse(h.get("X-Tag", "absent"))

def raw(request):
    return HttpResponse(request.body)

def query(request):
    return JsonResponse({"v": request.GET["v"], "has": "other" in request.GET})

from django.views import View
class ItemView(View):
    prefix = "item"
    def title(self, label):
        return self.prefix + "-" + label
    def get(self, request, item):
        return JsonResponse({"label": self.title(self.kwargs["item"]), "method": self.request.method, "args": self.args})
    def post(self, request, item):
        return HttpResponse(item, status=201)

class HeadView(ItemView):
    http_method_names = ["head", "options"]
    def head(self, request, item):
        return HttpResponse(item, status=202, headers={"X-View": "head"})
""")
    (project / "hello/urls.py").write_text("from django.urls import path\nfrom . import views\nurlpatterns=[" + ",".join(
        f"path('{i}/', views.view{i})" for i in range(len(constructors))) +
        ",path('guard/', views.guarded),path('meta/',views.metadata),path('raw/',views.raw),path('query/',views.query),"
        "path('item/<slug:item>/',views.ItemView.as_view(prefix='custom')),path('head/<slug:item>/',views.HeadView.as_view())]")
    settings = project / "hello/settings.py"
    original = settings.read_text()
    settings.write_text(original + "\nDEBUG = False\nDATA_UPLOAD_MAX_MEMORY_SIZE = 4\nDATA_UPLOAD_MAX_NUMBER_FIELDS = 2\n")
    output = tmp / "responses"
    built = build(project, output)
    assert built.returncode == 0, built.stderr
    compare(project, output / "application", [("GET", f"/{i}/") for i in range(len(constructors))])
    compare(project, output / "application", [(method, "/guard/") for method in ("GET", "HEAD", "OPTIONS")])
    compare(project, output / "application", [(m, path) for path in ("/item/blue/", "/head/red/")
                                              for m in ("GET", "POST", "HEAD", "OPTIONS", "PUT")])
    compare(project, output / "application", [("GET", "/meta/"), ("GET", "/meta/", "", "text/plain", {"x-tag": "café"}),
            ("POST", "/meta/", "0102030405", "text/plain", {"X-Tag": "one"}), ("PUT", "/raw/", "00ff0102")])
    too_big = ("POST", "/raw/", "0001020304")
    with server(output / "application") as port:
        assert request(port, *too_big)[0] == oracle(project, [too_big])[0][0] == 400
        for route, status in [("/query/", 400), ("/guard/", 200)]:
            case = ("GET", route + "?v=1&v=2&v=3")
            assert request(port, *case)[0] == oracle(project, [case])[0][0] == status
    compare(project, output / "application", [("GET", "/query/?v=1&v=2"), ("GET", "/query/?v=&other")])
    settings.write_text(original)


def check_templates(project, tmp):
    (project / "hello/urls.py").write_text("""from django.urls import path, include
from django.views.generic import TemplateView
from .views import page, url_text, jump, deferred
catalog = ([path('<str:name>/',page,name='detail')], 'catalog')
urlpatterns=[path('p/<str:name>/',page,name='page'),path('link/<str:name>/',url_text),
    path('word/<str:name>/',url_text,name='mixed'),path('n/<int:name>/',url_text,name='mixed'),
    path('jump/<str:name>/',jump),path('a/',include(catalog,namespace='east')),
    path('b/',include(catalog,namespace='west')),path('generic/<slug:title>/',
    TemplateView.as_view(template_name='generic.html',extra_context={'suffix':'ok'})),path('defer/',deferred)]
""")
    (project / "hello/views.py").write_text("""
from django.shortcuts import render as display
from django.shortcuts import redirect
from django.http import HttpResponse
from django.urls import reverse
from django.template.response import TemplateResponse
def deferred(request):
    return TemplateResponse(request, ["absent.html", "part.html"], {"title": request.method}, headers={"X-View":"lazy"})
def url_text(request, name):
    return HttpResponse(reverse("mixed", args=[name]) + "|" + reverse("page", kwargs={"name": name}))
def jump(request, name):
    return redirect("east:detail", name=name, permanent=True, preserve_request=True)
def page(request, name):
    return display(request, "detail.html", {"item": {"name": name}, "values": request.GET.getlist("v"),
                   "choice": request.GET.get("choice")}, status=201)
""")
    template = project / "hello/templates/detail.html"
    template.with_name("base.html").write_text("base[{% block main %}{{ item.name }}{% endblock %}]")
    template.with_name("section.html").write_text('{% extends "./base.html" %}{% block main %}parent:{{ block.super }}{% endblock %}')
    template.with_name("part.html").write_text('{{ title }}:{{ item.name }}')
    template.with_name("generic.html").write_text('{{ title }}:{{ suffix }}:{{ view.request.method }}')
    template.write_text("""{% extends "./section.html" %}{% block main %}
{{ block.super }} | {% include "./part.html" with title=choice only %} | {% include "./part.html" with title=choice %}
{% url 'catalog:detail' name=item.name %}
{{ 'quoted <b>' }} {{ missing }} {{ True }} {{ 2 }} {{ item.name|upper }}
{% autoescape off %}{{ item.name }}|{{ item.name|escape }}{% endautoescape %}
{% firstof missing choice item.name "<default>" as heading %}{{ heading }}
{{ values|length }} item{{ values|pluralize }}: {{ values|first }}–{{ values|last }}
{{ choice|yesno:"present,empty,unset" }} {{ item.name|pluralize:"y,ies" }}
{% if values|length >= 2 and item.name not in values %}many{% endif %}{% if missing > 1 %}error{% endif %}
{% with n=item.name %}{{ n|lower }}{% endwith %}
{% if choice and choice != "skip" %}{{ choice }}{% elif item.name == "x" %}X{% else %}other{% endif %}
{{ choice|default:"<none>" }}|{{ choice|default_if_none:"<absent>" }}
{% for v in values reversed %}{{ forloop.counter0 }}/{{ forloop.revcounter }}={{ v }}{% empty %}empty{% endfor %}
{% endblock %}
""")
    output = tmp / "templates"
    built = build(project, output)
    assert built.returncode == 0, built.stderr
    assert json.loads((output / "application.json").read_text())["templates"] == [
        "base.html", "detail.html", "generic.html", "part.html", "section.html"]
    cases = [("GET", "/p/x/"), ("GET", "/p/%3CQ%3E/?choice=&v=a&v=%26"),
             ("GET", "/p/other/?choice=%3Ctag%3E&v=z"), ("GET", "/p/y/?choice=skip"),
             ("GET", "/link/07/"), ("GET", "/link/%F0%9F%8C%8D%20%25%26/"), ("POST", "/jump/%C3%A9/"),
             ("GET", "/a/x/"), ("GET", "/b/x/"), ("GET", "/generic/test/"), ("HEAD", "/generic/test/"),
             ("OPTIONS", "/generic/test/"), ("POST", "/generic/test/"), ("POST", "/defer/")]
    compare(project, output / "application", cases)
    template.write_text("{% csrf_token %}")
    rejected = build(project, tmp / "unsupported-template")
    assert rejected.returncode and "unsupported reachable template tag" in rejected.stderr, rejected.stderr


def check_middleware(project, tmp):
    settings = project / "hello/settings.py"
    original = settings.read_text()
    settings.write_text(original + """
import re
DEBUG = False
ALLOWED_HOSTS = [".example.test", "testserver", "localhost", "127.0.0.1", "[::1]"]
PREPEND_WWW = True
USE_X_FORWARDED_HOST = True
USE_X_FORWARDED_PORT = True
SECURE_PROXY_SSL_HEADER = ("HTTP_X_FORWARDED_PROTO", "https")
SECURE_SSL_REDIRECT = True
SECURE_REDIRECT_EXEMPT = [r"^public/"]
SECURE_HSTS_SECONDS = 3600
SECURE_HSTS_INCLUDE_SUBDOMAINS = True
SECURE_HSTS_PRELOAD = True
DISALLOWED_USER_AGENTS = [re.compile(r"^blocked", re.I)]
MIDDLEWARE = ["django.middleware.security.SecurityMiddleware", "django.middleware.common.CommonMiddleware",
              "django.middleware.clickjacking.XFrameOptionsMiddleware"]
""")
    (project / "hello/urls.py").write_text("""
from django.urls import path
from . import views
urlpatterns = [path("v/", views.address), path("public/", views.address), path("fixed/", views.fixed)]
""")
    (project / "hello/views.py").write_text("""
from django.http import JsonResponse, HttpResponse
from django.views.decorators.common import no_append_slash

def address(request):
    return JsonResponse({"host": request.get_host(), "port": request.get_port(),
                         "secure": request.is_secure(), "scheme": request.scheme, "path": request.get_full_path(True)})

@no_append_slash
def fixed(request):
    return HttpResponse("fixed", headers={"strict-transport-security": "max-age=12"})
""")
    out = tmp / "middleware"
    built = build(project, out)
    assert built.returncode == 0, built.stderr
    secure = {"Host": "www.example.test", "X-Forwarded-Proto": "https, http", "X-Forwarded-Port": "8443"}
    cases = [("GET", path, "", "text/plain", headers) for path, headers in (
        ("/v?q=1", {"Host": "example.test"}), ("/v?x=1+2", {**secure, "Host": "EXAMPLE.test:8080"}),
        ("/v?q=1", secure), ("/v/?q=1", secure), ("/fixed/", secure),
        ("/v/", {**secure, "X-Forwarded-Host": "www.other.example.test:443"}),
        ("/public/?q=1", {"Host": "localhost:8000"}),
    )]
    compare(project, out / "application", cases)
    failures = [("GET", path, "", "text/plain", headers) for path, headers in (
        ("/fixed", secure), ("/v/", {**secure, "User-Agent": "BLOCKED TEST"}),
        ("/v/", {**secure, "Host": "example.test.invalid"}),
    )]
    with server(out / "application") as port:
        for case, expected, status in zip(failures, oracle(project, failures), [404, 403, 400]):
            response = request(port, *case)
            assert response[0] == expected[0] == status
            assert response[-2] == expected[-2], (case, response[-2], expected[-2])
    settings.write_text(original)


def check_catalog(project, binary):
    def django_db(code, directory=project):
        subprocess.run([sys.executable, "-c", "import hello.wsgi\nfrom hello.models import Category, CategoryAlias, Product, Submission\n" + code],
                       cwd=directory, check=True)
    native = project.parent / "native-site"
    shutil.copytree(project, native)
    with server(binary, cwd=native) as port:
        response = request(port, "GET", "/catalog/")
        assert response[0] == 500 and response[2] == "text/plain; charset=utf-8"
        assert bytes.fromhex(response[-1]) == b"Internal Server Error\n"
    subprocess.run([sys.executable, "-m", "django", "migrate", "--run-syncdb", "--settings=hello.settings",
                    "--verbosity=0"], cwd=project, check=True)
    sync = [binary, "migrate", "--run-syncdb"]
    subprocess.run(sync, cwd=native, check=True, env={"PATH": ""})

    def schema(directory):
        with closing(sqlite3.connect(directory / "catalog.sqlite3")) as db:
            return db.execute("SELECT type,name,tbl_name,sql FROM sqlite_master ORDER BY type,name").fetchall()
    assert schema(native) == schema(project)
    with server(binary, cwd=native) as port:
        home = request(port, "GET", "/")
        assert home == oracle(project, [("GET", "/")])[0] and home[0] == 200
        paths = ["/submissions/new/", "/submissions/", "/catalog/", "/api/catalog/", "/feedback/"]
        cases = [("GET", path) for path in paths]
        for case, expected in zip(cases, oracle(project, cases)):
            assert f'href="{case[1]}"'.encode() in bytes.fromhex(home[-1])
            assert request(port, *case) == expected and expected[0] == 200, case
        assert b"No submissions yet." in bytes.fromhex(request(port, "GET", "/submissions/")[-1])
    seed = """
group = Category.objects.create(title="Travel & Leisure", slug="travel")
CategoryAlias.objects.create(category=group, slug="leisure")
Product.objects.create(title="café", stock=None, category=group)
Product.objects.create(title="A", stock=0)
Product.objects.create(title="hidden", available=False, stock=10)
Product.objects.create(title="A", available=False, stock=None)
"""
    for directory in (project, native):
        django_db(seed, directory)
    # Simulate upgrading an installation whose new table has not been created yet.
    with closing(sqlite3.connect(native / "catalog.sqlite3")) as db:
        db.execute("DROP TABLE hello_submission")
        db.commit()
    subprocess.run(sync, cwd=native, check=True, env={"PATH": ""})
    subprocess.run(sync, cwd=native, check=True, env={"PATH": ""})
    assert schema(native) == schema(project)
    django_db("assert Product.objects.count() == 4 and CategoryAlias.objects.count() == 1", native)
    with tempfile.TemporaryDirectory() as broken:
        with closing(sqlite3.connect(Path(broken) / "catalog.sqlite3")) as db:
            db.execute("CREATE VIEW hello_product AS SELECT 1")
            db.commit()
        failed = subprocess.run(sync, cwd=broken, capture_output=True)
        assert failed.returncode and b"hello_product" in failed.stderr, failed
        assert [row[1] for row in schema(Path(broken))] == ["hello_product"]
    form_type = "application/x-www-form-urlencoded"
    submissions = [("POST", "/api/submissions/", text.encode().hex(), form_type) for text in
                   ("title=First&rating=4&category=comment", "title=x&rating=8&category=comment",
                    "title=%E2%98%83ok&rating=5&category=question&notify=on")]
    with server(binary, cwd=native) as port:
        construct = ("POST", "/api/catalog/construct/temporary-category/")
        result = request(port, *construct)
        assert result == oracle(project, [construct])[0], result
        data = json.loads(bytes.fromhex(result[-1]))
        assert data["stock"] == 7 and data["available"] and data["parent"]
        assert "unsaved related object" in data["unsaved"] and "does not exist" in data["missing"]
        reverse = ("GET", "/api/catalog/reverse/")
        observed = request(port, *reverse)
        assert observed == oracle(project, [reverse])[0]
        orders = json.loads(bytes.fromhex(observed[-1]))
        assert orders["reverse"] == orders["forward"][::-1]
        grouped = ("GET", "/api/catalog/groups/2/")
        result = request(port, *grouped)
        assert result == oracle(project, [grouped])[0]
        summary = json.loads(bytes.fromhex(result[-1]))
        assert summary["total"] == {"largest": 2, "groups": 3} and summary["categories"] == [{"slug": "travel", "items": 1}]
        bulk = [("GET", f"/api/catalog/bulk/{pk}/?{params}") for pk, params in (
            (1, ""), (2, "slug=missing&slug=travel"), (3, "slug=travel&slug=travel"),
            (2, "slug=n&" * 999 + "slug=travel"))]
        for case, expected in zip(bulk, oracle(project, bulk)):
            result = request(port, *case)
            assert result == expected, (case[1][:45], result, expected)
        prefetch = ("POST", "/api/catalog/prefetched/travel/")
        result = request(port, *prefetch)
        assert result == oracle(project, [prefetch])[0], result
        assert json.loads(bytes.fromhex(result[-1])) == {"count": 2, "previous": "Travel & Leisure",
                "labels": ["Shared in memory", "Shared in memory"], "fresh": "Changed in DB"}
        related = ("POST", "/api/catalog/related/travel/")
        result = request(port, *related)
        assert result == oracle(project, [related])[0], result
        assert json.loads(bytes.fromhex(result[-1])) == {"before": 1, "after": 2, "matches": ["In memory"], "created_for": "In memory"}
        saved_query = ("POST", "/api/catalog/queryset/transient-query/")
        result = request(port, *saved_query)
        assert result == oracle(project, [saved_query])[0], result
        data = json.loads(bytes.fromhex(result[-1]))
        assert (len(data["snapshot"]), data["cached"], data["fresh"], data["length"], data["refreshed"],
                data["changed"], data["cached_exists"], data["exists"]) == (1, 1, 2, 1, 2, 2, True, False)
        assert data["window"] == data["snapshot"] == [data["retained"]] == [data["first"]]
        snapshots = [("POST", f"/api/catalog/snapshot/{pk}/") for pk in (1, 2)]
        actual = [request(port, *case) for case in snapshots]
        assert actual == oracle(project, snapshots), actual
        assert [json.loads(bytes.fromhex(r[-1])) for r in actual] == [
            {"cached": "Travel & Leisure", "fresh": "Transient", "detached": None, "reattached": 1}, {"cached": None}]
        lookups = [("GET", "/api/catalog/result/" + title + "/") for title in ("absent", "A", "caf%C3%A9")]
        actual = [request(port, *case) for case in lookups]
        assert actual == oracle(project, lookups), actual
        assert [r[0] for r in actual] == [404, 409, 200]
        results = [request(port, *case) for case in submissions]
        assert results == oracle(project, submissions)
        assert [row[0] for row in results] == [201, 422, 201]
        duplicate = submissions[0]
        assert request(port, *duplicate)[0] == oracle(project, [duplicate])[0][0] == 500
        changes = [("POST", f"/api/submissions/{pk}/", (f"title={title}&rating=2&category=comment").encode().hex(), form_type)
                   for pk, title in ((1, "Updated"), (1, "Updated"), (99, "absent"))]
        observed = [request(port, *case) for case in changes]
        assert observed == oracle(project, changes)
        assert [json.loads(bytes.fromhex(r[-1]))["updated"] for r in observed] == [1, 1, 0]
        submitted = [("POST", "/api/model-submissions/", body.encode().hex(), form_type) for body in (
            "title=+native+&rating=7&notify=on", "title=native&rating=2", "title=&rating=no",
            "title=big&rating=9223372036854775808", "title=small&rating=-9223372036854775809",
        )]
        results = [request(port, *case) for case in submitted]
        reference = oracle(project, submitted)
        for actual, expected in zip(results, reference):
            assert actual == expected, (actual, expected)
        assert [r[0] for r in results] == [201, 422, 422, 422, 422]
        upsert = ("POST", "/api/submissions/upsert/review/5/")
        actual = [request(port, *upsert) for _ in range(2)]
        assert actual == oracle(project, [upsert, upsert]), actual
        entries = [json.loads(bytes.fromhex(r[-1])) for r in actual]
        assert [(r["rating"], r["created"], r["notify"]) for r in entries] == [(1, True, True), (5, False, True)]
        assert entries[0]["id"] == entries[1]["id"]
        cleanup = ("DELETE", "/api/submissions/by-title/review/")
        assert request(port, *cleanup) == oracle(project, [cleanup])[0]
        ensure = ("POST", "/api/submissions/ensure/persisted/")
        cases = [ensure, ensure, ("POST", "/api/submissions/ensure/Updated/")]
        actual = [request(port, *case) for case in cases]
        assert actual == oracle(project, cases), actual
        payloads = [json.loads(bytes.fromhex(r[-1])) for r in actual]
        assert [p["created"] for p in payloads] == [True, False, False] and payloads[0]["id"] == payloads[1]["id"]
        cleanup = ("DELETE", "/api/submissions/by-title/persisted/")
        assert request(port, *cleanup) == oracle(project, [cleanup])[0]
        claim_new = ("POST", "/api/submissions/claim/mutable/")
        instance = "/api/submissions/instance/mutable/"
        cases = [claim_new, ("POST", instance), ("DELETE", instance)]
        actual = [request(port, *case) for case in cases]
        assert actual == oracle(project, cases), actual
        assert json.loads(bytes.fromhex(actual[1][-1])) == {"rating": 4, "before": False, "after": True}
        assert json.loads(bytes.fromhex(actual[2][-1])) == {"count": 1, "pk": None}
        temporary = ("POST", "/api/model-submissions/", b"title=discard&rating=2".hex(), form_type)
        assert request(port, *temporary) == oracle(project, [temporary])[0]
        claim = ("POST", "/api/submissions/claim/discard/")
        actual = request(port, *claim)
        assert actual == oracle(project, [claim])[0] and actual[0] == 409, actual
        remove = ("DELETE", "/api/submissions/by-title/discard/")
        removed = [request(port, *remove) for _ in range(2)]
        assert removed == oracle(project, [remove, remove])
        assert [json.loads(bytes.fromhex(r[-1])) for r in removed] == [
            {"deleted": 1, "models": {"hello.Submission": 1}}, {"deleted": 0, "models": {}}]
        edits = [("POST", "/api/model-submissions/3/" + query, body.encode().hex(), form_type) for query, body in (
            ("", "title=native&rating=3"), ("", "title=Updated&rating=1"),
            ("?preview=1", "title=preview&rating=2"), ("", "title=final&rating=4&notify=on"),
        )]
        result = [request(port, *case) for case in edits]
        assert result == oracle(project, edits)
        assert [r[0] for r in result] == [200, 422, 200, 200]
        reserve = [("POST", "/api/catalog/3/reserve/" + units + "/") for units in ("3", "4", "8", "9999999999999999999999999")]
        result = [request(port, *case) for case in reserve]
        assert result == oracle(project, reserve)
        assert [json.loads(bytes.fromhex(r[-1]))["reserved"] for r in result] == [1, 1, 0, 0]
        def form_request(method, path, data=""):
            case = (method, path, data.encode().hex(), form_type)
            actual = request(port, *case)
            expected, = oracle(project, [case])
            assert actual == expected, (method, path, actual, expected)
            return actual
        new = "/submissions/new/"
        assert form_request("GET", new)[0] == 200
        assert form_request("POST", new, "title=Updated&rating=2")[0] == 200
        for verb in ("DELETE", "POST"):
            saved = form_request("POST", new, "title=web+%26+form&rating=2&notify=on")
            assert saved[0] == 302
            location = saved[4]
            listing = bytes.fromhex(form_request("GET", "/submissions/")[-1])
            assert f'<a href="{location}">web &amp; form</a>'.encode() in listing
            assert b'web &amp; form' in bytes.fromhex(form_request("GET", location)[-1])
            assert form_request("POST", location, "title=%3Cedit%3E&rating=no")[0] == 200
            assert form_request("POST", location, "title=%3Cedit%3E&rating=4")[4] == location
            confirmation = location + "delete/"
            assert b"&lt;edit&gt;" in bytes.fromhex(form_request("GET", confirmation)[-1])
            assert form_request(verb, confirmation)[4] == "/"
            assert request(port, "GET", location)[0] == oracle(project, [("GET", location)])[0][0] == 404
        patch = ("POST", "/api/submissions/batch-revisions/batch-patch/")
        result = request(port, *patch)
        assert result == oracle(project, [patch])[0], result
        assert json.loads(bytes.fromhex(result[-1])) == {"updated": [[3, True], [4, False]], "affected": 2, "rollback": True}
        batch = ("POST", "/api/submissions/batch/batch-ok/")
        result = request(port, *batch)
        assert result == oracle(project, [batch])[0], result
        data = json.loads(bytes.fromhex(result[-1]))
        assert data["ids"][0] == data["updated"] and data["ignored"] is None and data["ratings"] == [5, 2]
        for directory in (project, native):
            django_db('Submission.objects.create(title="batch-fail-b", rating=3)', directory)
        failed = ("POST", "/api/submissions/batch/batch-fail/")
        result = request(port, *failed)
        assert result == oracle(project, [failed])[0] and result[0] == 409
        for directory in (project, native):
            django_db('assert not Submission.objects.filter(title="batch-fail").exists()', directory)
            django_db('Submission.objects.filter(title__startswith="batch-").delete()', directory)
        hooks = [("POST", "/api/submissions/on-commit/" + path) for path in ("hook-ok/", "hook-cancel/?cancel=1")]
        actual = [request(port, *case) for case in hooks]
        assert actual == oracle(project, hooks), actual
        assert [json.loads(bytes.fromhex(row[-1])) for row in actual] == [
            ["hook-ok-immediate", "hook-ok-first", "hook-ok-second", "hook-ok-last"], ["hook-cancel-immediate"]]
        transactions = [("POST", "/api/submissions/atomic/" + path) for path in
                        ("failed/?outer=1", "skipped/?inner=1", "complete/")]
        actual = [request(port, *case) for case in transactions]
        reference = oracle(project, transactions)
        assert [a[0] for a in actual] == [r[0] for r in reference] == [500, 200, 200], actual
        assert actual[1:] == reference[1:]
        options = [("POST", "/api/submissions/atomic-options/" + tail) for tail in
                   ("durable-ok/", "durable-fail/?cancel=1")]
        actual = [request(port, *case) for case in options]
        assert actual == oracle(project, options), actual
        assert [row[0] for row in actual] == [200, 409]
    for directory in (project, native):
        django_db('Submission.objects.filter(title__startswith="hook-").delete()', directory)
        django_db('assert list(Submission.objects.filter(title__startswith="durable-").order_by("pk").values_list("title", flat=True)) == ["durable-ok", "durable-ok-child"]', directory)
        django_db('Submission.objects.filter(title__startswith="durable-").delete()', directory)
    for directory in (project, native):
        django_db('assert list(Submission.objects.filter(title__in=["failed", "failed-child", "skipped", "skipped-child", "complete", "complete-child"]).order_by("pk").values_list("title", flat=True)) == ["skipped", "complete", "complete-child"]', directory)
        django_db('Submission.objects.filter(title__in=["skipped", "complete", "complete-child"]).delete()', directory)
    for directory in (project, native):
        django_db("assert Product.objects.get(pk=3).stock == 3", directory)
        django_db('assert list(Submission.objects.order_by("pk").values_list("pk", "title", "rating", "notify")) '
                  '== [(1, "Updated", 2, False), (2, "☃ok", 5, True), (3, "final", 4, True)]', directory)
    cases = [("GET", "/api/catalog/"), ("GET", "/api/catalog/1/"), ("GET", "/api/catalog/3/")]
    django_db(r'Product.objects.filter(pk=4).update(title="100%_\\discount")')
    cases += [("GET", "/api/catalog/lookup/" + title + "/") for title in ("absent", "caf%C3%A9", "hidden")]
    cases += [("GET", "/api/catalog/selection/?" + query) for query in
              ("", "title=A&title=caf%C3%A9&title=A", "title=", "title=%22%27%5C&title=absent")]
    cases += [("GET", f"/api/catalog/categories/{n}/") for n in (1, 2, 5, 10**40)]
    cases += [("GET", f"/api/catalog/window/{lo}/{hi}/") for lo, hi in ((0, 1), (1, 3), (2, 2), (4, 2), (3, 100))]
    cases += [("GET", f"/api/catalog/at/{i}/") for i in (0, 3, 4)]
    cases += [("GET", f"/api/catalog/range/{lo}/{hi}/?title={term}") for lo, hi, term in
              ((0, 0, "a"), (0, 3, "CAF%C3%A9"), (3, 1, "%25"), (0, 5, "100%25_%5Cdiscount"))]
    cases += [("GET", f"/api/catalog/iteration/{n}/?{query}") for n in (1, 5) for query in ("", "skip=A", "stop=hidden", "html=1")]
    cases += [("GET", f"/api/catalog/predicates/{n}/?title={title}") for n in (0, 1, 3, 10**40) for title in ("A", "caf%C3%A9")]
    cases += [("GET", f"/api/catalog/groups/{n}/") for n in (0, 2, 3, 10**40)]
    cases += [("GET", f"/api/catalog/summary/{n}/") for n in (0, 2, 4, 5, 10**40)]
    cases += [("GET", f"/api/catalog/totals/{n}/") for n in (1, 2, 4, 5, 10**40)]
    cases += [("GET", f"/api/catalog/{pk}/projection/") for pk in (1, 2, 3, 999)]
    cases += [("GET", "/api/catalog/matches/?q=" + term) for term in
              ("", "A", "a", "%25", "_", "%5C", "100%25_", "absent", "caf%C3%A9", "CAF%C3%89")]
    cases += [("GET", route) for route in ("/api/classification/1/", "/api/classification/2/", "/api/category/travel/", "/api/category/missing/")]
    cases += [("GET", "/browse/" + q) for q in ("", "?page=1&page=2", "?page=last", "?page=+1", "?page=%D9%A2")]
    cases += [("GET", "/catalog/"), ("GET", "/catalog/1/"), ("HEAD", "/catalog/2/"), ("POST", "/catalog/")]
    cases += [("GET", "/api/inventory/" + title + "/") for title in ("A", "absent", "hidden", "caf%C3%A9", "%27%20OR%201%3D1")]
    with server(binary, cwd=project) as port:
        for case, expected in zip(cases, oracle(project, cases)):
            actual = request(port, *case)
            assert actual == expected, (case, actual, expected)
        for pk in (1, 3, 999):
            case = ("GET", f"/api/catalog/shortcuts/{pk}/")
            actual = request(port, *case)
            expected, = oracle(project, [case])
            assert actual == expected if pk == 1 else actual[0] == expected[0] == 404
        for page in ("zero", "0", "3", "-2"):
            case = ("GET", "/browse/?page=" + page)
            assert request(port, *case)[0] == oracle(project, [case])[0][0] == 404
        for pk in ("5", "9999999999999999999999999"):
            case = ("GET", f"/api/catalog/{pk}/")
            assert request(port, *case)[0] == oracle(project, [case])[0][0] == 404
        django_db('Product.objects.filter(pk=1).update(title="changed", stock=9)')
        updated = request(port, *cases[1])
        assert updated == oracle(project, [cases[1]])[0]
        assert json.loads(bytes.fromhex(updated[-1]))["title"] == "changed"
        removal = ("DELETE", "/api/categories/travel/")
        expected = oracle(project, [removal, removal])
        django_db('group=Category.objects.create(title="Travel & Leisure", slug="travel"); CategoryAlias.objects.create(category=group, slug="leisure"); Product.objects.filter(pk=1).update(category=group)')
        observed = [request(port, *removal) for _ in range(2)]
        assert observed == expected, (observed, expected)
        assert json.loads(bytes.fromhex(observed[0][-1])) == {"deleted": 2, "models": {"hello.CategoryAlias": 1, "hello.Category": 1}}
        django_db('assert Product.objects.get(pk=1).category_id is None and not CategoryAlias.objects.exists()')
        django_db('Product.objects.bulk_create([Product(title="duplicate") for _ in range(21)])')
        capped = ("GET", "/api/catalog/result/duplicate/")
        actual = request(port, *capped)
        assert actual == oracle(project, [capped])[0] and actual[0] == 409
        assert json.loads(bytes.fromhex(actual[-1])) == {
            "error": "get() returned more than one Product -- it returned more than 20!"}
        django_db("Product.objects.all().delete()")
        for case in [("GET", "/catalog/"), ("GET", "/browse/")]:
            assert request(port, *case) == oracle(project, [case])[0]


def check_static_folder(binary):
    with tempfile.TemporaryDirectory() as tmp:
        parent = Path(tmp)
        root = parent / "assets"
        root.mkdir()
        env = dict(os.environ, DJANGO_STATIC_DIR=str(root))
        with server(binary, env=env) as port:
            url = "/assets/catalog.css"
            assert request(port, "GET", url)[0] == 404
            css = root / "catalog.css"
            css.write_bytes(b"body { color: navy }")
            first = request(port, "GET", url)
            assert first[0] == 200 and first[2] == "text/css" and first[7][5] == "no-store"
            assert bytes.fromhex(first[-1]) == css.read_bytes()
            css.write_bytes(b"body { color: teal }")
            refreshed = request(port, "GET", url, headers={"If-Modified-Since": "Tue, 19 Jan 2038 03:14:07 GMT"})
            assert refreshed[0] == 200 and bytes.fromhex(refreshed[-1]) == css.read_bytes()
            conn = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
            try:
                conn.request("HEAD", url)
                head = conn.getresponse()
                assert head.status == 200 and int(head.getheader("Content-Length")) == css.stat().st_size
                assert not head.read()
            finally:
                conn.close()
            nested = root / "icons"
            nested.mkdir()
            icon = nested / "new icon.png"
            icon.write_bytes(bytes(range(256)) * 400)
            png = request(port, "GET", "/assets/icons/new%20icon.png")
            assert png[2] == "image/png" and bytes.fromhex(png[-1]) == icon.read_bytes()
            css.unlink()
            assert request(port, "GET", url)[0] == 404
            outside = parent / "private.txt"
            outside.write_text("outside the static folder")
            (root / "linked").symlink_to(parent, target_is_directory=True)
            css.symlink_to(outside)
            for path in (url, "/assets/linked/private.txt", "/assets/icons/"):
                assert request(port, "GET", path)[0] == 404
            assert request(port, "GET", "/assets/%2e%2e/private.txt")[0] == 400
            assert request(port, "GET", "/")[0] == 200
        invalid = subprocess.run([binary, "127.0.0.1:0"], capture_output=True, timeout=5,
                                 env=dict(env, DJANGO_STATIC_DIR=str(outside)))
        assert invalid.returncode and b"DJANGO_STATIC_DIR" in invalid.stderr


def check(binary):
    check_static_folder(binary)
    compare(PROJECT, binary, [("GET", "/api/token/01234567-89ab-cdef-8123-456789abcdef/")] +
            [("POST", "/api/label/", body.encode().hex(), "application/json") for body in
             ('{"name":" café "}', '{"name":4}', '{}', '[]', 'null', '{')])
    compare(PROJECT, binary, [("GET", "/api/preferred/")] +
            [("GET", "/api/preferred/", "", "text/plain", {"Accept": value}) for value in (
             "*/*", "", "application/json, text/html", "text/*;q=.9, text/html;q=.1, application/json;q=.8",
             "text/plain;format=flowed;q=0.8, */*;q=0.2", "text/html;q=0", "text/plain;format=fixed",
             "badtype, image/png;q=1", "application/json;q=bad", "text/html;q=.0001", 'text/html;q=" 0.1 ", application/json;q=.8', "text/html;q=0.0_1,application/json;q=.3", "text/plain;FORMAT=flowed")])
    compare(PROJECT, binary, [("GET", "/cacheable/" + query) for query in ("", "?vary=*", "?vary=accept,%20X-Test", "?vary=")] + [("POST", "/cacheable/")])
    compare(PROJECT, binary, [(method, "/revisions/r1/" + query, "", "text/plain", headers)
        for method, query, headers in (
            ("GET", "", {}), ("HEAD", "", {"If-None-Match": '"r1"'}),
            ("GET", "", {"If-None-Match": 'bad, W/"r1"'}), ("POST", "", {"If-None-Match": "*"}),
            ("GET", "", {"If-Match": 'W/"r1"'}), ("POST", "", {"If-Match": '"r1"'}),
            ("GET", "?tag=W%2F%22v%22", {"If-Match": '"v"'}), ("GET", "", {"If-Match": "*", "If-None-Match": "*"}),
            ("GET", "", {"If-Unmodified-Since": "Sun, 06 Nov 1994 08:49:37 GMT"}),
            ("GET", "", {"If-Unmodified-Since": "invalid", "If-Modified-Since": "Sun, 06 Nov 1994 08:49:37 GMT"}),
        )])
    compare(PROJECT, binary, [(method, "/old/items/007/caf%C3%A9/?a=1&a=%2F") for method in
                              ("GET", "HEAD", "POST", "PATCH", "OPTIONS", "TRACE")] +
            [("GET", "/old/label/%E2%98%83%20ice/?ignored=1"), ("GET", "/old/removed/")])
    for query in ("", "z=1&a=&z=2", "x=%26&=empty&%E2%98%83=v&x=+"):
        compare(PROJECT, binary, [("GET", "/api/parameters/?" + query),
                                  ("POST", "/api/parameters/", query.encode().hex(), "application/x-www-form-urlencoded")])
    json_samples = [b"null", b"-0", b"1.0e23", b"NaN", b"-Infinity", b"9223372036854775808123456789",
                    b'{"first":0,"second":[],"first":{"x":[true,false]}}', b'"\\ud83d\\ude03"',
                    b'false null', b'-', b'{"x":}', b'[1,]', b'1e+', b'1.' , b'{"a":1,}', b'\xff']
    for enc in ("utf-8-sig", "utf-16", "utf-16-be", "utf-32", "utf-32-be"):
        json_samples.append('["café", -0.125]'.encode(enc))
    compare(PROJECT, binary, [("POST", "/api/json/", body.hex(), "application/json") for body in json_samples])
    compare(PROJECT, binary, [("GET", "/api/formatted/?q=caf%C3%A9"), ("GET", "/api/formatted/")])
    asset = "/assets/site%20style.css"
    compare(PROJECT, binary, [("GET", asset), ("HEAD", asset), ("GET", "/assets/./site%20style.css")] +
            [("GET", asset, "", "text/plain", {"If-Modified-Since": date}) for date in
             ("Thu, 01 Jan 1970 00:00:00 GMT", "Tue, 19 Jan 2038 03:14:07 GMT", "Sun Nov  6 08:49:37 1994",
              "Sunday, 06-Nov-94 08:49:37 GMT", "not a date", "Wed, 31 Feb 2099 00:00:00 GMT")])
    cookies = {"Cookie": r'color=old; color="blue\054green"; flag; =last'}
    compare(PROJECT, binary, [(method, "/preferences/" + query, "", "text/plain", cookies)
                             for method, query in (("GET", ""), ("GET", "?color=blue%3B+%22caf%C3%A9%22"),
                                                   ("GET", "?label=%E2%98%83"), ("GET", "?label=long+ascii+prefix+%E2%98%83"), ("DELETE", ""))])
    compare(PROJECT, binary, [("GET", "/api/address/?a=1&a=2", "", "text/plain", {"Host": "LOCALHOST.:8055"}),
                              ("GET", "/api/search?q=a%2Fb"), ("HEAD", "/page/7/caf%C3%A9"),
                              ("GET", "/items/0001/blue"), ("GET", "/api/address?x=1+%26z")])
    with server(binary) as port:
        for case, expected in [(("GET", "/api/search/", "", "text/plain", {"Host": "outside.example"}), 400),
                               (("POST", "/api/submissions"), 500)]:
            assert request(port, *case)[0] == oracle(PROJECT, [case])[0][0] == expected
    form_type = "application/x-www-form-urlencoded"
    compare(PROJECT, binary, [("GET", "/feedback/"), ("HEAD", "/feedback/"), ("OPTIONS", "/feedback/"),
                              ("DELETE", "/feedback/"), ("PUT", "/feedback/")] +
            [("POST", "/feedback/", body.encode().hex(), form_type) for body in (
                "", "msg-title=%3C%26%22&msg-rating=oops&msg-category=%27%3Cbad%3E&msg-notify=on",
                "msg-title=Hello&msg-rating=4&msg-category=comment")])
    compare(PROJECT, binary, [("GET", "/feedback/layouts/"), ("POST", "/feedback/layouts/"),
                              ("POST", "/feedback/layouts/", b"rating=2&category=x%3Cy&title=x".hex(), form_type)])
    with tempfile.TemporaryDirectory() as empty_dir:
        # This read must work without opening a database.
        with server(binary, cwd=empty_dir) as port:
            empty = ("GET", "/api/catalog/empty/")
            observed = request(port, *empty)
            assert observed == oracle(PROJECT, [empty])[0], observed
            assert json.loads(bytes.fromhex(observed[-1])) == {
                "count": 0, "exists": False, "missing": True, "titles": [], "aggregate": {"rows": 0, "stock": 17}}
            assert not (Path(empty_dir) / "catalog.sqlite3").exists()
    feedback = ["", "title=+ok+&rating=3.00&notify=0&category=question", "title=x&rating=6&category=no",
                "title=a%00&rating=wrong&notify=false&category=comment", "title=" + "x" * 41 + "&rating=0"]
    compare(PROJECT, binary, [("POST", "/api/feedback/", body.encode().hex(), form_type) for body in feedback])
    boundary = "form-boundary"
    def part(name, value, extra=""):
        return (f'--{boundary}\r\nContent-Disposition: form-data; name="{name}"{extra}\r\n\r\n'.encode() +
                value + b"\r\n")
    multipart = (part("title", "café".encode()) + part("tag", b"c25vdw==", "\r\nContent-Transfer-Encoding: base64") +
                 part("tag", b"two") + part("title", b"not a form value", '; filename="sample.txt"') +
                 f"--{boundary}--\r\n".encode())
    def uploaded(filename, data, headers=""):
        return (f'--{boundary}\r\nContent-Disposition: form-data; name="attachment"; filename="{filename}"\r\n'
                f'Content-Type: application/octet-stream\r\n{headers}\r\n'.encode() + data + b"\r\n")
    end = f"--{boundary}--\r\n".encode()
    mime = f"multipart/form-data; boundary={boundary}"
    for parts in (uploaded("../café&amp;.bin", b"\x00\xffabc"),
                  uploaded("first.txt", b"first") + uploaded("other&#x2f;last.bin", b"AP8=", "Content-Transfer-Encoding: base64\r\n"),
                  uploaded("z" * 280 + ".txt", b""), uploaded("&#x20AC;blue", b"blue")):
        compare(PROJECT, binary, [("POST", route, (parts + end).hex(), mime) for route in ("/api/upload/", "/api/upload/raw/", "/api/upload/batch/")])
    compare(PROJECT, binary, [("POST", "/api/upload/batch/", end.hex(), mime),
                              ("POST", "/api/form/", "78", "text/plain; z=first; a=two; z=last")])
    compare(PROJECT, binary, [("POST", "/api/upload/", (uploaded("..", b"ignore") + end).hex(), mime)])
    compare(PROJECT, binary, [("POST", "/api/form/", multipart.hex(), f'multipart/form-data; boundary="{boundary}"')])
    compare(PROJECT, binary, [("GET", "/"), ("HEAD", "/"), ("POST", "/?a=1"),
                              ("GET", "/items/0007/blue-widget/"),
                              ("GET", "/api/items/0007/caf%C3%A9%20%F0%9F%8C%8D/"),
                              ("POST", "/api/items/98765432109876543210/%22%5C/"),
                              ("GET", "/api/search/"),
                              ("GET", "/api/search/?q=one&q=two+words&tag=a%2Bb&tag=&tag=%F0%9F%8C%8D"),
                              ("POST", "/api/search/?page=&q=%FF&tag=x%26y%3Dz&tag=semi;colon"),
                              ("POST", "/api/echo/", "00ff0a80"),
                              ("PUT", "/api/echo/", "c3a9", "text/plain"),
                              ("POST", "/api/echo/"),
                              ("POST", "/api/form/", b"title=caf%C3%A9&tag=1&tag=&tag=2".hex(), "application/x-www-form-urlencoded"),
                              ("POST", "/api/form/", b"title=data".hex(), 'Application/X-Www-Form-Urlencoded; charset="UTF-8"'),
                              ("POST", "/api/form/", b"title=x".hex(), "application/x-www-form-urlencoded; charset=not-a-codec"),
                              ("PUT", "/api/form/", b"title=x".hex(), "application/x-www-form-urlencoded"),
                              ("POST", "/api/form/", b"{}".hex(), "application/json"),
                              ("GET", "/api/search/?q=%E9", "", "", {"Content-Type": "text/plain; charset=latin1"}),
                              ("GET", "/api/search/?q=%C0", "", "", {"Content-Type": "text/plain; charset=cp1251"}),
                              ("DELETE", "/api/echo/"),
                              ("GET", "/page/0007/%3C%26%3E%22%27/"),
                              ("GET", "/page/12/sample/?tag=one&tag=%3Ctwo%3E"),
                              ("HEAD", "/page/8/caf%C3%A9/"),
                              ("GET", "/about/"),
                              ("HEAD", "/api/items/2/second/")])
    with server(binary) as port:
        assert request(port, "GET", "/missing")[0] == 404
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        project = tmp / "site"
        shutil.copytree(PROJECT / "hello", project / "hello", ignore=shutil.ignore_patterns("__pycache__"))
        check_catalog(project, binary)
        (project / "hello/urls.py").write_text("""
from django.urls import path
from .views import index, binary, json_view, unused
urlpatterns = [path("live/", index), path("raw/", binary), path("raw/", unused), path("json/", json_view)]
""")
        views = project / "hello/views.py"
        views.write_text("""
from django.http import HttpResponse as Reply, JsonResponse as Json
from .helpers import label

def index(request):
    if request.method == "POST":
        return Reply(label(request.path), status=201, headers={"X-View": "app"},
                     content_type="text/plain; charset=iso-8859-1")
    return Reply(request.method + request.path_info)

def binary(request):
    return Reply(b"\\x00\\xff", content_type="application/octet-stream", headers={"x-frame-options": "SAMEORIGIN", "Referrer-Policy": "origin"})

def json_view(request):
    if request.method == "POST":
        return Json(data=request.path, safe=False, content_type="application/problem+json")
    body = [request.method, (None, True, False), {7: "café", "nested": []},
            2 * [request.method], "☃" * 3, (request.method,) * 2, ["none"] * -2]
    return Json(body, safe=False, status=201, headers={"X-View": "json"})

def unused():
    import ctypes
    return ctypes.sizeof(ctypes.c_int)
""")
        (project / "hello/helpers.py").write_text('def label(path):\n    return "café " + path\n')
        output = tmp / "out"
        built = build(project, output)
        assert built.returncode == 0, built.stderr
        manifest = json.loads((output / "application.json").read_text())
        assert [r["path"] for r in manifest["routes"]] == ["/live/", "/raw/", "/json/"]
        assert set(manifest["functions"]) == {"hello.views.index", "hello.helpers.label", "hello.views.binary",
                                              "hello.views.json_view"}
        compare(project, output / "application", [("GET", "/live/"), ("POST", "/live/?q=a"),
                ("GET", "/%72aw/"), ("HEAD", "/raw/"), ("HEAD", "/live/"),
                ("GET", "/json/"), ("POST", "/json/")])
        # An indirect call in a reachable view must produce a build diagnostic.
        views.write_text(views.read_text().replace("return Reply(request.method + request.path_info)",
                                                   'return globals()["Reply"](request.path)'))
        rejected = build(project, tmp / "rejected")
        assert rejected.returncode != 0 and "unsupported reachable expression" in rejected.stderr, rejected
        assert not (tmp / "rejected/application").exists()
        (project / "hello/urls.py").write_text('from django.urls import path\nfrom .views import bad\nurlpatterns=[path("", bad)]')
        for expression, message in [
            ('JsonResponse([request.method])', "dict or safe=False"),
            ('JsonResponse({}, json_dumps_params={"default": 4})', "unsupported json_dumps_params"),
            ('JsonResponse({}, encoder=str)', "custom JsonResponse encoders"),
        ]:
            views.write_text(f"from django.http import JsonResponse\ndef bad(request):\n    return {expression}\n")
            rejected = build(project, tmp / "invalid-json")
            assert rejected.returncode and message in rejected.stderr, rejected.stderr
            assert not (tmp / "invalid-json/application").exists()
        check_converters(project, tmp)
        check_responses(project, tmp)
        check_templates(project, tmp)
        check_middleware(project, tmp)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    check(parser.parse_args().binary.resolve())
    print("Django application HTTP comparisons passed")
