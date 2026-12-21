class Rejected(ValueError):
    pass


class Base:
    @property
    def value(self):
        return self.saved

    original = value

    @value.setter
    def value(self, n):
        if n < 0:
            raise Rejected(n)
        self.saved = n


class Derived(Base):
    pass


def controls():
    obj = Derived()
    setattr(obj, "value", 14)
    print((obj.value, obj.original, Base.original.fset is None,
           Base.value.__get__(obj, Derived), Base.value.__get__(None, Base) is Base.value))
    try:
        Base.original.__set__(obj, 5)
    except AttributeError:
        print("read-only")
    try:
        obj.value = -1
    except Rejected as exc:
        print((exc.args, obj.value))
    Base.value.fset(obj, 42)
    print(Base.value.fget(obj))


controls()
