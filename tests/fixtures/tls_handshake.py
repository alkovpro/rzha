from _ssl import MemoryBIO, SSLSession, _SSLContext, SSLWantReadError, SSLError, SSLCertVerificationError
import sys


def step(conn):
    try:
        conn.do_handshake()
    except SSLWantReadError:
        return False
    return True


def connect(client_ctx, server_ctx, host):
    ci = MemoryBIO()
    co = MemoryBIO()
    si = MemoryBIO()
    so = MemoryBIO()
    client = client_ctx._wrap_bio(ci, co, False, host)
    server = server_ctx._wrap_bio(si, so, True)
    for n in range(16):
        cd = step(client)
        si.write(co.read())
        sd = step(server)
        ci.write(so.read())
        if cd and sd:
            return client, server, co, si, so, ci
    raise RuntimeError("TLS handshake did not finish")


def run(cert, key):
    client_ctx = _SSLContext(16)
    server_ctx = _SSLContext(17)
    server_ctx.load_cert_chain(cert, key)
    try:
        connect(client_ctx, server_ctx, "localhost")
    except SSLCertVerificationError as err:
        print(("untrusted peer rejected", isinstance(err, ValueError), isinstance(err, SSLError), err.verify_code, err.verify_message))
    client_ctx.load_verify_locations(cafile=cert)
    try:
        connect(client_ctx, server_ctx, "wrong.test")
    except ValueError as err:
        print(("hostname mismatch rejected", type(err) is SSLCertVerificationError, err.verify_code, err.verify_message))
    client, server, co, si, so, ci = connect(client_ctx, server_ctx, "localhost")
    sess = client.session
    print((client.version(), server.version(), type(sess) is SSLSession,
           type(sess.id) is bytes, sess.time > 0, sess.timeout > 0,
           sess.has_ticket, sess.ticket_lifetime_hint))
    print((client.write(b"request"), si.write(co.read()) > 0, server.read(64)))
    try:
        SSLSession()
    except TypeError as err:
        print(str(err))

    for label in sys.stdin.read().splitlines():
        body = label.encode("utf-8")
        for reverse in (False, True):
            for split in (False, True):
                sender = server if reverse else client
                receiver = client if reverse else server
                outgoing = so if reverse else co
                incoming = ci if reverse else si
                n = sender.write(body)
                wire = outgoing.read()
                incoming.write(wire)
                prefix = receiver.read(1) if split else b""
                suffix = receiver.read(64)
                print((n, len(wire) > len(body), prefix, suffix))


run(sys.argv[1], sys.argv[2])
