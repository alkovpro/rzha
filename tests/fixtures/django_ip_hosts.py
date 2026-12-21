import sys
from _socket import AF_INET, AF_INET6, inet_pton, inet_ntop
from domains import is_same_domain


def check(data):
    for row in data.splitlines():
        address, pattern = row.split("|")
        family = AF_INET6 if ":" in address else AF_INET
        try:
            packed = inet_pton(family, address)
        except OSError:
            print("invalid")
            continue
        host = inet_ntop(family, packed)
        if family == AF_INET6:
            host = "[" + host + "]"
        print((host, is_same_domain(host, pattern)))


check(sys.stdin.read())
