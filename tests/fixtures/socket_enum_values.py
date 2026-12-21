import sys
from constants import AddressFamily, SocketKind, MsgFlag, AddressInfo
from converter import _intenum_converter

def run(data):
    for row in data.splitlines():
        value = int(row)
        for cls in (AddressFamily, SocketKind, MsgFlag, AddressInfo):
            member = _intenum_converter(value, cls)
            print((type(member).__name__, repr(member)))

run(sys.stdin.read())
