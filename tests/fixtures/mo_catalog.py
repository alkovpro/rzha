"""Read revision-zero UTF-8 GNU message catalogs."""

from struct import unpack


def read_catalog(data, include_plurals):
    magic = unpack("<I", data[:4])[0]
    if magic == 0x950412DE:
        order = "<"
    elif magic == 0xDE120495:
        order = ">"
    else:
        raise ValueError("bad GNU catalog magic")
    version, count, originals, translations = unpack(order + "4I", data[4:20])
    if version != 0:
        raise ValueError("expected a revision-zero catalog")
    size = len(data)
    if originals + 8 * count > size or translations + 8 * count > size:
        raise ValueError("truncated catalog table")
    catalog = {}
    for i in range(count):
        a = originals + 8 * i
        b = translations + 8 * i
        length, start = unpack(order + "II", data[a : a + 8])
        n, offset = unpack(order + "II", data[b : b + 8])
        if start + length >= size or offset + n >= size:
            raise ValueError("truncated catalog string")
        if data[start + length] != 0 or data[offset + n] != 0:
            raise ValueError("unterminated catalog string")
        key = data[start : start + length].decode()
        if include_plurals and "\0" in key:
            singular, plural = key.split("\0")
            forms = data[offset : offset + n].decode().split("\0")
            for index, form in enumerate(forms):
                catalog[(singular, index)] = form
        elif include_plurals or (key and "\0" not in key):
            catalog[key] = data[offset : offset + n].decode()
    return catalog
