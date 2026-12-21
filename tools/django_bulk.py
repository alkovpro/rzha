"""Plan SQLite batch lookups, inserts and updates using Django model metadata."""
import ast

from django.db import connections


def in_bulk(orm, model, manager, chain, convert, fn, known_parent, model_field, field_kind):
    _, args, keywords = chain[0]
    if len(args) > 1 or any(k.arg not in {"id_list", "field_name"} for k in keywords):
        raise ValueError("in_bulk requires an optional ID sequence and literal field_name")
    opts = {k.arg: k.value for k in keywords}
    if args and "id_list" in opts:
        raise ValueError("in_bulk received two ID sequences")
    ids = args[0] if args else opts.get("id_list")
    key = ast.literal_eval(opts["field_name"]) if "field_name" in opts else "pk"
    field = model_field(model, key)
    if (not isinstance(key, str) or "__" in key or field.is_relation or not (
            field.unique or any(tuple(c.fields) == (key,) for c in model._meta.total_unique_constraints))):
        raise ValueError("in_bulk requires a unique scalar model field")
    if any(op in {"values", "values_list", "slice"} for op, _, _ in chain[1:]):
        raise ValueError("in_bulk requires an unsliced model queryset")
    elem = field_kind(field)
    full = ids is None or isinstance(ids, ast.Constant) and ids.value is None
    values = []
    def bind(expr):
        if expr is batch:
            return batch, ("rows", elem)
        code, kind = convert(expr)
        name = ast.Name(f"p{len(values)}", ast.Load())
        values.append(code)
        return name, kind
    batch = ast.Name("batch", ast.Load())
    selection = chain[1:]
    if not full:
        selection = [("filter", [], [ast.keyword(key + "__in", batch)]), *selection]
    if known_parent:
        name, ref = known_parent
        known_parent = name, ast.Name(f"p{len(values)}", ast.Load())
        values.append(ref)
    query, shape = orm.plan(model, manager, selection, "list", bind, fn=fn, known_parent=known_parent)
    params = [f"p{i}" for i in range(len(values))]
    if full:
        lines = [f"    rows = {ast.unparse(query)}"]
    else:
        if isinstance(ids, (ast.List, ast.Tuple)):
            items = [convert(v) for v in ids.elts]
            if any(kind != elem for _, kind in items):
                raise ValueError("in_bulk IDs must match the lookup field")
            source = ast.List([value for value, _ in items], ast.Load())
        else:
            source, kind = convert(ids)
            if kind != ("rows", elem) and not (elem == "str" and kind == "str_list"):
                raise ValueError("in_bulk requires a sequence matching the lookup field")
        params.append("ids")
        values.append(source)
        size = connections["default"].features.max_query_params
        lines = ["    rows = []", f"    for offset in range(0, len(ids), {size}):",
                 f"        batch = ids[offset:offset+{size}]", f"        rows.extend({ast.unparse(query)})"]
    symbol = f"aot_in_bulk_{len(orm.definitions)}"
    lines.extend(["    result = {}", "    for row in rows:", f"        result[row[{key!r}]] = row", "    return result"])
    orm.definitions.append("\n".join([f"def {symbol}({', '.join(params)}):", *lines]))
    return ast.Call(ast.Name(symbol, ast.Load()), values, []), ("model_map", elem, shape[1])


def model_rows(model, items, convert, field_kind):
    fields, pk = model._meta.concrete_fields, model._meta.pk
    types = {f.attname: ("optional_" if f.null else "") + field_kind(f) for f in fields}
    types["pk"] = types[pk.attname]
    shape = ("model", tuple(types.items()), model)
    if isinstance(items, (ast.Tuple, ast.List)):
        entries = [convert(item) for item in items.elts]
        if any(t != shape for _, t in entries):
            raise ValueError("bulk operation inputs must match the queryset model")
        source = ast.List([v for v, _ in entries], ast.Load())
    else:
        source, kind = convert(items)
        if kind != ("rows", shape):
            raise ValueError("bulk operation requires a sequence of model instances")
    return source, shape


def bulk_create(orm, model, args, keywords, convert, field_kind, prepare_relations):
    import inspect
    from types import SimpleNamespace
    from django.db import models
    from django.db.backends.sqlite3.base import SQLiteCursorWrapper
    from django.db.models.sql.subqueries import InsertQuery

    if any(k.arg is None for k in keywords):
        raise ValueError("bulk_create requires fixed argument names")
    bound = inspect.signature(models.QuerySet.bulk_create).bind(None, *args, **{k.arg: k.value for k in keywords}).arguments
    items = bound["objs"]
    fields = list(model._meta.concrete_fields)
    pk = model._meta.pk
    if (model._meta.parents or model._meta.proxy or type(pk) not in (models.AutoField, models.BigAutoField)
            or any(f.generated or f.has_db_default() for f in fields)):
        raise ValueError("bulk_create requires a stock model with scalar fields and an automatic primary key")
    source, shape = model_rows(model, items, convert, field_kind)
    opts = {k: ast.literal_eval(v) for k, v in bound.items() if k not in {"self", "objs"}}
    size = opts.get("batch_size")
    if size is not None and (type(size) is not int or size <= 0):
        raise ValueError("batch_size must be a positive integer")
    change, unique = ([model._meta.get_field(pk.name if name == "pk" else name) for name in opts.get(key) or []]
                      for key in ("update_fields", "unique_fields"))
    ignore = opts.get("ignore_conflicts", False)
    conflict = model._default_manager.all()._check_bulk_create_options(ignore, opts.get("update_conflicts", False), change, unique)
    conn = connections["default"]
    symbol = f"aot_bulk_create_{len(orm.definitions)}"
    helpers = []
    for explicit in (True, False):
        selected = [f for f in fields if explicit or f is not pk]
        if not selected:
            raise ValueError("bulk_create requires a non-primary column")
        probes = {"int": 1, "str": "probe", "bool": True}
        obj = SimpleNamespace(**{f.attname: probes[field_kind(f)] for f in selected})
        query = InsertQuery(model, on_conflict=conflict, update_fields=change, unique_fields=unique)
        query.insert_values(selected, [obj], raw=True)
        compiler = query.get_compiler(using="default")
        compiler.returning_fields = [] if ignore else [pk]
        [(sql, params)] = compiler.as_sql()
        sql = SQLiteCursorWrapper.convert_query(None, sql)
        slot = "(" + ", ".join("?" for _ in selected) + ")"
        token = "VALUES " + slot
        if len(params) != len(selected) or sql.count(token) != 1:
            raise ValueError("unsupported SQLite bulk insert placeholders")
        left, right = sql.split(token)
        orm.queries.append({"model": model._meta.label, "operation": "bulk_create", "sql": sql})
        limit = 65535 // len(selected) if conn.vendor == "postgresql" else conn.ops.bulk_batch_size(selected, [obj])
        batch_size = min(limit, size) if size is not None else limit
        helper = symbol + ("_explicit" if explicit else "_generated")
        helpers.append(helper)
        columns = tuple(f.attname for f in selected)
        statements = [f"def {helper}(items):", "    returned = []", f"    for start in range(0, len(items), {batch_size}):",
                      f"        batch = items[start:start+{batch_size}]", "        params = []", "        for row in batch:",
                      f"            for field in {columns!r}:", "                params.append(row[field])",
                      f"        sql = {left + 'VALUES '!r} + ', '.join([{slot!r}] * len(batch)) + {right!r}",
                      "        returned.extend(aot_sql(sql, tuple(params), True, False))"]
        if not explicit and not ignore:
            statements.extend(["    for row, key in zip(items, returned):", "        row['pk'] = key[0]",
                               f"        row[{pk.attname!r}] = key[0]"])
        orm.definitions.append("\n".join(statements))
    prepare = prepare_relations(model, "bulk_create")
    orm.definitions.append("\n".join([f"def {symbol}_insert(items):",
        f"    {helpers[0]}([row for row in items if row['pk'] is not None])",
        f"    {helpers[1]}([row for row in items if row['pk'] is None])", "    return items"]))
    lines = [f"def {symbol}(source):", "    items = list(source)", "    if not items:", "        return items"]
    if prepare:
        lines += ["    for row in items:", *("    " + line for line in prepare)]
    lines.append(f"    return aot_atomic_call(aot_db_call, ({symbol}_insert, (items,)), False, False)")
    orm.definitions.append("\n".join(lines))
    orm.ensure_database_wrapper()
    return ast.Call(ast.Name(symbol, ast.Load()), [source], []), ("rows", shape)


def bulk_update(orm, model, args, keywords, convert, field_kind, prepare_relations):
    import inspect
    from django.db import models
    from django.db.backends.sqlite3.base import SQLiteCursorWrapper
    from django.db.models.sql.subqueries import UpdateQuery

    if any(k.arg is None for k in keywords):
        raise ValueError("bulk_update requires fixed argument names")
    bound = inspect.signature(models.QuerySet.bulk_update).bind(None, *args, **{k.arg: k.value for k in keywords}).arguments
    names = ast.literal_eval(bound["fields"])
    if not isinstance(names, (tuple, list)) or not names or not all(isinstance(n, str) for n in names):
        raise ValueError("bulk_update requires a fixed nonempty list of field names")
    opts, conn = model._meta, connections["default"]
    fields = list(dict.fromkeys(opts.get_field(n) for n in names))
    if opts.parents or opts.proxy or any(f.primary_key or not f.concrete or f.generated for f in fields):
        raise ValueError("bulk_update requires writable concrete fields on a single table")
    source, _ = model_rows(model, bound["objs"], convert, field_kind)
    limit = (65535 // (2 * len(fields) + 1) if conn.vendor == "postgresql"
             else conn.ops.bulk_batch_size([opts.pk, opts.pk, *fields], []))
    size = ast.literal_eval(bound["batch_size"]) if "batch_size" in bound else None
    if size is not None and (type(size) is not int or size <= 0):
        raise ValueError("batch_size must be a positive integer")
    batch_size = min(limit, size) if size else limit

    # Ask Django for both statement shapes. Only CASE arms and the IN list may grow.
    probes = {"int": 1, "str": "example", "bool": True}
    def statement(count):
        query = model._base_manager.filter(pk__in=list(range(1, count + 1))).query.chain(UpdateQuery)
        changes = {}
        for f in fields:
            value = models.Value(probes[field_kind(f)], output_field=f)
            cases = [models.When(pk=i, then=value) for i in range(1, count + 1)]
            expression = models.Case(*cases, output_field=f)
            if conn.features.requires_casted_case_in_updates:
                from django.db.models.functions import Cast
                expression = Cast(expression, f)
            changes[f.attname] = expression
        query.add_update_values(changes)
        sql, params = query.get_compiler("default").as_sql()
        if len(params) != count * (2 * len(fields) + 1):
            raise ValueError("unsupported bulk_update parameter layout")
        return SQLiteCursorWrapper.convert_query(None, sql)

    import re
    sql = statement(1)
    segments = re.split(r'(WHEN [^?]*\?\) THEN \?|(?<= IN \()\?(?=\)))', sql)
    if len(segments) != 2 * (len(fields) + 1) + 1:
        raise ValueError("unsupported SQLite bulk_update layout")
    two = "".join(part if i % 2 == 0 else (", " if part == "?" else " ").join((part, part))
                  for i, part in enumerate(segments))
    if statement(2) != two:
        raise ValueError("Django's two-row bulk_update plan has an unsupported shape")
    sql_expr = " + ".join(repr(part) if i % 2 == 0 else
                          f"{(', ' if part == '?' else ' ')!r}.join([{part!r}] * len(batch))"
                          for i, part in enumerate(segments))
    symbol = f"aot_bulk_update_{len(orm.definitions)}"
    columns = tuple(f.attname for f in fields)
    orm.queries.append({"model": opts.label, "operation": "bulk_update", "sql": sql})
    orm.definitions.append("\n".join([
        f"def {symbol}_write(items):", "    total = 0", f"    for start in range(0, len(items), {batch_size}):",
        f"        batch = items[start:start+{batch_size}]", "        params = []", f"        for field in {columns!r}:",
        "            for row in batch:", "                params.extend((row['pk'], row[field]))",
        "        params.extend([row['pk'] for row in batch])", f"        sql = {sql_expr}",
        "        total = total + aot_sql(sql, tuple(params), True, True)", "    return total"]))
    lines = [f"def {symbol}(items):", "    if not items:", "        return 0", "    for row in items:",
             "        if row['pk'] is None:", "            raise ValueError('All bulk_update() objects must have a primary key set.')"]
    lines.extend("    " + line for line in prepare_relations(model, "bulk_update", fields))
    lines.append(f"    return aot_atomic_call(aot_db_call, ({symbol}_write, (items,)), False, False)")
    orm.definitions.append("\n".join(lines))
    return ast.Call(ast.Name(symbol, ast.Load()), [source], []), "int"
