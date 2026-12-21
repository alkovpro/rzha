from functools import partial, partialmethod


class Model:
    def display(self, prefix, field):
        return prefix + getattr(self, field)


def run():
    instance = Model()
    instance.title = "Title"
    instance.name = "Name"
    descriptor = partialmethod(Model.display, ":", field="title")
    nested = partialmethod(descriptor, field="name")
    setattr(Model, "get_display", nested)
    bound = instance.get_display
    print((isinstance(bound, partial), bound.__self__ is instance, bound(), bound(field="title")))
    print((Model.get_display(instance), nested.func is Model.display, nested.args, nested.keywords))
    nested.keywords["field"] = "title"
    print((instance.get_display(), bound(), callable(descriptor), isinstance(nested, partialmethod)))
    setattr(instance, "get_display", "override")
    print(instance.get_display)


run()
