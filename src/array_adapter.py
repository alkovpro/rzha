typecodes = "bBuhHiIlLqQfd"


class array:
    def __init__(self, typecode, initializer=(), /):
        operation(self, "init", typecode)
        if isinstance(initializer, (bytes, bytearray)):
            self.frombytes(initializer)
        else:
            self.extend(initializer)

    @property
    def typecode(self):
        return operation(self, "code")

    @property
    def itemsize(self):
        return operation(self, "width")

    def __len__(self):
        return operation(self, "len")

    def __getitem__(self, key):
        return operation(self, "get", key)

    def __setitem__(self, key, value):
        operation(self, "set", key, value)

    def __iter__(self):
        index = 0
        while index < len(self):
            yield self[index]
            index += 1

    def append(self, value, /):
        operation(self, "append", value)

    def extend(self, values, /):
        if isinstance(values, array):
            if self.typecode != values.typecode:
                raise TypeError("can only extend with array of same kind")
            self.frombytes(values.tobytes())
        else:
            for value in values:
                self.append(value)

    def frombytes(self, data, /):
        operation(self, "frombytes", data)

    def tobytes(self):
        return operation(self, "tobytes")

    def tolist(self):
        return [v for v in self]


ArrayType = array
