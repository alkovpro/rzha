"""Compare compiled catalog requests to Django on isolated PostgreSQL schemas."""
from contextlib import ExitStack
import os
from pathlib import Path
import subprocess
import sys
from urllib.parse import urlencode
from uuid import uuid4

import psycopg
from psycopg import sql
from django_application import PROJECT, check_static_folder, oracle, request, server

def check(binary):
    check_static_folder(binary)
    env = dict(os.environ, DJANGO_SETTINGS_MODULE="hello.settings_postgres")
    host = env.get("PGHOST", "127.0.0.1")
    database = env.get("PGDATABASE", "django_hello")
    with psycopg.connect(host=host, dbname=database, autocommit=True) as admin, ExitStack() as stack:
        def schema():
            name = "catalog_test_" + uuid4().hex
            admin.execute(sql.SQL("CREATE SCHEMA {}").format(sql.Identifier(name)))
            stack.callback(admin.execute, sql.SQL("DROP SCHEMA {} CASCADE").format(sql.Identifier(name)))
            return name, dict(env, PGHOST=host, PGDATABASE=database, PGOPTIONS="-c search_path=" + name)

        native, native_env = schema()
        reference, reference_env = schema()
        subprocess.run([sys.executable, PROJECT / "manage.py", "migrate", "--run-syncdb", "--verbosity=0"],
                       env=reference_env, check=True)
        native_env["PATH"] = ""
        sync = [binary, "migrate", "--run-syncdb"]
        subprocess.run(sync, env=native_env, check=True)
        title = 'Tea & "<cups>" ? 雪'
        def post(path="/catalog/new/", **fields):
            return ("POST", path, urlencode(fields).encode().hex(), "application/x-www-form-urlencoded")

        with server(binary, env=native_env) as port:
            def compare(case, status):
                actual = request(port, *case)
                expected, = oracle(PROJECT, [case], env=reference_env)
                assert actual == expected and actual[0] == status, (case, actual, expected)
                return actual

            css = compare(("GET", "/assets/catalog.css"), 200)
            assert css[2].startswith("text/css") and bytes.fromhex(css[-1])
            for path in ("/", "/catalog/"):
                assert b'href="/catalog/new/"' in bytes.fromhex(compare(("GET", path), 200)[-1])
            form = bytes.fromhex(compare(("GET", "/catalog/new/"), 200)[-1])
            assert b'name="title"' in form and b'name="stock"' in form
            invalid = bytes.fromhex(compare(post(title="", stock="abc"), 200)[-1])
            assert b"This field is required" in invalid and b"Enter a whole number" in invalid
            for available in (True, False):
                case = post(title=title, stock="7", **({"available": "on"} if available else {}))
                saved = compare(case, 302)
                detail = saved[4]
                assert detail.startswith("/catalog/") and detail.endswith("/")
                page = bytes.fromhex(compare(("GET", detail), 200)[-1])
                assert b"Tea &amp; &quot;&lt;cups&gt;&quot;" in page and b"<dt>Stock</dt><dd>7</dd>" in page
                assert (b">Available<" if available else b">Unavailable<") in page
                listing = bytes.fromhex(compare(("GET", "/catalog/"), 200)[-1])
                assert f'href="{detail}"'.encode() in listing
                if available:
                    first = detail

            edit, delete = detail + "edit/", detail + "delete/"
            for link in (edit, delete):
                assert f'href="{link}"'.encode() in page
            edit_form = bytes.fromhex(compare(("GET", edit), 200)[-1])
            assert b"Save changes" in edit_form and b'value="7"' in edit_form
            errors = bytes.fromhex(compare(post(edit, title="", stock="x"), 200)[-1])
            assert b"This field is required" in errors and b"Enter a whole number" in errors
            assert bytes.fromhex(compare(("GET", detail), 200)[-1]) == page

            changed = 'Revised <tea>'
            saved = compare(post(edit, title=changed, stock="0", available="on"), 302)
            assert saved[4] == detail
            revised = bytes.fromhex(compare(("GET", detail), 200)[-1])
            assert b"Revised &lt;tea&gt;" in revised and b"<dd>0</dd>" in revised and b">Available<" in revised
        subprocess.run(sync, env=native_env, check=True)
        with server(binary, env=native_env) as port:
            assert bytes.fromhex(compare(("GET", detail), 200)[-1]) == revised
            confirmation = bytes.fromhex(compare(("GET", delete), 200)[-1])
            assert b"Revised &lt;tea&gt;" in confirmation and f'href="{detail}">Cancel'.encode() in confirmation
            assert bytes.fromhex(compare(("GET", detail), 200)[-1]) == revised
            assert compare(post(delete), 302)[4] == "/catalog/"
            listing = bytes.fromhex(compare(("GET", "/catalog/"), 200)[-1])
            assert f'href="{detail}"'.encode() not in listing and f'href="{first}"'.encode() in listing
            for case in (("GET", detail), ("GET", edit), ("GET", delete), post(delete)):
                # Django's DEBUG 404 body includes a traceback and the local environment.
                assert request(port, *case)[0] == oracle(PROJECT, [case], env=reference_env)[0][0] == 404
        for name in (native, reference):
            query = sql.SQL("SELECT title, stock, available FROM {}.hello_product ORDER BY id").format(sql.Identifier(name))
            assert admin.execute(query).fetchall() == [(title, 7, True)]
    print("PostgreSQL product create, edit, validation, confirmation, delete, and persistence matched Django.")

if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve())
