from _thread import stack_size


class Size:
    def __index__(self):
        return 1048576


def invalid(size):
    try:
        stack_size(size)
    except ValueError as exc:
        return str(exc)


def wrong_type():
    try:
        stack_size(1.5)
    except TypeError:
        return True


assert stack_size() == 0
assert stack_size(Size()) == 0
assert invalid(-1) and invalid(True) and wrong_type()
assert stack_size(2097152) == 1048576
assert stack_size() == 2097152
assert stack_size() == 0
print((invalid(-1), invalid(32767), wrong_type()))

# The platform pthread minimum and required alignment vary by architecture.
def probe(value):
    try:
        previous = stack_size(value)
    except ValueError:
        return False
    assert stack_size(0) == value
    return previous == 0


print((probe(32768), probe(65535), probe(65536), probe(131072)))
