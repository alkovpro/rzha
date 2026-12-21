"""Compile the supported parts of Django's related-object deletion plan."""
from django.db import connections, models
from django.db.backends.sqlite3.base import SQLiteCursorWrapper
from django.db.models.deletion import Collector, get_candidate_relations_to_delete
from django.db.models.expressions import RawSQL
from django.db.models.sql.subqueries import DeleteQuery, UpdateQuery


def json_values(field, parameter):
    db = connections["default"]
    sql = "SELECT value FROM json_each(%s)"
    if db.vendor == "postgresql":
        column = field.target_field if field.is_relation else field
        sql = f"SELECT value::{column.rel_db_type(db)} FROM jsonb_array_elements_text(%s::jsonb) AS items(value)"
    return RawSQL(sql, (parameter,), output_field=field)


def related_delete(model, symbol, manifest):
    collector = Collector(using="default")
    meta = model._meta
    if meta.parents or meta.proxy or collector._has_signal_listeners(model) or meta.private_fields:
        raise ValueError(f"unsupported delete hooks or inheritance on {meta.label}")
    marker = object()
    ids = json_values(meta.pk, marker)
    cascades, updates = {}, []
    for relation in get_candidate_relations_to_delete(meta):
        field = relation.field
        action = field.remote_field.on_delete
        if action is models.DO_NOTHING:
            continue
        child = relation.related_model
        if not isinstance(field, models.ForeignKey) or field.target_field is not meta.pk:
            raise ValueError(f"unsupported delete relationship {field}")
        condition = models.Q(**{field.attname + "__in": ids})
        if action is models.CASCADE and collector.can_fast_delete(child, from_field=field):
            cascades[child] = cascades.get(child, models.Q()) | condition
        elif action in (models.SET_NULL, models.SET_DEFAULT):
            if action is models.SET_DEFAULT and (callable(field.default) or field.has_db_default()):
                raise ValueError(f"dynamic deletion default on {field}")
            replacement = None if action is models.SET_NULL else field.get_default()
            updates.append((child, condition, field, replacement))
        else:
            raise ValueError(f"unsupported related deletion policy on {field}")
    lines = [f"def {symbol}(rows):", "    if not rows:", "        return (0, {})",
             "    ids = aot_query_json([row[0] for row in rows])", "    total = 0", "    counts = {}"]

    def step(cls, condition, changes=None):
        qs = cls._base_manager.filter(condition).order_by()
        query = qs.query.chain(DeleteQuery if changes is None else UpdateQuery)
        if changes is not None:
            query.add_update_values(changes)
        sql, params = query.get_compiler(using="default").as_sql()
        sql = SQLiteCursorWrapper.convert_query(None, sql)
        bindings = "(" + "".join(("ids" if p is marker else repr(p)) + "," for p in params) + ")"
        lines.append(f"    affected = aot_sql({sql!r}, {bindings}, True, True)")
        if changes is None:
            label = cls._meta.label
            lines.extend(["    if affected:", f"        counts[{label!r}] = affected", "        total = total + affected"])
        manifest.append({"model": cls._meta.label, "operation": "delete" if changes is None else "update", "sql": sql})

    for child, condition in cascades.items():
        step(child, condition)
    for child, condition, field, value in updates:
        step(child, condition, {field.name: value})
    step(model, models.Q(pk__in=ids))
    lines.append("    return (total, counts)")
    return "\n".join(lines)
