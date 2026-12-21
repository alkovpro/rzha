"""Bind re_path captures using Django's URLPattern and URLResolver merge rules."""
import ast
from itertools import product
from re import _parser as parser


def numbered_pattern(regex):
    """Remove capture labels for the native matcher while preserving escaped literals."""
    text, out = regex.pattern, []
    i = 0
    in_class = False
    while i < len(text):
        if text[i] == "\\":
            out.append(text[i:i+2])
            i += 2
            continue
        if not in_class and text.startswith("(?P<", i):
            end = text.index(">", i+4)
            if text[i+4:end] in regex.groupindex:
                out.append("(")
                i = end+1
                continue
        if text[i] == "[":
            in_class = True
        elif text[i] == "]":
            in_class = False
        out.append(text[i])
        i += 1
    return "".join(out)


def required_groups(regex):
    def visit(seq):
        found = set()
        for op, value in seq:
            if op is parser.SUBPATTERN:
                group, _, _, body = value
                found.update(visit(body))
                if group:
                    found.add(group)
            elif op is parser.BRANCH:
                found.update(set.intersection(*(visit(body) for body in value[1])))
            elif op in (parser.MAX_REPEAT, parser.MIN_REPEAT, parser.POSSESSIVE_REPEAT) and value[0] > 0:
                found.update(visit(value[2]))
            elif op is parser.ATOMIC_GROUP:
                found.update(visit(value))
            elif op is parser.ASSERT:
                found.update(visit(value[1]))
        return found
    return visit(parser.parse(regex.pattern, regex.flags))


def bound_call(levels, caller):
    optional = [v[0].id for _, named, _ in levels for _, v, maybe in named if maybe]
    def call(present):
        args, kwargs = [], {}
        for i in reversed(range(len(levels))):
            positional, named, defaults = levels[i]
            current = {key: value for key, value, maybe in named if not maybe or value[0].id in present}
            current.update(defaults)
            current.update(kwargs)
            kwargs = current
            if i == len(levels)-1 or not kwargs:
                args = [*positional, *args]
        return caller(args, kwargs)
    if not optional:
        return call(set())
    fallback = None
    for flags in product((False, True), repeat=len(optional)):
        present = {name for name, on in zip(optional, flags) if on}
        result, kind = call(present)
        if fallback is not None:
            tests = [ast.Compare(ast.Name(n, ast.Load()), [ast.IsNot()], [ast.Constant(None)]) for n in sorted(present)]
            condition = tests[0] if len(tests) == 1 else ast.BoolOp(ast.And(), tests)
            result = ast.IfExp(condition, result, fallback)
        fallback = result
    return fallback, kind
