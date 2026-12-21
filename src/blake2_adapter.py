class _Blake2:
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
