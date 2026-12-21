class Error(ValueError):
    pass


class Incomplete(Exception):
    pass


def b2a_base64(data, /, *, newline=True):
    return convert("base64_encode", data, newline)


def a2b_base64(data, /, *, strict_mode=False):
    return convert("base64_decode", data, strict_mode, strict_excess)


def unhexlify(hexstr, /):
    return convert("hex_decode", hexstr)


a2b_hex = unhexlify



def crc32(data, crc=0, /):
    return checksum(data, crc)


def a2b_uu(data, /):
    return convert("uu_decode", data)


def b2a_qp(data, quotetabs=False, istext=True, header=False):
    return convert("qp_encode", data, quotetabs, istext, header)


def a2b_qp(data, header=False):
    return convert("qp_decode", data, header)
