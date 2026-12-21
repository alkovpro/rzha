class BytesIO:
    def __init__(self, initial_bytes=None):
        buffer_op(self, "init", initial_bytes)

    @property
    def closed(self):
        return buffer_op(self, "closed")

    def close(self):
        return buffer_op(self, "close")

    def getvalue(self):
        return buffer_op(self, "value")

    def read(self, size=-1, /):
        return buffer_op(self, "read", size)

    read1 = read

    def readline(self, size=-1, /):
        return buffer_op(self, "line", size)

    def readinto(self, b, /):
        return buffer_op(self, "readinto", b)

    readinto1 = readinto

    def write(self, b, /):
        return buffer_op(self, "write", b)

    def seek(self, pos, whence=0, /):
        return buffer_op(self, "seek", pos, whence)

    def tell(self):
        return buffer_op(self, "tell")

    def truncate(self, size=None, /):
        return buffer_op(self, "truncate", size)

    def flush(self):
        buffer_op(self, "check")

    def readable(self):
        buffer_op(self, "check")
        return True

    writable = readable
    seekable = readable

    def __enter__(self):
        buffer_op(self, "check")
        return self

    def __exit__(self, *exc):
        self.close()

    def __iter__(self):
        buffer_op(self, "check")
        return self

    def __next__(self):
        line = self.readline()
        if not line:
            raise StopIteration()
        return line
