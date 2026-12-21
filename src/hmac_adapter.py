class HMAC:
    def __init__(self):
        raise TypeError("cannot create '_hashlib.HMAC' instances")

    @property
    def name(self):
        return hmac_operation(self, "name")

    @property
    def block_size(self):
        return hmac_operation(self, "block_size")

    @property
    def digest_size(self):
        return hmac_operation(self, "digest_size")

    def update(self, data, /):
        return hmac_operation(self, "update", data)

    def copy(self, /):
        return hmac_operation(self, "copy")

    def digest(self, /):
        return hmac_operation(self, "digest")

    def hexdigest(self, /):
        return hmac_operation(self, "hexdigest")
