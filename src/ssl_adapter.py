
from _weakref import ref as _owner_ref_factory

class SSLError(OSError):
    __module__ = "ssl"


class SSLCertVerificationError(SSLError, ValueError):
    __module__ = "ssl"


class SSLWantReadError(SSLError):
    __module__ = "ssl"


class SSLWantWriteError(SSLError):
    __module__ = "ssl"


class SSLZeroReturnError(SSLError):
    __module__ = "ssl"


class SSLSyscallError(SSLError):
    __module__ = "ssl"


class SSLEOFError(SSLError):
    __module__ = "ssl"


class SSLSession:
    def __init__(self):
        raise TypeError("cannot create '_ssl.SSLSession' instances")

    @property
    def id(self):
        return tls_session_attr(self, "id")

    @property
    def time(self):
        return tls_session_attr(self, "time")

    @property
    def timeout(self):
        return tls_session_attr(self, "timeout")

    @property
    def has_ticket(self):
        return tls_session_attr(self, "has_ticket")

    @property
    def ticket_lifetime_hint(self):
        return tls_session_attr(self, "ticket_lifetime_hint")


def _tls_result(result):
    code, value = result
    if code == 0:
        return value
    if code == 2:
        raise SSLWantReadError(code, value)
    if code == 3:
        raise SSLWantWriteError(code, value)
    if code == -1:
        verify_code, detail = value
        error = SSLCertVerificationError(1, detail)
        error.verify_code = verify_code
        error.verify_message = detail
        raise error
    if code == 5:
        raise SSLSyscallError(code, value)
    if code == 6:
        raise SSLZeroReturnError(code, value)
    raise SSLError(code, value)


class _SSLSocket:
    _owner_ref = None

    @property
    def owner(self):
        if self._owner_ref is not None:
            return self._owner_ref()
        return None

    def __init__(self):
        raise TypeError("cannot create '_ssl._SSLSocket' instances")

    @property
    def session(self):
        return tls_session(self, SSLSession)

    def do_handshake(self):
        return _tls_result(tls_handshake(self))

    def version(self):
        return tls_version(self)

    def write(self, data, /):
        return _tls_result(tls_write(self, data))

    def read(self, size, /):
        return _tls_result(tls_read(self, size))


class _SSLContext:
    def __init__(self, protocol, /):
        context_init(self, protocol, _DEFAULT_CIPHERS)

    def _wrap_bio(self, incoming, outgoing, server_side, server_hostname=None, *, owner=None, session=None):
        result = _tls_result(context_wrap_bio(self, _SSLSocket, incoming, outgoing, server_side, server_hostname, session))
        result.context = self
        result.server_side = bool(server_side)
        result.server_hostname = server_hostname
        if owner is not None:
            result._owner_ref = _owner_ref_factory(owner)
        return result

    def set_default_verify_paths(self):
        _tls_result(context_default_trust(self))

    def load_verify_locations(self, cafile=None, capath=None, cadata=None):
        if cadata is not None:
            raise NotImplementedError("loading inline certificate authorities")
        if cafile is None and capath is None:
            raise TypeError("cafile, capath and cadata cannot be all omitted")
        _tls_result(context_trust(self, cafile, capath))

    def load_cert_chain(self, certfile, keyfile=None, password=None):
        if password is not None:
            raise NotImplementedError("loading password-protected private keys")
        _tls_result(context_chain(self, certfile, certfile if keyfile is None else keyfile))

    @property
    def protocol(self):
        return context_get(self, "protocol")

    @property
    def options(self):
        return context_get(self, "options")

    @options.setter
    def options(self, value):
        context_options(self, value)

    @property
    def verify_flags(self):
        return context_get(self, "verify_flags")

    @property
    def verify_mode(self):
        return context_get(self, "verify_mode")

    @property
    def check_hostname(self):
        return context_get(self, "check_hostname")

    @property
    def minimum_version(self):
        return context_get(self, "minimum_version")

    @property
    def maximum_version(self):
        return context_get(self, "maximum_version")

    @property
    def security_level(self):
        return context_get(self, "security_level")

    @property
    def num_tickets(self):
        return context_get(self, "num_tickets")

    def session_stats(self):
        return context_get(self, "session_stats")

    def set_ciphers(self, cipherlist, /):
        if not context_ciphers(self, cipherlist):
            raise SSLError("No cipher can be selected.")


class MemoryBIO:
    def __init__(self):
        bio_init(self)

    @property
    def pending(self):
        return bio_pending(self)

    @property
    def eof(self):
        return bio_eof(self)

    def write_eof(self):
        bio_write_eof(self)

    def write(self, data, /):
        count = bio_write(self, data)
        if count is None:
            raise SSLError("cannot write() after write_eof()")
        return count

    def read(self, size=-1, /):
        return bio_read(self, size)


def txt2obj(txt, name=False):
    return oid_text(txt, name)


def nid2obj(nid, /):
    return oid_number(nid)


def RAND_status():
    return rand_status()


def RAND_bytes(n, /):
    result = rand_bytes(n)
    if result is None:
        raise SSLError("OpenSSL random byte generation failed")
    return result


def RAND_add(string, entropy, /):
    rand_add(string, entropy)


def get_default_verify_paths():
    return cert_paths()
