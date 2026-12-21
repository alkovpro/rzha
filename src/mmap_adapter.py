class mmap:
    def __init__(self, fileno, length, flags=MAP_SHARED, prot=PROT_READ | PROT_WRITE, access=ACCESS_DEFAULT, offset=0):
        operation(self, "init", fileno, length, flags, prot, access, offset)

    @property
    def closed(self):
        return operation(self, "closed")

    def close(self):
        operation(self, "close")

    def __enter__(self):
        operation(self, "len")
        return self

    def __exit__(self, *args):
        self.close()

    def __len__(self):
        return operation(self, "len")

    def __getitem__(self, index):
        return operation(self, "get", index)

    def __setitem__(self, index, value):
        operation(self, "set", index, value)

    def read(self, n=-1, /):
        return operation(self, "read", n)

    def read_byte(self):
        return operation(self, "read_byte")

    def write(self, data, /):
        return operation(self, "write", data)

    def write_byte(self, byte, /):
        operation(self, "write_byte", byte)

    def tell(self):
        return operation(self, "tell")

    def seek(self, pos, whence=0, /):
        operation(self, "seek", pos, whence)

    def flush(self, offset=0, size=None, /):
        operation(self, "flush", offset, size)

    def size(self):
        return operation(self, "size")
