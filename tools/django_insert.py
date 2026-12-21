"""Compile one stock QuerySet.create() insert with a database-generated primary key."""
import ast
from types import SimpleNamespace

from django.db import models
from django.db.models.signals import pre_init, post_init, pre_save, post_save
from django.db.models.sql.subqueries import InsertQuery


def compile_insert(model, keywords, convert, symbol, field_kind):
    options = model._meta
    pk = options.pk
    if (options.parents or options.proxy or type(pk) not in {models.AutoField, models.BigAutoField}
            or any(getattr(model, name) is not getattr(models.Model, name) for name in
                   ("__init__", "__setattr__", "save", "save_base", "_save_table", "_do_insert"))
            or any(s.has_listeners(model) for s in (pre_init, post_init, pre_save, post_save))):
        raise ValueError(f"unsupported model insert hooks or primary key on {options.label}")
    explicit_pk = any(kw.arg in ("pk", pk.attname) for kw in keywords)
    fields = [f for f in options.concrete_fields if explicit_pk or f is not pk]
    columns = {f.attname: f for f in fields}
    values = {}
    args = []
    for kw in keywords:
        f = pk if kw.arg == "pk" else columns.get(kw.arg)
        if f is None:
            raise ValueError(f"unsupported create field {kw.arg}")
        expr, kind = convert(kw.value)
        if kind != field_kind(f) and not (f.null and kind in ("NoneType", "optional_" + field_kind(f))):
            raise ValueError(f"unsupported create value for {f.name}")
        values[f.attname] = f"p{len(args)}"
        args.append(expr)
    # Ask Django for the insert statement and column order. Each probe is a valid
    # literal for its field. Runtime bindings replace these before execution.
    probes = {"int": 1, "str": "probe", "bool": True}
    sample = {}
    for f in fields:
        if f.generated or f.has_db_default() or callable(f.default) and f.has_default():
            raise ValueError(f"unsupported create default or generated field {f.name}")
        kind = field_kind(f)
        if f.attname not in values:
            default = f.get_default()
            if default is not None and type(default).__name__ != kind:
                raise ValueError(f"unsupported create default for {f.name}")
            values[f.attname] = repr(default)
        sample[f.attname] = probes[kind]
    query = InsertQuery(model)
    query.insert_values(fields, [SimpleNamespace(**sample)], raw=True)
    compiler = query.get_compiler(using="default")
    compiler.returning_fields = [pk]
    [(sql, probe_params)] = compiler.as_sql()
    if len(probe_params) != len(fields) or " RETURNING " not in sql:
        raise ValueError("SQLite must support INSERT RETURNING with scalar field bindings")
    from django.db.backends.sqlite3.base import SQLiteCursorWrapper
    sql = SQLiteCursorWrapper.convert_query(None, sql) if probe_params else sql
    params = "(" + "".join(values[f.attname] + "," for f in fields) + ")"
    run = f"aot_sql({sql!r}, {params}, True, False)"
    values[pk.attname] = values["pk"] = "rows[0][0]"
    record = "{" + ", ".join(f"{k!r}: {v}" for k, v in values.items()) + "}"
    code = f"def {symbol}({', '.join(f'p{i}' for i in range(len(args)))}):\n    rows = {run}\n    return {record}"
    shape = {f.attname: ("optional_" if f.null else "") + field_kind(f) for f in options.concrete_fields}
    shape["pk"] = shape[pk.attname]
    return code, sql, ast.Call(ast.Name(symbol, ast.Load()), args, []), ("model", tuple(shape.items()), model)
