"""Render singular UTF-8 messages from a revision-zero GNU catalog on stdin."""

import sys
from mo_catalog import read_catalog
from django.utils.translation.trans_real import TranslationCatalog


def render(data, args):
    catalog = TranslationCatalog()
    catalog._catalogs = [read_catalog(data, False)]
    params = {}
    i = 0
    while i < len(args) and args[i] != "--":
        key, raw = args[i].split("=", 1)
        if raw.startswith("i:"):
            params[key] = int(raw[2:])
        else:
            params[key] = raw
        i += 1
    for msgid in args[i + 1 :]:
        result = catalog.get(msgid, msgid)
        result %= params
        print(result)


render(sys.stdin.buffer.read(), sys.argv[1:])
