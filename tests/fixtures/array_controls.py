from array import array, ArrayType, typecodes
import struct

def check():
    print(ArrayType is array)
    for code in typecodes:
        if code == "u":
            values = ["x", "λ"]
        elif code in "fd":
            values = [2.5, -0.25]
        elif code.isupper():
            values = [4, 255]
        else:
            values = [-4, 19]
        items = array(code, values)
        other = array(code)
        other.frombytes(items.tobytes())
        print(other.typecode, other.itemsize, len(other), other.tolist(), other[-1])
    fds = array("i", [4, 8, 15])
    fds[1] = 16
    fds.extend(fds)
    print(fds[1:4].tolist(), struct.unpack_from("i", fds, fds.itemsize)[0])
    print(fds.tobytes() == struct.pack("6i", 4, 16, 15, 4, 16, 15))
    try:
        fds.frombytes(b"x")
    except ValueError:
        print("misaligned", len(fds))
    try:
        array("b", [128])
    except OverflowError:
        print("overflow")


check()
