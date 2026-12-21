from pathlib import Path

SECRET_KEY = "development-only-hello-world"
DEBUG = True
ALLOWED_HOSTS = ["localhost", "127.0.0.1", "testserver"]
ROOT_URLCONF = "hello.urls"
INSTALLED_APPS = ["hello"]
DEFAULT_AUTO_FIELD = "django.db.models.AutoField"
DATABASES = {"default": {"ENGINE": "django.db.backends.sqlite3", "NAME": "catalog.sqlite3"}}
MIDDLEWARE = ["django.middleware.security.SecurityMiddleware",
              "django.middleware.clickjacking.XFrameOptionsMiddleware",
              "django.middleware.common.CommonMiddleware"]
TEMPLATES = [{"BACKEND": "django.template.backends.django.DjangoTemplates",
              "OPTIONS": {"context_processors": ["django.template.context_processors.request",
                                                 "django.template.context_processors.static",
                                                 "django.template.context_processors.media"]},
              "DIRS": [Path(__file__).parent / "templates"]}]

STATIC_URL = "/assets/"
MEDIA_URL = "/media/"
STATIC_ROOT = Path(__file__).parent / "assets"
