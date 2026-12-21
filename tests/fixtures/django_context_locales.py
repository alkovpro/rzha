import sys
from contextvars import Context, ContextVar, copy_context
from restore import _restore_context, _Storage
from languages import to_language

language = ContextVar("locale", default="en")
route = ContextVar("request")

def save(locale, path):
    language.set(to_language(locale))
    route.set(_Storage(-1, path))
    return copy_context()

def request(locale, path, mode):
    outer = language.set("root")
    before = copy_context()
    child = before.copy() if mode < 2 else Context()
    saved = child.run(save, locale, path)
    if mode == 1 or mode == 3:
        _restore_context(saved)
    request_data = route.get(None)
    if request_data is None:
        visible = None
    else:
        visible = (request_data.data, request_data.thread_id != -1)
    print((path, mode, language.get(), before[language], child[language], visible))
    language.reset(outer)

def run(data):
    for row in data.splitlines():
        path, locale = row.split("|")
        for mode in range(4):
            Context().run(request, locale, path, mode)

run(sys.stdin.read())
