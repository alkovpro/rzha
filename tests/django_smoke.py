import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/django_hello"))
os.environ["DJANGO_SETTINGS_MODULE"] = "hello.settings"
import django
from django.test import Client

django.setup()
response = Client().get("/")
assert response.status_code == 200
assert b'href="/submissions/new/"' in response.content
assert response["Content-Type"].startswith("text/html")
print("Django request: 200 HTML landing page")
