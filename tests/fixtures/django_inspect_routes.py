import django.urls.converters as converters
import django.utils.inspect as helpers
import functools
import inspect


def inspect_module(mod):
    print(
        (
            type(mod).__name__,
            mod.__name__,
            mod.__package__,
            mod.__file__ == helpers.__file__,
        )
    )
    print((getattr(mod, "get_func_args").__name__, hasattr(mod, "unknown")))


inspect_module(helpers)


@functools.lru_cache(maxsize=2)
def measured(a: int = 3, /, *items, flag: bool = True, **extras) -> int:
    if not flag:
        raise ValueError("disabled")
    return a


print(str(inspect.signature(measured)))
print((type(measured).__name__, measured.__wrapped__.__name__))
print(measured.__wrapped__(6, flag=True))
print(measured.cache_info())
for v in (1, 1, 2, 1, 3, 2):
    print(measured(v))
print(measured.cache_info())
measured.cache_clear()
print(measured(x=1, y=2))
print(measured(y=2, x=1))
print(measured(x=1, y=2))


def reject_cache_input(arg, flag):
    try:
        result = measured(arg, flag=flag)
    except ValueError:
        return "rejected"
    return result


print(reject_cache_input(1, False))
print(reject_cache_input(1, False))


def reject_unhashable(arg):
    try:
        result = measured(arg)
    except TypeError:
        return "unhashable"
    return result


print(reject_unhashable([]))
print(measured.cache_info())
print(helpers._get_func_parameters(measured, False))


class Receiver:
    def receive(self, signal, *, sender=None, **kwargs):
        return signal


print(helpers.func_accepts_kwargs(Receiver().receive))
print(helpers.func_supports_parameter(Receiver().receive, "self"))
print(helpers.get_func_full_args(Receiver().receive))
print(helpers.get_func_args(Receiver.receive))

seen = []


def keep(x):
    seen.append(x)
    return x


outer = "outer"
print([outer for row in ((1, 2), (3, 4)) for outer in row if outer != 2])
print(outer)
print(any(keep(item) for item in (0, 4, 9)))
print(all(keep(item) for item in (1, 0, 9)))
print(seen)

for name, text in (
    ("int", "007"),
    ("path", "a/b"),
    ("slug", "my-page"),
    ("str", "home"),
):
    converter = converters.get_converters()[name]
    value = converter.to_python(text)
    print((name, type(value).__name__, converter.to_url(value)))

uuid_converter = converters.get_converters()["uuid"]
for text in (
    "6ba7b810-9dad-11d1-80b4-00c04fd430c8",
    "{6BA7B8109DAD11D180B400C04FD430C8}",
    "urn:uuid:ffffffff-ffff-ffff-ffff-ffffffffffff",
):
    value = uuid_converter.to_python(text)
    print((value, value.int, value.hex, uuid_converter.to_url(value)))


def parse_uuid(value):
    try:
        parsed = uuid_converter.to_python(value)
    except ValueError:
        return "invalid"
    return parsed.hex


print(parse_uuid("no-uuid"))
print(parse_uuid("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"))


class CustomConverter:
    def to_python(self, value):
        return "custom-" + value


print(converters.get_converters.cache_info())
before = converters.get_converters()
converters.register_converter(CustomConverter, "slug")
print(converters.get_converters.cache_info())
print(before["slug"].to_python("news"))
print(converters.get_converters()["slug"].to_python("news"))
print(converters.get_converters.cache_info())
