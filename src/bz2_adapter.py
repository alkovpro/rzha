class BZ2Compressor:
    def __init__(self, compresslevel=9, /):
        operation(self, "compress_init", compresslevel)

    def compress(self, data, /):
        return operation(self, "compress", data)

    def flush(self, /):
        return operation(self, "flush")


class BZ2Decompressor:
    def __init__(self):
        operation(self, "decompress_init")

    def decompress(self, data, max_length=-1):
        return operation(self, "decompress", data, max_length)

    @property
    def eof(self):
        return operation(self, "eof")

    @property
    def needs_input(self):
        return operation(self, "needs_input")

    @property
    def unused_data(self):
        return operation(self, "unused_data")
