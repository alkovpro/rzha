from _io import DEFAULT_BUFFER_SIZE, BytesIO, FileIO, IncrementalNewlineDecoder, open_code, StringIO, TextIOWrapper, open, text_encoding

SEEK_SET = 0
SEEK_CUR = 1
SEEK_END = 2


class IOBase:
    _closed = False

    @property
    def closed(self):
        return self._closed

    def close(self):
        if not self.closed:
            self.flush()
            self._closed = True

    def flush(self):
        if self.closed:
            raise ValueError("I/O operation on closed file.")

    def readable(self):
        return False

    def writable(self):
        return False

    def seekable(self):
        return False


class UnsupportedOperation(OSError, ValueError):
    pass


class TextIOBase(IOBase):
    @property
    def encoding(self):
        return None

    @property
    def errors(self):
        return None

    @property
    def newlines(self):
        return None

    def read(self, size=-1, /):
        raise UnsupportedOperation("read")

    def readline(self, size=-1, /):
        raise UnsupportedOperation("readline")

    def write(self, text, /):
        raise UnsupportedOperation("write")

    def detach(self, /):
        raise UnsupportedOperation("detach")


class RawIOBase(IOBase):
    def readinto(self, b, /):
        raise NotImplementedError()

    def write(self, b, /):
        raise NotImplementedError()

    def read(self, size=-1, /):
        if size is None or size < 0:
            return self.readall()
        buf = bytearray(size)
        n = self.readinto(buf)
        if n is None:
            return None
        if n < 0 or n > size:
            raise OSError("raw readinto() returned invalid length")
        return bytes(buf)[:n]

    def readall(self, /):
        chunks = []
        chunk = self.read(DEFAULT_BUFFER_SIZE)
        while chunk:
            chunks.append(chunk)
            chunk = self.read(DEFAULT_BUFFER_SIZE)
        return b"".join(chunks) if chunks else chunk


class BufferedIOBase(IOBase):
    def read(self, size=-1, /):
        raise UnsupportedOperation("read")

    def read1(self, size=-1, /):
        raise UnsupportedOperation("read1")

    def write(self, data, /):
        raise UnsupportedOperation("write")

    def detach(self, /):
        raise UnsupportedOperation("detach")

    def _copy_read(self, buf, data):
        if not isinstance(data, bytes):
            raise TypeError("read() should return bytes")
        if len(data) > len(buf):
            raise ValueError("read() returned too much data")
        buf[:len(data)] = data
        return len(data)

    def readinto(self, buf, /):
        return self._copy_read(buf, self.read(len(buf)))

    def readinto1(self, buf, /):
        return self._copy_read(buf, self.read1(len(buf)))


class BufferedReader(BufferedIOBase):
    def __init__(self, raw, buffer_size=DEFAULT_BUFFER_SIZE):
        if not raw.readable():
            raise UnsupportedOperation("File or stream is not readable.")
        if buffer_size <= 0:
            raise ValueError("buffer size must be strictly positive")
        self.raw = raw
        self._size = buffer_size
        self._pending = b""

    @property
    def closed(self):
        return self.raw.closed

    def _check_open(self):
        if self.closed:
            raise ValueError("read of closed file")

    def _fill(self, size):
        buf = bytearray(size)
        n = self.raw.readinto(buf)
        if n is None:
            return None
        if n < 0 or n > size:
            raise OSError("raw readinto() returned invalid length")
        return bytes(buf)[:n]

    def readable(self):
        return self.raw.readable()

    def seekable(self):
        return self.raw.seekable()

    def fileno(self):
        return self.raw.fileno()

    def tell(self):
        return self.raw.tell() - len(self._pending)

    def seek(self, offset, whence=0, /):
        if whence == 1:
            offset -= len(self._pending)
        pos = self.raw.seek(offset, whence)
        self._pending = b""
        return pos

    def flush(self):
        self.raw.flush()

    def close(self):
        if not self.closed:
            try:
                self.flush()
            finally:
                self.raw.close()

    def peek(self, size=0, /):
        self._check_open()
        if not self._pending:
            self._pending = self._fill(self._size) or b""
        return self._pending

    def _take(self, n):
        data = self._pending[:n]
        self._pending = self._pending[n:]
        return data

    def read1(self, size=-1, /):
        self._check_open()
        if size < 0:
            size = self._size
        if self._pending or size == 0:
            return self._take(size)
        return self._fill(size) or b""

    def read(self, size=-1, /):
        self._check_open()
        if size is None or size == -1:
            prefix = self._pending
            self._pending = b""
            if hasattr(self.raw, "readall"):
                data = self.raw.readall()
                return prefix + data if data is not None else prefix or None
            chunks = [prefix]
            data = self.raw.read()
            while data:
                chunks.append(data)
                data = self.raw.read()
            result = b"".join(chunks)
            return result if result else data
        if size < -1:
            raise ValueError("read length must be non-negative or -1")
        chunks = [self._take(size)]
        remaining = size - len(chunks[0])
        while remaining:
            count = remaining - remaining % self._size
            chunk = self._fill(count or self._size)
            if chunk is None:
                result = b"".join(chunks)
                return result or None
            if not chunk:
                break
            chunks.append(chunk[:remaining])
            self._pending = chunk[remaining:]
            remaining -= len(chunks[-1])
        return b"".join(chunks)
