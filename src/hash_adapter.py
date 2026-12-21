class UnsupportedDigestmodError(ValueError):
    pass


class HASH:
    def __init__(self):
        raise TypeError("cannot create '_hashlib.HASH' instances")

    @property
    def name(self):
        return operation(self, "name")

    @property
    def block_size(self):
        return operation(self, "block_size")

    @property
    def digest_size(self):
        return operation(self, "digest_size")

    def update(self, data, /):
        return operation(self, "update", data)

    def copy(self, /):
        return operation(self, "copy")

    def digest(self, /):
        return operation(self, "digest")

    def hexdigest(self, /):
        return operation(self, "hexdigest")


class HASHXOF(HASH):
    def digest(self, length):
        return operation(self, "digest", length)

    def hexdigest(self, length):
        return operation(self, "hexdigest", length)
