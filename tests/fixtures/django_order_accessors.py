from accessors import make_foreign_order_accessors
import sys


class Relation:
    def get_forward_related_filter(self, parent):
        return {"parent": parent.key}


class PrimaryKey:
    name = "pk"


class Options:
    pk = PrimaryKey()
    order_with_respect_to = Relation()


class Manager:
    def db_manager(self, using):
        self.using = using
        return self

    def filter(self, parent):
        self.parent = parent
        return self

    def values_list(self, name, flat):
        return (self.parent, name, flat)

    def bulk_update(self, rows, fields):
        self.written = [(obj.pk, obj._order) for obj in rows]
        self.fields = fields


class Child:
    _meta = Options()
    objects = Manager()

    def __init__(self, pk, _order):
        self.pk = pk
        self._order = _order


class Parent:
    pass


class OtherParent(Parent):
    pass


def run(data):
    make_foreign_order_accessors(Child, Parent)
    for key in data.splitlines():
        for mode in range(4):
            parent = Parent() if mode < 2 else OtherParent()
            parent.key = key
            ids = [key + str(i) for i in range(mode)]
            if mode % 2:
                Parent.set_child_order(parent, ids, using=key)
                rows = Parent.get_child_order(parent)
            else:
                parent.set_child_order(ids)
                rows = parent.get_child_order()
            print((mode, rows, Child.objects.written, Child.objects.fields, Child.objects.using))


run(sys.stdin.read())
