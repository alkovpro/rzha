"""Emit the Django view's catalog and plural expression from UTF-8 MO files."""

import json
import sys
from django.utils.translation.trans_real import TranslationCatalog
from django.views.i18n import JavaScriptCatalog
from mo_catalog import read_catalog


class Translation:
    def __init__(self, data):
        self._catalog = TranslationCatalog()
        self._catalog._catalogs = [read_catalog(data, True)]
        self._fallback = None


def export(args):
    if args:
        primary = Translation(open(args[0], "rb").read())
    else:
        primary = Translation(sys.stdin.buffer.read())
    tail = primary
    for path in args[1:]:
        child = Translation(open(path, "rb").read())
        tail._fallback = child
        tail = child
    view = JavaScriptCatalog()
    view.translation = primary
    return {"catalog": view.get_catalog(), "plural": view.get_plural()}


print(json.dumps(export(sys.argv[1:])))
