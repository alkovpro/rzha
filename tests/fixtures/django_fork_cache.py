import sys
from posix import fork, register_at_fork, waitpid, _exit
from cache_backend import make_cache

cache = make_cache()


def prepare():
    cache.set("worker", "prepared", version=1)


def in_child():
    assert cache.get("worker", None, version=1) == "prepared"
    cache.set("worker", "child", version=1)


def in_parent():
    assert cache.get("worker", None, version=1) == "prepared"
    cache.set("worker", "parent", version=1)


def compare(cache_key, start, delta, missing):
    worker = cache.get("worker", None, version=1)
    version = cache.version if start is None else start
    if not missing:
        cache.set(cache_key, worker, version=version)
    try:
        result = cache.incr_version(cache_key, delta, version=start)
    except ValueError as error:
        result = str(error)
    old = cache.get(cache_key, None, version=version)
    new = cache.get(cache_key, None, version=version + delta)
    print((worker, result, old, new))
    cache.delete(cache_key, version=version + delta)


def run(data):
    for row in data.splitlines():
        key, start, delta, missing = row.split("\t")
        version = None if start == "default" else int(start)
        compare(key, version, int(delta), missing == "1")


def workers(data):
    pid = fork()
    if pid == 0:
        run(data)
        sys.stdout.flush()
        _exit(0)
    assert waitpid(pid, 0) == (pid, 0)
    run(data)


register_at_fork(before=prepare, after_in_child=in_child, after_in_parent=in_parent)
workers(sys.stdin.read())
