"""Check that a native process can unlink a CPython-created POSIX semaphore."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import uuid

from django_catalog_sites import FIXTURES, compile_native


def check(work):
    from _multiprocessing import SemLock, flags, sem_unlink

    entry = work / "main.py"
    entry.write_text("""
from _multiprocessing import SemLock, flags, sem_unlink
from _hashlib import compare_digest
import sys

def run(name):
    print(compare_digest(b"a", bytearray(b"a")), compare_digest("a", "b"), compare_digest(b"", b"xx"))
    try:
        compare_digest("é", "é")
    except TypeError as err:
        print(str(err))
    print(flags)
    shared = SemLock._rebuild(0, 1, 1, name)
    print(SemLock.SEM_VALUE_MAX, shared.kind, shared.maxvalue, shared.name == name)
    print(shared.acquire(False), shared._get_value(), shared.acquire(True, 0.001))
    recursive = SemLock(0, 1, 1, name + "-recursive", True)
    alias = SemLock._rebuild(recursive.handle, 0, 1, None)
    print(recursive.acquire(), recursive.acquire(False), recursive._count(), recursive._is_mine(), alias.acquire(False))
    recursive.release()
    recursive.release()
    print(alias.acquire(False), alias._is_zero())
    alias.release()
    print(sem_unlink(name))
    try:
        sem_unlink(name)
    except OSError:
        print("already removed")

run(sys.argv[1])
""")
    binary = work / "unlink"
    compile_native(entry, binary, None)
    expected = f"True False False\ncomparing strings with non-ASCII characters is not supported\n{dict(sorted(flags.items()))}\n{SemLock.SEM_VALUE_MAX} 1 1 True\nTrue 0 False\nTrue True 2 True False\nTrue True\nNone\nalready removed\n".encode()
    name = "/rzha-" + uuid.uuid4().hex
    semaphore = SemLock(1, 1, 1, name, False)
    try:
        assert subprocess.check_output([binary, name]) == expected
        assert not semaphore.acquire(False)
        semaphore.release()
        try:
            SemLock._rebuild(semaphore.handle, 1, 1, name)
        except FileNotFoundError:
            pass
        else:
            raise AssertionError("semaphore name still resolves")
    finally:
        try:
            sem_unlink(name)
        except FileNotFoundError:
            pass


def check_mapping(work):
    import mmap
    entry = FIXTURES / "mmap_controls.py"
    native = work / "mapping"
    compile_native(entry, native, None)

    def run(command):
        with tempfile.TemporaryFile() as backing:
            backing.truncate(mmap.PAGESIZE + 6)
            fd = backing.fileno()
            output = subprocess.check_output([*command, str(fd)], pass_fds=(fd,))
            backing.seek(mmap.PAGESIZE)
            return output, backing.read()

    expected = run([sys.executable, entry])
    assert expected[1] == b"SHARED"
    assert run([native]) == expected


def check_shared_memory(work):
    import _posixshmem
    entry = work / "shm.py"
    entry.write_text("""
import sys
if sys.platform == "linux":
    import _posixshmem

def run(name, action, flags):
    if action == "create":
        print(_posixshmem.shm_open(path=name, flags=flags, mode=384) >= 0)
    else:
        print(_posixshmem.shm_unlink(name))

run(sys.argv[1], sys.argv[2], int(sys.argv[3]))
""")
    binary = work / "shm"
    compile_native(entry, binary, None)
    name = "/rzha-" + uuid.uuid4().hex
    try:
        assert subprocess.check_output([binary, name, "create", str(os.O_RDWR | os.O_CREAT | os.O_EXCL)]) == b"True\n"
        fd = _posixshmem.shm_open(name, os.O_RDWR)
        try:
            assert subprocess.check_output([binary, name, "unlink", "0"]) == b"None\n"
            os.ftruncate(fd, 11)
            assert os.fstat(fd).st_size == 11
        finally:
            os.close(fd)
        try:
            _posixshmem.shm_open(name, os.O_RDONLY)
        except FileNotFoundError:
            pass
        else:
            raise AssertionError("unlinked shared memory is still visible")
    finally:
        try:
            _posixshmem.shm_unlink(name)
        except FileNotFoundError:
            pass


def check_spawn(work):
    entry = work / "spawn.py"
    entry.write_text("""
import sys
from posix import waitpid
from _posixsubprocess import fork_exec

def run(path, keep, extra, r, w):
    cmd = 'test -e /proc/self/fd/"$1" && test ! -e /proc/self/fd/"$2"'
    pid = fork_exec(["sh", "-c", cmd, "sh", str(keep), str(extra)], [path.encode()],
                    True, (keep, w), None, None, -1, -1, -1, -1, -1, -1,
                    r, w, False, False, -1, None, None, None, -1, None, False)
    print(waitpid(pid, 0)[1])

run(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]))
""")
    binary = work / "spawn"
    compile_native(entry, binary, None)

    def invoke(command, path):
        with open(os.devnull) as keep, open(os.devnull) as extra:
            r, w = os.pipe()
            try:
                fds = (keep.fileno(), extra.fileno(), r, w)
                status = subprocess.check_output([*command, path, *map(str, fds)], pass_fds=fds)
            finally:
                os.close(w)
            try:
                return status, os.read(r, 128)
            finally:
                os.close(r)

    for path, expected in [("/bin/sh", (b"0\n", b"")),
                           ("/missing-executable-for-rzha", (b"65280\n", b"OSError:2:"))]:
        assert invoke([sys.executable, entry], path) == expected
        assert invoke([binary], path) == expected


if __name__ == "__main__" and sys.platform == "linux":
    with tempfile.TemporaryDirectory() as tmp:
        for name in ["array_controls", "queue_controls"]:
            entry = FIXTURES / (name + ".py")
            native = Path(tmp) / name
            compile_native(entry, native, None)
            assert subprocess.check_output([native]) == subprocess.check_output([sys.executable, entry])
        check(Path(tmp))
        check_shared_memory(Path(tmp))
        check_mapping(Path(tmp))
        if sys.version_info[:2] == (3, 11):
            check_spawn(Path(tmp))
