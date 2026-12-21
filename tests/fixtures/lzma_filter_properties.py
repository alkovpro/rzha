from _lzma import FILTER_LZMA1, FILTER_LZMA2, FILTER_DELTA, FILTER_X86
from _lzma import _encode_filter_properties, _decode_filter_properties, is_check_supported
import sys


def run(data):
    for row in data.splitlines():
        n = int(row)
        if n % 4 == 0:
            spec = {"id": FILTER_LZMA1, "dict_size": 4096 + n, "lc": n % 5, "pb": n % 5}
        elif n % 4 == 1:
            spec = {"id": FILTER_LZMA2, "dict_size": 4096 + n}
        elif n % 4 == 2:
            spec = {"id": FILTER_DELTA, "dist": n % 256 + 1}
        else:
            spec = {"id": FILTER_X86, "start_offset": n}
        encoded = _encode_filter_properties(spec)
        print((n, encoded, _decode_filter_properties(spec["id"], encoded), is_check_supported(n % 18)))


run(sys.stdin.read())
