"""Bind lazy queryset arguments and retain Django's per-queryset result cache."""
import ast
from copy import deepcopy
from dataclasses import dataclass


REFINEMENTS = {"all", "none", "reverse", "annotate", "distinct", "exclude", "filter", "order_by",
               "select_related", "prefetch_related", "slice", "values", "values_list"}


@dataclass(eq=False)
class QueryShape:
    model: type
    manager: object
    chain: list
    slots: tuple
    known_parent: object = None


def subscript(value, key):
    return ast.Subscript(value, ast.Constant(key), ast.Load())


def freeze(model, manager, chain, parent, parent_shape, convert, fn, resolve):
    slots = list(parent_shape.slots) if parent_shape else []
    arguments = []
    def capture(value):
        if isinstance(value, ast.Constant):
            return value
        expr, kind = convert(value)
        slot = ast.Name("query_arg", ast.Load())
        slot.query_slot = len(slots)
        slots.append(kind)
        # Django materializes a direct __in RHS when constructing the lookup.
        arguments.append(expr)
        return slot

    def lookup(kw):
        if kw.arg is None:
            raise ValueError("queryset lookup unpacking requires runtime planning")
        if kw.arg.endswith("__range") and isinstance(kw.value, (ast.Tuple, ast.List)):
            return ast.keyword(kw.arg, ast.Tuple([capture(v) for v in kw.value.elts], ast.Load()))
        if kw.arg.endswith("__in") and isinstance(kw.value, (ast.Tuple, ast.List)):
            ast.literal_eval(kw.value)
            return kw
        captured = capture(kw.value)
        if kw.arg.endswith("__in") and hasattr(captured, "query_slot"):
            arguments[-1] = ast.Call(ast.Name("list", ast.Load()), [arguments[-1]], [])
        return ast.keyword(kw.arg, captured)

    def predicate(node):
        if isinstance(node, ast.Call):
            node.func.query_global = resolve(node.func, fn)
            node.args = [predicate(arg) for arg in node.args]
            node.keywords = [lookup(kw) for kw in node.keywords]
        elif isinstance(node, ast.BinOp):
            node.left, node.right = predicate(node.left), predicate(node.right)
        elif isinstance(node, ast.UnaryOp):
            node.operand = predicate(node.operand)
        else:
            raise ValueError("expected a Q expression in a saved queryset")
        return node

    prepared = []
    for op, args, kwargs in reversed(deepcopy(chain)):
        if op in {"filter", "exclude"}:
            args = [predicate(arg) for arg in args]
            kwargs = [lookup(kw) for kw in kwargs]
        elif op == "annotate":
            for expr in [*args, *(kw.value for kw in kwargs)]:
                if isinstance(expr, ast.Call):
                    expr.func.query_global = resolve(expr.func, fn)
        prepared.append((op, args, kwargs))
    shape = QueryShape(model, manager, [*reversed(prepared), *(parent_shape.chain if parent_shape else [])], tuple(slots),
                       parent_shape.known_parent if parent_shape else None)
    captured = ast.Tuple(arguments, ast.Load())
    if parent_shape:
        captured = ast.BinOp(subscript(parent, "args"), ast.Add(), captured)
    state = ast.Dict([ast.Constant("args"), ast.Constant("rows")], [captured, ast.Constant(None)])
    return state, ("queryset", shape)


def execute(orm, parent, shape, chain, mode, selector, convert, fn, target):
    def bound(node):
        if hasattr(node, "query_slot"):
            i = node.query_slot
            return subscript(subscript(parent, "args"), i), shape.slots[i]
        return convert(node)
    known = (shape.known_parent, subscript(subscript(parent, "args"), 1)) if shape.known_parent else None
    query, kind = orm.plan(shape.model, shape.manager, [*chain, *shape.chain], mode, bound, fn=fn, selector=selector,
                           known_parent=known)
    def materialized(value):
        if target in (len, bool):
            return ast.Call(ast.Name(target.__name__, ast.Load()), [value], []), "int" if target is len else "bool"
        return value, kind

    cached = subscript(parent, "rows")
    populated = ast.Compare(cached, [ast.IsNot()], [ast.Constant(None)])
    if selector is not None:
        if not chain:
            sliced = isinstance(selector, ast.Slice)
            if sliced:
                values = [convert(x)[0] if x is not None else ast.Constant(None) for x in (selector.lower, selector.upper)]
            else:
                values = [convert(selector)[0]]
            name = "aot_cached_slice" if sliced else "aot_cached_item"
            if name not in orm.cache_mutators:
                args = "start, stop" if sliced else "i"
                negative = "(start is not None and start < 0) or (stop is not None and stop < 0)" if sliced else "i < 0"
                item = "rows[start:stop]" if sliced else "rows[i]"
                orm.definitions.append(f"def {name}(rows, {args}):\n    if {negative}:\n        raise ValueError('Negative indexing is not supported.')\n    return {item}")
                orm.cache_mutators.add(name)
            saved = ast.Call(ast.Name(name, ast.Load()), [cached, *values], [])
            query = ast.IfExp(populated, saved, query)
        return materialized(query)
    if len(chain) > 1 or chain and chain[0][0] in REFINEMENTS:
        return materialized(query)
    op = chain[0][0] if chain else "list"
    if op == "first":
        ordered = next((bool(args) for method, args, _ in shape.chain if method == "order_by"),
                       bool(shape.model._meta.ordering) and not any(method == "annotate" for method, _, _ in shape.chain))
        if ordered:
            first = ast.IfExp(cached, subscript(cached, 0), ast.Constant(None))
            return ast.IfExp(populated, first, query), kind
    if op in {"count", "exists"}:
        function = "len" if op == "count" else "bool"
        return ast.IfExp(populated, ast.Call(ast.Name(function, ast.Load()), [cached], []), query), kind
    if op == "list":
        name = "aot_queryset_rows"
        if not orm.has_result_cache:
            orm.definitions.append("def aot_queryset_rows(state, result):\n    if state['rows'] is None:\n        state['rows'] = result\n    return state['rows']")
            orm.has_result_cache = True
        value = ast.Call(ast.Name(name, ast.Load()), [parent, ast.IfExp(populated, ast.Constant(None), query)], [])
        return ast.Call(ast.Name(target.__name__, ast.Load()), [value], []), kind if target is list else "int" if target is len else "bool"
    if op in {"update", "delete"}:
        name = "aot_queryset_" + op + "_result"
        if name not in orm.cache_mutators:
            orm.definitions.append(f"def {name}(state, result):\n    state['rows'] = None\n    return result")
            orm.cache_mutators.add(name)
        return ast.Call(ast.Name(name, ast.Load()), [parent, query], []), kind
    return query, kind
