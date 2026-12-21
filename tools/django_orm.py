"""Specialize reachable queries using the configured Django SQLite SQL compiler."""
import ast
import builtins
from pathlib import Path
from urllib.parse import quote
from uuid import uuid4

from django_bulk import bulk_create, bulk_update, in_bulk
from django_delete import json_values, related_delete
from django_insert import compile_insert
import django_querysets as querysets
from django.apps import AppConfig, apps
from django.conf import settings
from django.core.exceptions import MultipleObjectsReturned, ObjectDoesNotExist
from django.db import connections, models, utils as db_errors
from django.db.backends.sqlite3.base import SQLiteCursorWrapper
from django.db.transaction import TransactionManagementError
from django.db.models.deletion import Collector
from django.db.models.sql.subqueries import DeleteQuery, UpdateQuery
from django.db.models.expressions import RawSQL
from django.db.models.lookups import BuiltinLookup, Exact, IExact
from django.db.models.query import MAX_GET_RESULTS
from django.db.models.signals import pre_init, post_init
from django.shortcuts import get_list_or_404, get_object_or_404


class UnsupportedQuery(ValueError):
    pass


def check_apps(project):
    for config in apps.get_app_configs():
        if not Path(config.path).resolve().is_relative_to(project) or type(config).ready is not AppConfig.ready:
            raise UnsupportedQuery(f"unsupported installed app initialization: {config.name}")


FIELD_TYPES = {
    models.AutoField: "int", models.BigAutoField: "int", models.IntegerField: "int",
    models.BigIntegerField: "int", models.SmallIntegerField: "int", models.CharField: "str",
    models.TextField: "str", models.SlugField: "str", models.BooleanField: "bool",
}


class Parameter(models.Expression):
    def __init__(self, field, index, binding=None):
        super().__init__(output_field=field)
        self.binding = binding or f"p{index}"

    def as_sql(self, compiler, connection):
        return "%s", [self]


class BoundIExact(IExact):
    def process_rhs(self, compiler, connection):
        # A bound value is available only on the native side. Use SQLite's
        # equivalent of prep_for_iexact_query before LIKE interprets the pattern.
        rhs, params = BuiltinLookup.process_rhs(self, compiler, connection)
        return connection.pattern_esc.format(rhs), params


def field_kind(field):
    output = field.target_field if type(field) == models.ForeignKey else field
    if type(output) not in FIELD_TYPES:
        raise UnsupportedQuery(f"unsupported query field {field}")
    return FIELD_TYPES[type(output)]


def model_field(model, name):
    field = None
    for part in name.split("__"):
        if field is not None:
            if type(field) is not models.ForeignKey:
                raise UnsupportedQuery(f"expected a forward foreign key in {name}")
            model = field.related_model
        field = model._meta.pk if part == "pk" else next(
            (f for f in model._meta.concrete_fields if part in (f.name, f.attname)), None)
        if field is None:
            raise UnsupportedQuery(f"unsupported query field {model._meta.label}.{part}")
    field_kind(field)
    return field


def global_value(node, fn):
    if hasattr(node, "query_global"):
        return node.query_global
    if isinstance(node, ast.Attribute) and isinstance(node.value, ast.Name) and global_value(node.value, fn) is models:
        return getattr(models, node.attr, None)
    if isinstance(node, ast.Name) and node.id not in fn.__code__.co_varnames:
        return fn.__globals__.get(node.id, getattr(builtins, node.id, None))


def update_expression(node, fn, model, field, convert, args):
    if isinstance(node, ast.Call) and global_value(node.func, fn) is models.F:
        if node.keywords or len(node.args) != 1 or not isinstance(node.args[0], ast.Constant):
            raise UnsupportedQuery("F() requires a literal local field name")
        name = node.args[0].value
        if not isinstance(name, str) or "__" in name or field_kind(model_field(model, name)) != field_kind(field):
            raise UnsupportedQuery("F() requires a compatible local field")
        return models.F(name)
    ops = {ast.Add: lambda a, b: a + b, ast.Sub: lambda a, b: a - b, ast.Mult: lambda a, b: a * b}
    if isinstance(node, ast.BinOp) and type(node.op) in ops and field_kind(field) == "int":
        left = update_expression(node.left, fn, model, field, convert, args)
        right = update_expression(node.right, fn, model, field, convert, args)
        return ops[type(node.op)](left, right)
    value, kind = convert(node)
    if kind != field_kind(field) and not (field.null and kind in ("NoneType", "optional_" + field_kind(field))):
        raise UnsupportedQuery(f"unsupported update value for {field.name}")
    args.append(value)
    return Parameter(field, len(args) - 1)


def planned_aggregate(qs, expressions):
    """Capture the outer query after Django has planned its joins, groups and subquery."""
    alias = "_aot_" + uuid4().hex
    connection = connections["default"].copy(alias)
    get_compiler = connection.ops.compiler
    queries = []

    def planning_compiler(name):
        class Planner(get_compiler(name)):
            def execute_sql(self, *args, **kwargs):
                queries.append(self.query)
                return None
        return Planner

    connection.ops.compiler = planning_compiler
    connections[alias] = connection
    try:
        qs.query.clone().get_aggregation(alias, expressions)
    finally:
        del connections[alias]
    query, = queries
    return query


def query_field(qs, name):
    if name in qs.query.annotations:
        return qs.query.annotations[name].output_field
    return model_field(qs.model, name)


def aggregates(qs, positional, keywords, fn):
    expressions = {}
    empty = {}
    requested = [(kw.arg, kw.value) for kw in keywords] + [(None, v) for v in positional]
    for alias, node in requested:
        agg = global_value(node.func, fn) if isinstance(node, ast.Call) else None
        if agg not in (models.Count, models.Min, models.Max, models.Sum, models.Avg) or len(node.args) != 1:
            raise UnsupportedQuery("aggregate requires a built-in aggregate and one field")
        field = ast.literal_eval(node.args[0])
        if not isinstance(field, str):
            raise UnsupportedQuery("aggregate requires a literal field name")
        if field != "*" or agg is not models.Count:
            try:
                value_kind = field_kind(query_field(qs, field))
            except UnsupportedQuery:
                # COUNT also accepts a reverse relation, including its default query name.
                if agg is not models.Count or field not in {r.name for r in qs.model._meta.related_objects}:
                    raise
                value_kind = "int"
            if agg in (models.Avg, models.Sum) and value_kind != "int":
                raise UnsupportedQuery("sum and average require integer fields")
        options = {k.arg: ast.literal_eval(k.value) for k in node.keywords}
        if options.keys() - {"distinct", "default"} or type(options.get("distinct", False)) is not bool:
            raise UnsupportedQuery("unsupported aggregate options")
        if options.get("default") is not None and type(options["default"]) not in (str, int, float, bool):
            raise UnsupportedQuery("aggregate default must be scalar")
        expression = agg(field, **options)
        alias = alias if alias is not None else expression.default_alias
        expressions[alias] = expression
        empty[alias] = options.get("default", expression.empty_result_set_value)
    return expressions, empty


def aggregate_query(qs, positional, keywords, fn):
    expressions, empty = aggregates(qs, positional, keywords, fn)
    query = planned_aggregate(qs, expressions)
    fields = {}
    for alias in expressions:
        column = query.annotations[alias].output_field
        fields[alias] = "float" if type(column) is models.FloatField else field_kind(column)
        if empty[alias] is not None:
            empty[alias] = column.to_python(empty[alias])
    return query, fields, empty



def checked_model(model):
    if (model.__init__ is not models.Model.__init__ or model.from_db.__func__ is not models.Model.from_db.__func__
            or model.__getattribute__ is not object.__getattribute__ or pre_init.has_listeners(model)
            or post_init.has_listeners(model) or model._meta.parents):
        raise UnsupportedQuery(f"custom model construction requires runtime execution for {model._meta.label}")


def column_value(field, index):
    value = f"row[{index}]"
    return f"(None if {value} is None else {value} == 1)" if type(field) is models.BooleanField else value


def joined_records(compiler, info):
    values = {}
    for child in info.get("related_klass_infos", ()):
        field, model = child["field"], child["model"]
        if child["reverse"] or type(field) is not models.ForeignKey:
            raise UnsupportedQuery("select_related requires forward foreign keys")
        checked_model(model)
        attrs = {}
        for index in child["select_fields"]:
            column = compiler.select[index][0].target
            field_kind(column)
            attrs[column.attname] = column_value(column, index)
        primary = attrs[model._meta.pk.attname]
        attrs["pk"] = primary
        attrs.update(joined_records(compiler, child))
        record = "{" + ", ".join(f"{k!r}: {v}" for k, v in attrs.items()) + "}"
        values[field.name] = f"(None if {primary} is None else {record})"
    return values


def lookup_predicate(qs, keywords, convert, args, compiler, empty_guards=None, negated=False):
    filters = {}
    conditions = []
    for kw in keywords:
        if kw.arg is None:
            raise UnsupportedQuery("query keyword unpacking is unsupported")
        lookup, sep, suffix = kw.arg.rpartition("__")
        if sep and suffix == "range":
            field = query_field(qs, lookup)
            bounds = kw.value
            if (not isinstance(bounds, (ast.Tuple, ast.List)) or len(bounds.elts) != 2
                    or field.get_lookup("range").__module__ != "django.db.models.lookups"):
                raise UnsupportedQuery("range requires two scalar bounds and a stock lookup")
            params = []
            for expr in bounds.elts:
                bound, kind = convert(expr)
                if kind != field_kind(field):
                    raise UnsupportedQuery(f"range bounds must match {lookup}")
                params.append(Parameter(field, len(args)))
                args.append(bound)
            filters[kw.arg] = tuple(params)
            continue
        if sep and suffix == "iexact":
            field = query_field(qs, lookup)
            bound, kind = convert(kw.value)
            if kind != "str" or field_kind(field) != "str" or field.get_lookup("iexact") is not IExact:
                raise UnsupportedQuery("iexact requires a stock text lookup and a string")
            conditions.append(models.Q(BoundIExact(models.F(lookup), Parameter(field, len(args)))))
            args.append(bound)
            continue
        if sep and suffix == "in":
            field = query_field(qs, lookup)
            if field.get_lookup("in").__module__ not in {"django.db.models.lookups", "django.db.models.fields.related_lookups"}:
                raise UnsupportedQuery("custom IN lookup requires runtime execution")
            if isinstance(kw.value, (ast.List, ast.Tuple)):
                try:
                    items = ast.literal_eval(kw.value)
                except ValueError as error:
                    raise UnsupportedQuery("IN literals must have constant members") from error
                expected = {"str": str, "int": int, "bool": bool}[field_kind(field)]
                if any(item is not None and type(item) is not expected for item in items):
                    raise UnsupportedQuery("IN literal values must match the lookup field")
                # Django discards None from a direct RHS and collapses an empty IN.
                items = tuple(dict.fromkeys(item for item in items if item is not None))
                if not items:
                    filters[kw.arg] = json_values(field, "[]")
                else:
                    filters[kw.arg] = items
                continue
            value, kind = convert(kw.value)
            element = "str" if kind == "str_list" else kind[1] if isinstance(kind, tuple) and kind[0] == "rows" else None
            if element not in ("str", "int", "bool") or element != field_kind(field):
                raise UnsupportedQuery("dynamic IN requires scalar items matching the lookup field")
            # Bind one JSON array so runtime input length never changes the SQL.
            parameter = Parameter(field, len(args), f"aot_query_json(p{len(args)})")
            filters[kw.arg] = json_values(field, parameter)
            compiler.uses_in_list = True
            args.append(value)
            continue
        if sep and suffix == "isnull":
            field = query_field(qs, lookup)
            if not isinstance(kw.value, ast.Constant) or type(kw.value.value) is not bool:
                raise UnsupportedQuery("isnull requires a literal boolean")
            filters[kw.arg] = kw.value.value
            continue
        text_lookups = {"contains", "icontains", "startswith", "istartswith", "endswith", "iendswith"}
        has_lookup = sep and suffix in text_lookups | {"exact", "gte", "gt", "lte", "lt"}
        op_name = suffix if has_lookup else "exact"
        field = query_field(qs, lookup if has_lookup else kw.arg)
        if op_name in text_lookups and field_kind(field) != "str":
            raise UnsupportedQuery(f"text lookup requires a text field: {kw.arg}")
        value, kind = convert(kw.value)
        if kind == "NoneType" and isinstance(value, ast.Constant) and op_name == "exact":
            filters[kw.arg] = None
            continue
        if op_name == "exact" and kind == "optional_" + field_kind(field):
            arg = len(args)
            args.append(value)
            valid = f"p{arg} is not None"
            if kind == "optional_int":
                valid += f" and -9223372036854775808 <= p{arg} and p{arg} <= 9223372036854775807"
            bound = Parameter(field, arg, f"p{arg} if {valid} else None")
            missing = Exact(Parameter(models.BooleanField(), arg, f"p{arg} is None"), True)
            null_field = kw.arg.removesuffix("__exact") + "__isnull"
            conditions.append(models.Q(**{kw.arg: bound}) | (models.Q(missing) & models.Q(**{null_field: True})))
            continue
        if kind != field_kind(field):
            raise UnsupportedQuery(f"expected {field_kind(field)} for {kw.arg}")
        if field.get_lookup(op_name).__module__ not in {"django.db.models.lookups", "django.db.models.fields.related_lookups"}:
            raise UnsupportedQuery("custom lookup requires runtime evaluation")
        arg = len(args)
        args.append(value)
        if kind == "int" and op_name != "exact":
            minimum, maximum = connections["default"].ops.integer_field_range(field.get_internal_type())
            lower = op_name in ("gt", "gte")
            impossible = f"p{arg} > {maximum}" if lower else f"p{arg} < {minimum}"
            if empty_guards is not None:
                empty_guards.append(impossible)
            everything = f"p{arg} < {minimum}" if lower else f"p{arg} > {maximum}"
            bind = Parameter(field, arg, f"max({minimum}, min({maximum}, p{arg}))")
            # Pinned Django turns an always-true overflow comparison into
            # FullResultSet, including NULL rows. Preserve that branch.
            bypass = models.Q(Exact(Parameter(models.BooleanField(), arg, everything), True))
            if negated:
                bypass &= models.Q(**{lookup + "__isnull": False})
            clause = models.Q(**{kw.arg: bind}) | bypass
            clause &= models.Q(Exact(Parameter(models.BooleanField(), arg, f"not ({impossible})"), True))
            conditions.append(clause)
        else:
            if kind == "int":
                fits = f"-9223372036854775808 <= p{arg} and p{arg} <= 9223372036854775807"
                if empty_guards is not None:
                    empty_guards.append(f"not ({fits})")
                bind = Parameter(field, arg, f"p{arg} if {fits} else 0")
                conditions.append(models.Q(**{kw.arg: bind}) & models.Q(Exact(Parameter(models.BooleanField(), arg, fits), True)))
                continue
            filters[kw.arg] = Parameter(field, arg)
    return models.Q(*conditions, **filters)


def combined_predicate(node, qs, fn, convert, args, compiler, negated=False):
    def nested(child, invert=False):
        return combined_predicate(child, qs, fn, convert, args, compiler, negated != invert)
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Invert):
        return ~nested(node.operand, invert=True)
    if isinstance(node, ast.BinOp):
        left, right = nested(node.left), nested(node.right)
        if isinstance(node.op, ast.BitAnd):
            return left & right
        if isinstance(node.op, ast.BitOr):
            return left | right
        if isinstance(node.op, ast.BitXor):
            return left ^ right
    if isinstance(node, ast.Call) and global_value(node.func, fn) is models.Q:
        children = [nested(arg) for arg in node.args]
        if any(k.arg in {"_connector", "_negated"} for k in node.keywords):
            raise UnsupportedQuery("custom Q connectors require runtime planning")
        return models.Q(*children) & lookup_predicate(qs, node.keywords, convert, args, compiler, negated=negated)
    raise UnsupportedQuery("positional filters require Q expressions combined with &, |, ^ or ~")


class QueryCompiler:
    def __init__(self):
        self.definitions = []
        self.queries = []
        self.relations = {}
        self.prefetchers = {}
        self.reverse_managers = {}
        self.materializers = {}
        self.cache_mutators = set()
        self.has_result_cache = False
        self.uses_in_list = False
        self.has_database_wrapper = False
        self.exceptions = {}

    def exception_name(self, exc):
        if exc is Exception:
            return "Exception"
        if not isinstance(exc, type) or not issubclass(exc, (ObjectDoesNotExist, MultipleObjectsReturned, db_errors.Error)):
            return None
        if exc not in self.exceptions:
            if len(exc.__bases__) != 1:
                raise UnsupportedQuery("multiple-inheritance model exceptions require additional support")
            parent = self.exception_name(exc.__base__)
            symbol = f"AotModelError{len(self.exceptions)}"
            self.exceptions[exc] = symbol
            self.definitions.append(f"class {symbol}({parent}):\n    pass")
        return self.exceptions[exc]

    def handler(self, expr, fn):
        if isinstance(expr, ast.Attribute) and expr.attr in ("DoesNotExist", "MultipleObjectsReturned"):
            model = global_value(expr.value, fn)
            if isinstance(model, type) and issubclass(model, models.Model):
                return self.exception_name(getattr(model, expr.attr))
        if isinstance(expr, ast.Name):
            exc = global_value(expr, fn)
            if exc in (ObjectDoesNotExist, MultipleObjectsReturned, db_errors.Error, db_errors.DatabaseError, db_errors.IntegrityError, db_errors.OperationalError, TransactionManagementError):
                return self.exception_name(exc)

    def ensure_database_wrapper(self):
        if not self.has_database_wrapper:
            # Convert the backend exceptions at the ORM boundary, as Django does.
            handlers = []
            for cls in (db_errors.IntegrityError, db_errors.OperationalError, db_errors.DatabaseError):
                name = self.exception_name(cls)
                handlers.append(f"    except aot_sql_{cls.__name__} as error:\n        raise {name}(str(error))")
            self.definitions.append("def aot_db_call(query, args):\n    try:\n        return query(*args)\n" + "\n".join(handlers))
            self.has_database_wrapper = True

    def database_call(self, call):
        self.ensure_database_wrapper()
        return ast.Call(ast.Name("aot_db_call", ast.Load()), [call.func, ast.Tuple(call.args, ast.Load())], [])

    def related(self, model, attr, record):
        field = next((f for f in model._meta.fields if f.name == attr and type(f) is models.ForeignKey), None)
        if not field:
            return
        if field not in self.relations:
            related = field.related_model
            boxed = ast.Subscript(ast.Name("record", ast.Load()), ast.Constant(field.attname), ast.Load())
            filters = [ast.keyword(field.target_field.name, (boxed, field_kind(field)))]
            value, kind = self.plan(related, related._base_manager, [("get", [], filters)], "", lambda arg: arg)
            symbol = f"aot_related_{len(self.relations)}"
            self.definitions.append(f"def {symbol}(record):\n"
                                    f"    if {attr!r} not in record:\n"
                                    f"        record[{attr!r}] = None if record[{field.attname!r}] is None else {ast.unparse(value)}\n"
                                    f"    return record[{attr!r}]")
            self.relations[field] = symbol, kind
        symbol, kind = self.relations[field]
        return ast.Call(ast.Name(symbol, ast.Load()), [record], []), kind

    def get_or_create(self, model, manager, keywords, convert, update=False):
        arguments, lookup, defaults = [], {}, {}
        creation = None
        def bind(expr):
            value, kind = convert(expr)
            arguments.append(value)
            return ast.Name(f"p{len(arguments) - 1}", ast.Load()), kind
        for kw in keywords:
            if kw.arg == "defaults" or update and kw.arg == "create_defaults":
                if isinstance(kw.value, ast.Constant) and kw.value.value is None:
                    continue
                if not isinstance(kw.value, ast.Dict):
                    raise UnsupportedQuery("expected a literal mapping for get_or_create defaults")
                values = {}
                for key, expr in zip(kw.value.keys, kw.value.values):
                    if not isinstance(key, ast.Constant) or not isinstance(key.value, str):
                        raise UnsupportedQuery("expected literal field names in defaults")
                    values[key.value] = bind(expr)
                if kw.arg == "defaults":
                    defaults = values
                else:
                    creation = values
            elif kw.arg is None:
                raise UnsupportedQuery("get_or_create requires named lookup fields")
            else:
                lookup[kw.arg] = bind(kw.value)
        def operation(op, fields):
            kwargs = [ast.keyword(key, val) for key, val in fields.items()]
            return self.plan(model, manager, [(op, [], kwargs)], "", lambda arg: arg)
        get, shape = operation("get", lookup)
        fields = {key: val for key, val in lookup.items() if "__" not in key}
        create, _ = operation("create", {**fields, **(defaults if creation is None else creation)})
        missing = self.exception_name(model.DoesNotExist)
        integrity = self.exception_name(db_errors.IntegrityError)
        symbol = f"aot_get_or_create_{len(self.definitions)}"
        self.definitions.append(f"def {symbol}({', '.join(f'p{i}' for i in range(len(arguments)))}):\n"
            f"    try:\n        return ({ast.unparse(get)}, False)\n"
            f"    except {missing}:\n        pass\n"
            f"    try:\n        return (aot_atomic_call(aot_db_call, ({ast.unparse(create.args[0])}, {ast.unparse(create.args[1])})), True)\n"
            f"    except {integrity}:\n"
            f"        try:\n            return ({ast.unparse(get)}, False)\n"
            f"        except {missing}:\n            pass\n"
            "        raise")
        result = ast.Call(ast.Name(symbol, ast.Load()), arguments, [])
        if update:
            # Stock SQLite select_for_update() is a no-op. The outer atomic
            # block still covers the lookup and the existing-row update.
            updater = f"aot_update_or_create_{len(self.definitions)}"
            params = ", ".join(f"p{i}" for i in range(len(arguments)))
            lines = [f"def {updater}({params}):", f"    row, created = {symbol}({params})",
                     "    if created:", "        return (row, True)"]
            if defaults:
                changes = []
                for key, (value, kind) in defaults.items():
                    f = model_field(model, key)
                    if f.primary_key or key != f.attname or "__" in key:
                        raise UnsupportedQuery("update_or_create defaults require local non-primary-key columns")
                    changes.append(ast.keyword(key, (value, kind)))
                    lines.append(f"    row[{key!r}] = {ast.unparse(value)}")
                pk = ast.parse("row['pk']", mode="eval").body
                query, _ = self.plan(model, manager, [("update", [], changes),
                    ("filter", [], [ast.keyword("pk", (pk, field_kind(model._meta.pk)))])], "", lambda x: x)
                error = self.exception_name(db_errors.DatabaseError)
                lines += [f"    if not {ast.unparse(query)}:",
                          f"        raise {error}('Save with update_fields did not affect any rows.')"]
            lines.append("    return (row, False)")
            self.definitions.append("\n".join(lines))
            result = ast.Call(ast.Name("aot_atomic_call", ast.Load()), [ast.Name(updater, ast.Load()), ast.Tuple(arguments, ast.Load())], [])
        return result, ("record_tuple", (shape, "bool"))


    def generic(self, model, manager, lookups, ordering, detail, limit_offset=()):
        chain = [("get" if detail else "all", [], [ast.keyword(k, v) for k, v in lookups.items()])]
        if ordering:
            chain.append(("order_by", [ast.Constant(k) for k in ordering], []))
        return self.plan(model, manager, chain, "get404" if detail else "models", lambda arg: arg, limit_offset)

    def prefetcher(self, model, path):
        key = model, path
        if key in self.prefetchers:
            return self.prefetchers[key]
        field = next((f for f in model._meta.fields if f.name == path and type(f) is models.ForeignKey), None)
        if field is None:
            raise UnsupportedQuery("prefetch_related requires a forward foreign key")
        target = field.target_field
        ids = ast.Name("keys", ast.Load())
        related = field.related_model
        query, _ = self.plan(related, related._base_manager, [("filter", [], [
            ast.keyword(target.attname + "__in", (ids, ("rows", field_kind(target))))])], "list", lambda arg: arg)
        name = f"aot_prefetch_{len(self.prefetchers)}"
        self.definitions.append("\n".join([
            f"def {name}(records):",
            f"    pending = [record for record in records if {field.name!r} not in record]",
            f"    keys = list(dict.fromkeys([record[{field.attname!r}] for record in pending if record[{field.attname!r}] is not None]))",
            "    found = {}", "    if keys:", f"        for item in {ast.unparse(query)}:",
            f"            found[item[{target.attname!r}]] = item", "    for record in pending:",
            f"        record[{field.name!r}] = found.get(record[{field.attname!r}])",
            "    return records"]))
        self.prefetchers[key] = name
        return name

    def reverse_manager(self, field, record):
        if field not in self.reverse_managers:
            slot = ast.Name("parent_key", ast.Load())
            slot.query_slot = 0
            filters = [("filter", [], [ast.keyword(field.attname, slot)])]
            shape = querysets.QueryShape(field.model, field.model._default_manager, filters,
                                         (field_kind(field), "model"), field.name)
            name = f"aot_reverse_manager_{len(self.reverse_managers)}"
            msg = f"{field.related_model.__name__!r} instance needs to have a primary key value before this relationship can be used."
            if field.target_field.null:
                raise UnsupportedQuery("reverse queries require a nonnullable foreign key target")
            self.definitions.append(f"def {name}(parent):\n    if parent['pk'] is None:\n        raise ValueError({msg!r})\n"
                                    f"    return {{'args': (parent[{field.target_field.attname!r}], parent), 'rows': None}}")
            self.reverse_managers[field] = name, shape
        name, shape = self.reverse_managers[field]
        return ast.Call(ast.Name(name, ast.Load()), [record], []), shape

    def materializer(self, shape, convert):
        if shape not in self.materializers:
            state = ast.Name("state", ast.Load())
            rows, kind = querysets.execute(self, state, shape, [], "list", None, convert, None, list)
            name = f"aot_materialize_{len(self.materializers)}"
            self.definitions.append(f"def {name}(state):\n    return {ast.unparse(rows)}")
            self.materializers[shape] = name, kind
        return self.materializers[shape]

    def compile(self, node, fn, convert, env):
        if not isinstance(node, (ast.Call, ast.Subscript)):
            return
        expr = node
        target = global_value(node.func, fn) if isinstance(node, ast.Call) else None
        if target in (get_object_or_404, get_list_or_404):
            if not node.args:
                return
            subject, *predicates = node.args
            if target is get_object_or_404:
                mode, operation = "get404", "get"
            else:
                mode, operation = "list", "filter"
            chain = [(operation, predicates, node.keywords)]
            model = global_value(subject, fn)
            if isinstance(model, type) and issubclass(model, models.Model):
                value, kind = self.plan(model, model._default_manager, chain, mode, convert, fn=fn)
            else:
                state, kind = convert(subject)
                if not isinstance(kind, tuple) or kind[0] != "queryset":
                    raise UnsupportedQuery("Django lookup shortcut requires a model or queryset")
                shape = kind[1]
                holder = ast.Name("state", ast.Load())
                # Specialize the lookup once and preserve evaluation order of its arguments.
                external = []
                def bind(expr):
                    result, dtype = convert(expr)
                    external.append(result)
                    return ast.Name(f"p{len(external)-1}", ast.Load()), dtype
                query, kind = querysets.execute(self, holder, shape, chain, mode, None, bind, fn, target)
                symbol = f"aot_lookup_shortcut_{len(self.definitions)}"
                params = ["state", *(f"p{i}" for i in range(len(external)))]
                self.definitions.append(f"def {symbol}({', '.join(params)}):\n    return {ast.unparse(query)}")
                value = ast.Call(ast.Name(symbol, ast.Load()), [state, *external], [])
            if target is get_list_or_404:
                name = "aot_nonempty_rows"
                if name not in self.cache_mutators:
                    self.definitions.append("def aot_nonempty_rows(rows):\n    if not rows:\n        raise AotHttp404()\n    return rows")
                    self.cache_mutators.add(name)
                value = ast.Call(ast.Name(name, ast.Load()), [value], [])
            return value, kind
        mode = "list" if target in (list, len, bool) else ""
        if mode == "list":
            if len(node.args) != 1 or node.keywords:
                return
            expr = node.args[0]
        selector = None
        if isinstance(expr, ast.Subscript):
            selector = expr.slice
            expr = expr.value
            if isinstance(selector, ast.Slice) != (mode == "list"):
                return
            shape = env.get(expr.id) if isinstance(expr, ast.Name) else None
            if not ((isinstance(shape, tuple) and shape[0] == "queryset") or (
                    isinstance(expr, ast.Call) and isinstance(expr.func, ast.Attribute) and expr.func.attr in querysets.REFINEMENTS)):
                return
            mode = "list"
        chain = []
        while True:
            if isinstance(expr, ast.Call) and isinstance(expr.func, ast.Attribute):
                chain.append((expr.func.attr, expr.args, expr.keywords))
                expr = expr.func.value
            elif isinstance(expr, ast.Subscript) and isinstance(expr.slice, ast.Slice) and chain:
                chain.append(("slice", [expr.slice], []))
                expr = expr.value
            else:
                break
        shape = env.get(expr.id) if isinstance(expr, ast.Name) else None
        if isinstance(expr, ast.Attribute) and isinstance(expr.value, ast.Name) and chain:
            parent_type = env.get(expr.value.id)
            if isinstance(parent_type, tuple) and parent_type[0] == "model":
                relation = next((r for r in parent_type[2]._meta.related_objects
                                 if not r.hidden and r.get_accessor_name() == expr.attr), None)
                if relation is not None and type(relation.field) is models.ForeignKey:
                    field = relation.field
                    holder, prior = self.reverse_manager(field, expr.value)
                    if chain[0][0] == "create" and len(chain) == 1:
                        if chain[0][1] or any(k.arg in (field.name, field.attname) for k in chain[0][2]):
                            raise UnsupportedQuery("expected related create fields without a parent override")
                        parent_key = querysets.subscript(querysets.subscript(holder, "args"), 0)
                        marker = ast.Name("related_key", ast.Load())
                        def bind(value):
                            return (parent_key, field_kind(field)) if value is marker else convert(value)
                        call, kind = self.plan(field.model, field.model._default_manager,
                            [("create", [], [*chain[0][2], ast.keyword(field.attname, marker)])], "", bind)
                        name = "aot_related_created"
                        if name not in self.cache_mutators:
                            self.definitions.append(f"def {name}(row, key, parent):\n    row[key] = parent\n    return row")
                            self.cache_mutators.add(name)
                        return ast.Call(ast.Name(name, ast.Load()), [call, ast.Constant(field.name), expr.value], []), kind
                    expr, shape = holder, ("queryset", prior)
        if isinstance(shape, tuple) and shape[0] == "queryset":
            prior = shape[1]
            if not mode and chain and chain[0][0] in querysets.REFINEMENTS:
                return querysets.freeze(prior.model, prior.manager, chain, expr, prior, convert, fn, global_value)
            if mode == "list" and not chain and selector is None:
                name, kind = self.materializer(prior, convert)
                rows = ast.Call(ast.Name(name, ast.Load()), [expr], [])
                if target is list:
                    return rows, kind
                return ast.Call(ast.Name(target.__name__, ast.Load()), [rows], []), "int" if target is len else "bool"
            return querysets.execute(self, expr, prior, chain, mode, selector, convert, fn, target)
        if not chain or not isinstance(expr, ast.Attribute):
            return
        model = global_value(expr.value, fn)
        if not isinstance(model, type) or not issubclass(model, models.Model):
            return
        mgr = getattr(model, expr.attr, None)
        if not mode and chain and chain[0][0] in querysets.REFINEMENTS:
            return querysets.freeze(model, mgr, chain, None, None, convert, fn, global_value)
        record, kind = self.plan(model, mgr, chain, mode, convert, fn=fn, selector=selector)
        if mode == "list" and target in (len, bool):
            return ast.Call(ast.Name(target.__name__, ast.Load()), [record], []), "int" if target is len else "bool"
        return record, kind

    @staticmethod
    def database_uri():
        db = connections["default"].settings_dict
        name = str(db["NAME"])
        if db["ENGINE"] == "django.db.backends.postgresql":
            if (settings.DATABASE_ROUTERS or db["OPTIONS"] or db["ATOMIC_REQUESTS"] or
                    not db["AUTOCOMMIT"] or db["USER"] or db["PASSWORD"]):
                raise UnsupportedQuery("PostgreSQL requires default transaction handling and libpq authentication")
            return "postgresql:"
        if (settings.DATABASE_ROUTERS or db["ENGINE"] != "django.db.backends.sqlite3" or
                db["OPTIONS"] or db["ATOMIC_REQUESTS"] or not db["AUTOCOMMIT"] or
                not name or name == ":memory:" or name.startswith("file:")):
            raise UnsupportedQuery("query requires the default file-backed SQLite configuration")
        return "file:" + quote(name, safe="/")

    def plan(self, model, mgr, chain, mode, convert, limit_offset=(), fn=None, selector=None, known_parent=None):
        if type(mgr) is not models.Manager or mgr._queryset_class is not models.QuerySet:
            raise UnsupportedQuery("expected a standard Django model manager")
        if chain and chain[0][0] == "bulk_update" and not mode:
            if any(op != "all" for op, _, _ in chain[1:]):
                raise UnsupportedQuery("bulk_update requires an unfiltered queryset")
            from django_model_methods import prepare_relations
            return bulk_update(self, model, chain[0][1], chain[0][2], convert, field_kind, prepare_relations)
        if chain and chain[0][0] == "bulk_create" and not mode:
            from django_model_methods import prepare_relations
            return bulk_create(self, model, chain[0][1], chain[0][2], convert, field_kind, prepare_relations)
        if chain and chain[0][0] == "in_bulk" and not mode:
            return in_bulk(self, model, mgr, chain, convert, fn, known_parent, model_field, field_kind)
        if len(chain) == 1 and chain[0][0] in {"get_or_create", "update_or_create"} and not mode and not chain[0][1]:
            return self.get_or_create(model, mgr, chain[0][2], convert, update=chain[0][0] == "update_or_create")
        if len(chain) == 1 and chain[0][0] == "create" and not mode and not chain[0][1]:
            try:
                code, sql, call, kind = compile_insert(model, chain[0][2], convert,
                                                       f"aot_insert_{len(self.queries)}", field_kind)
            except ValueError as error:
                raise UnsupportedQuery(str(error)) from error
            self.definitions.append(code)
            self.queries.append({"model": model._meta.label, "operation": "create", "sql": sql})
            return self.database_call(call), kind
        args, guards = [], []
        qs = mgr.all()
        names = []
        projection = None
        prefetch = []
        flat = False
        def model_names():
            return [*(f.attname for f in model._meta.concrete_fields), *qs.query.annotation_select]

        for index, (op, positional, keywords) in enumerate(reversed(chain)):
            last = index == len(chain) - 1
            if op in {"filter", "exclude", "get"}:
                conditions = [combined_predicate(arg, qs, fn, convert, args, self, op == "exclude") for arg in positional]
                conditions.append(lookup_predicate(qs, keywords, convert, args, self, guards if op != "exclude" else None, op == "exclude"))
                qs = qs.exclude(*conditions) if op == "exclude" else qs.filter(*conditions)
                if op == "get":
                    if not last or mode == "list":
                        raise UnsupportedQuery("get() must terminate the query")
                    mode = mode or "get"
                    names = names or model_names()
                    qs = qs.order_by()[:MAX_GET_RESULTS]
            elif op in {"first", "last"} and last and not mode and not positional and not keywords:
                mode = op
                if qs.ordered:
                    if op == "last":
                        qs = qs.reverse()
                else:
                    qs = qs.order_by("pk" if op == "first" else "-pk")
                names = names or model_names()
                qs = qs[:1]
            elif op == "annotate" and (positional or keywords):
                if any(k.arg is None for k in keywords):
                    raise UnsupportedQuery("annotate keyword unpacking requires runtime planning")
                expressions, _ = aggregates(qs, positional, keywords, fn)
                qs = qs.annotate(**expressions)
                if projection:
                    names = list(dict.fromkeys([*names, *expressions]))
            elif op == "aggregate" and last and not mode and (positional or keywords):
                if any(kw.arg is None for kw in keywords):
                    raise UnsupportedQuery("aggregate keyword unpacking is unsupported")
                mode = "aggregate"
                query, aggregate_types, aggregate_empty = aggregate_query(qs, positional, keywords, fn)
            elif op == "delete" and last and not mode and not positional and not keywords:
                if Collector(using="default").can_fast_delete(qs):
                    mode = "delete"
                    query = qs.order_by().query.chain(DeleteQuery)
                else:
                    mode = "related_delete"
                    self.uses_in_list = True
                    delete_helper = f"aot_delete_related_{len(self.definitions)}"
                    try:
                        self.definitions.append(related_delete(model, delete_helper, self.queries))
                    except ValueError as error:
                        raise UnsupportedQuery(str(error)) from error
                    qs = qs.order_by().values_list("pk")

            elif op == "update" and last and not mode and not positional and keywords:
                mode = "update"
                if model._meta.parents:
                    raise UnsupportedQuery("multi-table model updates require a transaction")
                changes = {}
                for kw in keywords:
                    if not kw.arg or "__" in kw.arg:
                        raise UnsupportedQuery("update requires a local model field")
                    field = model_field(model, kw.arg)
                    changes[kw.arg] = update_expression(kw.value, fn, model, field, convert, args)
                query = qs.order_by().query.chain(UpdateQuery)
                query.add_update_values(changes)
            elif op in {"count", "exists"} and last and not mode and not positional and not keywords:
                mode = op
                if op == "exists":
                    query = qs.query.exists()
                else:
                    query = planned_aggregate(qs, {"__count": models.Count("*")})
            elif op == "slice":
                bounds = positional[0]
                if bounds.step is not None or any(x is not None and not (
                        isinstance(x, ast.Constant) and type(x.value) is int and x.value >= 0)
                        for x in (bounds.lower, bounds.upper)):
                    raise UnsupportedQuery("intermediate queryset slices require fixed nonnegative integer bounds")
                qs = qs[bounds.lower.value if bounds.lower else None:bounds.upper.value if bounds.upper else None]
            elif op == "distinct" and not positional and not keywords:
                qs = qs.distinct()
            elif op == "prefetch_related" and not keywords:
                fields = [ast.literal_eval(arg) for arg in positional]
                if fields == [None]:
                    prefetch.clear()
                elif all(isinstance(field, str) and field for field in fields):
                    prefetch.extend(fields)
                else:
                    raise UnsupportedQuery("prefetch_related requires literal field names")
            elif op == "select_related" and not keywords:
                qs = qs.select_related(*(ast.literal_eval(arg) for arg in positional))
            elif op == "order_by" and not keywords:
                order = [ast.literal_eval(a) for a in positional]
                for item in order:
                    query_field(qs, item.removeprefix("-"))
                qs = qs.order_by(*order)
            elif op in {"values", "values_list"} and (mode == "list" or
                    (not mode and chain[0][0] in {"first", "last", "get", "count", "exists", "aggregate"})):
                projection = op
                if keywords and not (op == "values_list" and len(keywords) == 1 and keywords[0].arg == "flat"
                                     and type(ast.literal_eval(keywords[0].value)) is bool):
                    raise UnsupportedQuery("unsupported projection options")
                flat = bool(keywords and ast.literal_eval(keywords[0].value))
                names = [ast.literal_eval(a) for a in positional] or model_names()
                if len(set(names)) != len(names) or flat and len(names) != 1:
                    raise UnsupportedQuery("unsupported projection fields")
                qs = qs.values_list(*names)
                if last:
                    mode = op
            elif op == "none" and not positional and not keywords:
                qs = qs.none()
            elif op == "reverse" and not positional and not keywords:
                qs = qs.reverse()
            elif op == "all" and not positional and not keywords:
                pass
            else:
                raise UnsupportedQuery(f"unsupported queryset operation {op}")
        if mode == "list":
            mode = projection or "models"
        if not projection and mode in {"get", "get404", "first", "last", "models"}:
            checked_model(model)
        if mode == "models":
            names = model_names()
        if mode not in {"get", "get404", "first", "last", "values", "values_list", "count", "exists", "models", "update", "delete", "related_delete", "aggregate"}:
            raise UnsupportedQuery("expected a single object or materialized projection")
        columns = [(key, query_field(qs, key)) for key in names]
        if mode not in {"count", "exists", "update", "delete", "aggregate"}:
            query = qs.query
        sql_compiler = query.get_compiler(using="default", elide_empty=False)
        sql, params = sql_compiler.as_sql()
        # Django only applies format-style placeholder translation when passing parameters.
        if params:
            sql = SQLiteCursorWrapper.convert_query(None, sql)
        bindings = [p.binding if isinstance(p, Parameter) else repr(int(p)) if isinstance(p, int) and type(p) not in (int, bool) else repr(p) for p in params]
        if limit_offset:
            sql += " LIMIT ? OFFSET ?"
            bindings.extend((f"p{len(args)}", f"p{len(args)+1}"))
            args.extend(limit_offset)
        bounds = []
        indexed = selector is not None and not isinstance(selector, ast.Slice)
        if selector is not None:
            if not indexed and selector.step is not None:
                raise UnsupportedQuery("query slicing requires an implicit step")
            def bound(expr):
                value, kind = convert(expr)
                if kind != "int":
                    raise UnsupportedQuery("query bounds require integers")
                name = f"p{len(args)}"
                args.append(value)
                bounds.append(name)
                return name
            start = bound(selector) if indexed else bound(selector.lower) if selector.lower else "0"
            stop = bound(selector.upper) if not indexed and selector.upper else None
            if stop is not None:
                guards.append(f"{start} >= {stop}")
            bindings.extend(["1" if indexed else f"{stop} - {start}" if stop else ("None" if connections["default"].vendor == "postgresql" else "-1"), start])
            sql += " LIMIT ? OFFSET ?"
        parent_key = None
        if known_parent and not projection and mode in {"get", "get404", "first", "last", "models"}:
            parent_key, parent_expr = known_parent
            parent_arg = f"p{len(args)}"
            args.append(parent_expr)
        loaders = [self.prefetcher(model, path) for path in dict.fromkeys(prefetch)] if (
            not projection and mode in {"get", "get404", "first", "last", "models"}) else []
        symbol = f"aot_query_{len(self.queries)}"
        lines = [f"def {symbol}({', '.join(f'p{i}' for i in range(len(args)))}):"]
        write = mode in {"delete", "update"}
        parameters = "(" + "".join(b + "," for b in bindings) + ")"
        fetch = f"aot_sql({sql!r}, {parameters}, {write}, {write})"
        if bounds:
            lines += ["    if " + " or ".join(f"{v} < 0" for v in bounds) + ":",
                      "        raise ValueError('Negative indexing is not supported.')"]
        empty = qs.query.is_empty() or (qs.query.high_mark is not None and qs.query.low_mark >= qs.query.high_mark)
        if empty:
            lines.append("    rows = 0" if write else "    rows = []")
        elif guards:
            lines += ["    if " + " or ".join(guards) + ":", "        rows = 0" if mode in ("delete", "update") else "        rows = []", "    else:", "        rows = " + fetch]
        else:
            lines.append("    rows = " + fetch)
        fields = {}
        values = {}
        for i, (key, field) in enumerate(columns):
            kind = "float" if type(field) is models.FloatField else field_kind(field)
            fields[key] = "optional_" + kind if field.null else kind
            values[key] = column_value(field, i)
        if mode.startswith("get"):
            missing = "AotHttp404" if mode == "get404" else self.exception_name(model.DoesNotExist)
            multiple = self.exception_name(model.MultipleObjectsReturned)
            label = model._meta.object_name
            message = "" if mode == "get404" else repr(f"{label} matching query does not exist.")
            lines += ["    if not rows:", f"        raise {missing}({message})",
                      "    if len(rows) != 1:",
                      f"        count = str(len(rows)) if len(rows) < {MAX_GET_RESULTS} else 'more than {MAX_GET_RESULTS - 1}'",
                      f"        raise {multiple}('get() returned more than one {label} -- it returned ' + count + '!')",
                      "    row = rows[0]"]
        if mode in {"first", "last"}:
            lines += ["    if not rows:", "        return None", "    row = rows[0]"]
        if not projection and mode in {"get", "get404", "first", "last", "models"}:
            pk = model._meta.pk.attname
            fields["pk"], values["pk"] = fields[pk], values[pk]
            values.update(joined_records(sql_compiler, sql_compiler.klass_info))
            if parent_key:
                values.setdefault(parent_key, parent_arg)
        record = "{" + ", ".join(f"{k!r}: {val}" for k, val in values.items()) + "}"
        if projection == "values_list":
            record = next(iter(values.values())) if flat else "(" + "".join(val + "," for val in values.values()) + ")"
            item_type = next(iter(fields.values())) if flat else ("record_tuple", tuple(fields.values()))
        elif projection == "values":
            item_type = ("mapping", tuple(fields.items()))
        else:
            item_type = ("model", tuple(fields.items()), model)
        if mode in {"get", "get404", "first", "last"}:
            lines.append("    return " + record)
            kind = item_type
        elif mode == "related_delete":
            lines.append(f"    return {delete_helper}(rows)")
            kind = ("record_tuple", ("int", "dict"))
        elif mode == "delete":
            lines.append(f"    return (rows, {{{model._meta.label!r}: rows}} if rows else {{}})")
            kind = ("record_tuple", ("int", "dict"))
        elif mode == "aggregate":
            lines.extend([f"    if not rows:\n        return {aggregate_empty!r}", "    row = rows[0]"])
            cells = []
            for index, (alias, data_type) in enumerate(aggregate_types.items()):
                value = f"row[{index}]"
                if data_type == "bool":
                    value = f"(None if {value} is None else bool({value}))"
                cells.append(f"{alias!r}: {value}")
            lines.append("    return {" + ", ".join(cells) + "}")
            kind = ("mapping", tuple(aggregate_types.items()))
        elif mode == "update":
            lines.append("    return rows")
            kind = "int"
        elif mode in {"count", "exists"}:
            lines.append("    return " + ("bool(rows)" if mode == "exists" else "rows[0][0] if rows else 0"))
            kind = "bool" if mode == "exists" else "int"
        elif indexed:
            lines.extend(["    row = rows[0]", "    return " + record])
            kind = item_type
        else:
            lines.append("    return [" + record + " for row in rows]")
            kind = ("rows", item_type)
        if loaders:
            many = mode == "models" and not indexed
            result = lines.pop().removeprefix("    return ")
            lines.append("    records = " + (result if many else "[" + result + "]"))
            for loader in loaders:
                lines.append(f"    {loader}(records)")
            lines.append("    return records" if many else "    return records[0]")
        self.definitions.append("\n".join(lines))
        self.queries.append({"model": model._meta.label, "operation": mode, "sql": sql})
        result = self.database_call(ast.Call(ast.Name(symbol, ast.Load()), args, []))
        if mode == "related_delete" and not empty:
            result = ast.Call(ast.Name("aot_atomic_call", ast.Load()), [result.func, ast.Tuple(result.args, ast.Load())], [])
        return result, kind
