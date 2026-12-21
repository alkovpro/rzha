from _ssl import _SSLContext, SSLError
def check():
    for p in (2,16,17,3,4,5):
        c = _SSLContext(p)
        print((c.protocol,c.options,c.verify_flags,c.verify_mode,c.check_hostname,c.minimum_version,c.maximum_version,c.security_level,c.num_tickets,c.session_stats()))
        c.set_ciphers("DEFAULT:@SECLEVEL=1")
        print(c.security_level)
        try:
            c.set_ciphers("unknown")
        except SSLError as e:
            print(type(e).__name__)
check()

from _ssl import MemoryBIO


def buffers():
    b = MemoryBIO()
    print((b.read(), b.eof, b.pending, b.write(b"")))
    b.write(b"xyz")
    b.write_eof()
    b.write_eof()
    print((b.read(1), b.eof, b.read(-100), b.eof))
    try:
        b.write(b"")
    except SSLError as err:
        print((type(err).__name__, err.args))
    try:
        b.read(1152921504606846976)
    except BaseException as err:
        print((type(err).__name__, str(err)))


buffers()


from _ssl import nid2obj, txt2obj, RAND_status, RAND_bytes, RAND_add, get_default_verify_paths


def lookup_controls():
    # Exercise names without an OID, unknown IDs, aliases and certificate purposes.
    for nid in range(-1, 1536):
        try:
            entry = nid2obj(nid)
            print(entry)
            for name in entry[1:]:
                if name is not None:
                    try:
                        print(txt2obj(name, name=True))
                    except ValueError as e:
                        print(str(e))
        except ValueError as e:
            print(str(e))
    print(txt2obj("1.3.6.1.5.5.7.3.1"))
    for value in ("unknown", "serverAuth", "1.2.3.4.5.6.7"):
        try:
            print(txt2obj(value))
        except ValueError as e:
            print(str(e))
    print(get_default_verify_paths())
    print(_SSLContext(16).set_default_verify_paths())
    print((RAND_status(), RAND_add("seed-é", 0.0), RAND_add(bytearray(b"x"), 0)))
    for n in (0, 1, 32, 4096):
        data = RAND_bytes(n)
        print((type(data) is bytes, len(data)))


lookup_controls()


import posixpath
import sys


def paths():
    path = sys.argv[0]
    print((posixpath.isfile(path), posixpath.isfile("."), posixpath.isfile(path + ".absent")))
    with open(path, "rb") as stream:
        fd = stream.fileno()
        print((posixpath.isfile(fd), posixpath.isdir(fd), posixpath.exists(fd)))
    print((posixpath.isfile(-1), posixpath.isfile(b"\0")))


paths()
