class LZMAError(Exception):
    pass


def is_check_supported(check_id, /):
    return operation("check", check_id)


def _encode_filter_properties(filter, /):
    return operation("encode", filter)


def _decode_filter_properties(filter_id, encoded_props, /):
    return operation("decode", filter_id, encoded_props)


class LZMACompressor:
    def __init__(self, format=1, check=-1, preset=None, filters=None):
        operation("compress_init", self, format, check, preset, filters)

    def compress(self, data, /):
        return operation("compress", self, data)

    def flush(self, /):
        return operation("flush", self)


class LZMADecompressor:
    def __init__(self, format=0, memlimit=None, filters=None):
        operation("decompress_init", self, format, memlimit, filters)

    def decompress(self, data, max_length=-1):
        return operation("decompress", self, data, max_length)

    @property
    def check(self):
        return operation("stream_check", self)

    @property
    def needs_input(self):
        return operation("needs_input", self)

    @property
    def eof(self):
        return operation("eof", self)

    @property
    def unused_data(self):
        return operation("unused_data", self)
