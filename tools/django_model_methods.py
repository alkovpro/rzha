"""Lower stock model instance writes and refreshes to the shared ORM executor."""
import ast
import inspect

from django.db import models, DatabaseError
from django.db.models.signals import pre_save, post_save

from django_orm import UnsupportedQuery, checked_model, field_kind


def construct_model(orm, model, node, convert):
    checked_model(model)
    fields = list(model._meta.concrete_fields)
    if (model._meta.abstract or model._meta.proxy or model.__setattr__ is not object.__setattr__
            or len(node.args) > len(fields)):
        raise UnsupportedQuery(f"unsupported constructor for {model._meta.label}")
    columns = {key: field for field in fields for key in (field.name, field.attname)}
    columns["pk"] = model._meta.pk
    inputs = [(f.attname, arg) for f, arg in zip(fields, node.args)] + [(kw.arg, kw.value) for kw in node.keywords]
    values, extra, args = {}, {}, []
    for name, expr in inputs:
        f = columns.get(name)
        if f is None or f.attname in values:
            raise UnsupportedQuery(f"unexpected or repeated constructor field {name}")
        value, kind = convert(expr)
        local = f"p{len(args)}"
        args.append(value)
        if type(f) is models.ForeignKey and name == f.name:
            if kind != "NoneType" and not (isinstance(kind, tuple) and kind[0] == "model" and issubclass(kind[2], f.related_model)):
                raise UnsupportedQuery(f"expected a related object for {name}")
            extra[name] = local
            values[f.attname] = f"None if {local} is None else {local}[{f.target_field.attname!r}]"
        else:
            if kind not in (field_kind(f), "NoneType", "optional_" + field_kind(f)):
                raise UnsupportedQuery(f"unsupported constructor value for {name}")
            values[f.attname] = local
    types = {}
    for f in fields:
        types[f.attname] = ("optional_" if f.null else "") + field_kind(f)
        if f.attname not in values:
            if f.has_db_default() or f.has_default() and callable(f.default):
                raise UnsupportedQuery(f"unsupported runtime default for {f.name}")
            value = f.get_default()
            if type(value) not in (int, bool, str, type(None)):
                raise UnsupportedQuery(f"unsupported default value for {f.name}")
            values[f.attname] = repr(value)
    values["pk"] = values[model._meta.pk.attname]
    types["pk"] = types[model._meta.pk.attname]
    name = f"aot_new_{len(orm.definitions)}"
    entries = ", ".join(f"{key!r}: {value}" for key, value in {**values, **extra}.items())
    params = ", ".join(f"p{i}" for i in range(len(args)))
    orm.definitions.append(f"def {name}({params}):\n    return {{{entries}}}")
    return ast.Call(ast.Name(name, ast.Load()), args, []), ("model", tuple(types.items()), model)


def prepare_relations(model, operation, selected=None):
    lines = []
    for f in model._meta.concrete_fields:
        if type(f) is not models.ForeignKey or selected is not None and f not in selected:
            continue
        error = f"{operation}() prohibited to prevent data loss due to unsaved related object '{f.name}'."
        lines += [f"    related = row.get({f.name!r})", "    if related is not None:",
                  "        if related['pk'] is None:", f"            raise ValueError({error!r})",
                  f"        if row[{f.attname!r}] in (None, ''):", f"            row[{f.attname!r}] = related[{f.target_field.attname!r}]",
                  f"        if row[{f.attname!r}] != related[{f.target_field.attname!r}]:", f"            del row[{f.name!r}]"]
    return lines


def fields_option(model, value, *, allow_pk):
    fields = model._meta.concrete_fields
    if value is None:
        return [f for f in fields if allow_pk or not f.primary_key]
    if not isinstance(value, (list, set, tuple)) or not all(isinstance(v, str) for v in value):
        raise UnsupportedQuery("expected a fixed collection of field names")
    remaining = set(value)
    selected = []
    for f in fields:
        names = {f.name, f.attname}
        if allow_pk or not f.primary_key:
            if remaining & names:
                selected.append(f)
                remaining -= names
    if remaining:
        raise UnsupportedQuery(f"unsupported model fields {sorted(remaining)}")
    return selected


def set_attribute(model, obj, name, value, kind):
    field = model._meta.pk if name == "pk" else next(
        (f for f in model._meta.concrete_fields if name in (f.name, f.attname)), None)
    if field is None or model.__setattr__ is not object.__setattr__:
        raise UnsupportedQuery(f"unsupported attribute assignment on {model._meta.label}.{name}")
    relation = type(field) is models.ForeignKey
    if relation and name == field.name:
        if kind != "NoneType" and not (isinstance(kind, tuple) and kind[0] == "model" and issubclass(kind[2], field.related_model)):
            raise UnsupportedQuery(f"expected a related model for {field.name}")
        return ast.parse(f"aot_set_relation({ast.unparse(value)}, {ast.unparse(obj)}, {field.attname!r}, "
                         f"{field.name!r}, {field.target_field.attname!r})", mode="eval").body
    if kind != field_kind(field) and not (field.null and kind in ("NoneType", "optional_" + field_kind(field))):
        raise UnsupportedQuery(f"unsupported value for {field.name}")
    # Evaluate the receiver and right hand side once. Python evaluates the RHS first.
    return ast.parse(f"aot_set_field({ast.unparse(value)}, {ast.unparse(obj)}, {field.attname!r}, "
                     f"{field.name if relation else None!r}, {field.primary_key!r})", mode="eval").body


SET_FIELD = """def aot_set_field(value, row, key, relation, primary):
    if relation is not None and row[key] != value:
        row.pop(relation, None)
    row[key] = value
    if primary:
        row['pk'] = value

def aot_set_relation(value, row, key, name, target):
    row[key] = None if value is None else value[target]
    row[name] = value"""


def instance_call(orm, model, receiver, method, node):
    base = getattr(models.Model, method)
    if inspect.getattr_static(model, method) is not base or model._meta.parents or model._meta.proxy:
        raise UnsupportedQuery(f"unsupported model hook {model._meta.label}.{method}")
    options = {kw.arg: ast.literal_eval(kw.value) for kw in node.keywords}
    if node.args or options.get("using") not in (None, "default"):
        raise UnsupportedQuery(f"unsupported database arguments for {method}")
    options.pop("using", None)
    pk = model._meta.pk
    def field_value(field):
        expr = ast.Subscript(ast.Name("row", ast.Load()), ast.Constant(field.attname), ast.Load())
        return expr, ("optional_" if field.null else "") + field_kind(field)
    def query(chain):
        expr, _ = orm.plan(model, model._base_manager, chain, "", lambda arg: arg)
        return ast.unparse(expr)
    lookup = [ast.keyword("pk", field_value(pk))]
    symbol = f"aot_instance_{method}_{len(orm.definitions)}"
    lines = [f"def {symbol}(row):"]
    kind = "NoneType"
    if method == "delete":
        if options:
            raise UnsupportedQuery("unsupported instance deletion arguments")
        result = query([("delete", [], []), ("filter", [], lookup)])
        message = f"{model._meta.object_name} object can't be deleted because its {pk.attname} attribute is set to None."
        lines += ["    if row['pk'] is None:", f"        raise ValueError({message!r})",
                  f"    result = {result}", f"    row[{pk.attname!r}] = None", "    row['pk'] = None", "    return result"]
        kind = ("record_tuple", ("int", "dict"))
    elif method == "refresh_from_db":
        fields = fields_option(model, options.pop("fields", None), allow_pk=True)
        if options:
            raise UnsupportedQuery("unsupported refresh_from_db arguments")
        if fields:
            missing = orm.exception_name(model.DoesNotExist)
            message = f"{model._meta.object_name} matching query does not exist."
            lines.extend(["    if row['pk'] is None:", f"        raise {missing}({message!r})"])
            lines.append(f"    fresh = {query([('get', [], lookup)])}")
        for f in fields:
            lines.append(f"    row[{f.attname!r}] = fresh[{f.attname!r}]")
            if f.primary_key:
                lines.append("    row['pk'] = fresh['pk']")
            if type(f) is models.ForeignKey:
                lines.append(f"    row.pop({f.name!r}, None)")
    else:
        selected = options.pop("update_fields", None)
        force_insert = options.pop("force_insert", False)
        force_update = options.pop("force_update", False)
        if type(force_insert) is not bool or type(force_update) is not bool:
            raise UnsupportedQuery("force_insert and force_update require booleans")
        fields = fields_option(model, selected, allow_pk=False)
        lines.extend(prepare_relations(model, "save"))
        if force_insert and (force_update or selected):
            lines.append("    raise ValueError('Cannot force both insert and updating in model saving.')")
        if options or any(inspect.getattr_static(model, n) is not inspect.getattr_static(models.Model, n)
                          for n in ("save_base", "_save_table", "_do_update", "_do_insert")) or any(
                s.has_listeners(model) for s in (pre_save, post_save)):
            raise UnsupportedQuery("unsupported save options, signals or lifecycle hooks")
        if fields or selected is None:
            changes = [ast.keyword(f.attname, field_value(f)) for f in fields]
            update = query([("update", [], changes), ("filter", [], lookup)]) if fields else query([("exists", [], []), ("filter", [], lookup)])
            if selected is not None or force_update:
                message = "Forced update did not affect any rows." if force_update else "Save with update_fields did not affect any rows."
                error = orm.exception_name(DatabaseError)
                lines += ["    if row['pk'] is None:", "        raise ValueError('Cannot force an update in save() with no primary key.')",
                          f"    if not {update}:", f"        raise {error}({message!r})"]
            else:
                attrs = [ast.keyword(f.attname, field_value(f)) for f in model._meta.concrete_fields if f is not pk]
                insert = query([("create", [], attrs)])
                fallback = query([("create", [], attrs + lookup)])
                retry = "else:" if force_insert else f"elif not {update}:"
                lines += ["    if row['pk'] is None:", f"        fresh = {insert}", "        row.update(fresh)",
                          f"    {retry}", f"        fresh = {fallback}", "        row.update(fresh)"]
    if kind == "NoneType":
        lines.append("    return None")
    orm.definitions.append("\n".join(lines))
    return ast.Call(ast.Name(symbol, ast.Load()), [receiver], []), kind
