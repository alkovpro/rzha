class error(Exception):
    pass


def crc32(data, value=0, /):
    return checksum(data, value)
