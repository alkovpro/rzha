from sys import intern


class Lookup:
    def __getitem__(self, key):
        return self.__missing__(key)

    def __missing__(self, key):
        raise KeyError(key)


class Fallback(Lookup):
    def __missing__(self, key):
        return key


class Text:
    maketrans = str.maketrans


def run():
    try:
        Lookup()["missing"]
    except KeyError:
        print(Fallback()["fallback"])
    pieces = ["source_symbol", "_for_intern"]
    fresh = "".join(pieces)
    canonical = intern(fresh)
    literal = "source_symbol_for_intern"
    print((canonical is fresh, canonical is literal))
    dynamic = " ".join(pieces)
    print(("".join([dynamic]) is dynamic, dynamic.strip() is dynamic))
    cursor = map(intern, [dynamic, " ".join(pieces), 1])
    first = next(cursor)
    print((first is dynamic, next(cursor) is first))
    try:
        next(cursor)
    except TypeError:
        print("deferred invalid intern argument")
    make = {}.fromkeys
    default = []
    data = make([1, True, "other"], default)
    default.append(2)
    print((list(data), data[1] is data["other"], data["other"]))
    print(Text().maketrans("åb", "😃c", "b"))
    print(str.maketrans({"x": "xx", 120: None, "😃": 3}))
    try:
        str.maketrans({"long": 1})
    except ValueError:
        print("invalid translation key")
    try:
        intern(1)
    except TypeError:
        print("invalid intern argument")


run()
