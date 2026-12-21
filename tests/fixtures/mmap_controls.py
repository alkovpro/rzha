from mmap import ACCESS_COPY, ACCESS_READ, PAGESIZE, mmap
import struct
import sys


def check():
    m = mmap(-1, 16)
    print(len(m), m.tell(), m.closed, m.read_byte())
    m[1:5] = b"abcd"
    m[-1] = 90
    m.seek(1)
    print(m.read(2), m[-1], m[1:5], struct.unpack_from("2s", m, 3))
    m.seek(-1, 2)
    m.write_byte(70)
    print(m.tell(), m[-1], m.flush(), m.close(), m.closed)
    try:
        m.read(1)
    except ValueError:
        print("closed")
    if len(sys.argv) > 1:
        fd = int(sys.argv[1])
        shared = mmap(fd, 0, offset=PAGESIZE)
        print(shared.size(), shared.write(b"SHARED"))
        private = mmap(fd, 6, access=ACCESS_COPY, offset=PAGESIZE)
        private[0:3] = b"---"
        readonly = mmap(fd, 6, access=ACCESS_READ, offset=PAGESIZE)
        print(readonly[:], private[:])
        try:
            readonly.write(b"x")
        except TypeError:
            print("readonly")
        shared.flush()
        shared.close()
        private.close()
        readonly.close()


check()
