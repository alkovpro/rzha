class error(Exception):
    __module__ = "struct"


class Struct:
    def __init__(self, format):
        operation(self, "init", format)

    @property
    def format(self):
        return operation(self, "format")

    @property
    def size(self):
        return operation(self, "size")

    def pack(self, *values):
        return operation(self, "pack", values)

    def unpack_from(self, buffer, offset=0):
        return operation(self, "unpack_from", buffer, offset)

    def unpack(self, buffer, /):
        return operation(self, "unpack", buffer)


def pack(format, /, *values):
    return Struct(format).pack(*values)


def unpack(format, buffer, /):
    return Struct(format).unpack(buffer)


def calcsize(format, /):
    return Struct(format).size


def unpack_from(format, /, buffer, offset=0):
    return Struct(format).unpack_from(buffer, offset)
