"""Specialize bound Django Form fields and the validators declared on them."""
import ast
import inspect
import textwrap

from django import forms
from django.core import validators


class UnsupportedForm(ValueError):
    pass


def field_source(fn, substitutions):
    """Reuse Django's conversion statements with field data bound at build time."""
    tree = ast.parse(textwrap.dedent(inspect.getsource(fn))).body[0]

    class Bind(ast.NodeTransformer):
        def visit_Attribute(self, node):
            if isinstance(node.value, ast.Name) and node.value.id == "self" and node.attr in substitutions:
                return ast.parse(repr(substitutions[node.attr]), mode="eval").body
            return self.generic_visit(node)

    tree = Bind().visit(tree)
    tree.args.args = tree.args.args[1:]
    tree.decorator_list.clear()
    return tree


def validator_lines(field):
    result = []
    for validator in field.validators:
        cls = type(validator)
        limit = getattr(validator, "limit_value", None)
        if cls is validators.ProhibitNullCharactersValidator:
            test, shown = r"'\x00' in str(value)", "value"
        elif cls in (validators.MinLengthValidator, validators.MaxLengthValidator,
                     validators.MinValueValidator, validators.MaxValueValidator) and type(limit) is int:
            compare = ast.parse(textwrap.dedent(inspect.getsource(cls.compare))).body[0]
            shown = "len(value)" if cls in (validators.MinLengthValidator, validators.MaxLengthValidator) else "value"
            test = ast.unparse(compare.body[-1].value)
        else:
            raise UnsupportedForm(f"unsupported form validator {cls.__qualname__}")
        message = field.error_messages.get(validator.code, validator.message)
        if hasattr(message, "_translate") and limit is not None:
            message = message._translate(limit)
        params = f"{{'value': value, 'limit_value': b, 'show_value': a}}"
        result.extend([f"        a = {shown}", f"        b = {limit!r}", f"        if {test}:",
                       f"            errors.append({str(message)!r} % {params})"])
    return result


def compile_form(cls, symbol, orm):
    model_bound = issubclass(cls, forms.ModelForm)
    base = forms.ModelForm if model_bound else forms.Form
    if not issubclass(cls, base):
        raise UnsupportedForm("expected a declarative Django Form")
    hooks = ("__init__", "__new__", "clean", "full_clean", "_clean_fields", "_clean_form", "_post_clean",
             "is_valid", "add_prefix", "order_fields", "get_initial_for_field", "errors")
    if any(inspect.getattr_static(cls, key) is not inspect.getattr_static(base, key) for key in hooks):
        raise UnsupportedForm(f"custom form lifecycle on {cls.__qualname__}")
    form = cls()
    definitions, fields = [], []
    kinds = {}
    for i, (key, field) in enumerate(form.fields.items()):
        kind, widget = type(field), type(field.widget)
        if hasattr(cls, "clean_" + key) or field.disabled or field.localize:
            raise UnsupportedForm(f"unsupported cleaning or widget options on {cls.__qualname__}.{key}")
        fn = f"{symbol}_field_{i}"
        lines = [f"def {fn}(raw):", "    errors = []"]
        if kind is forms.CharField and widget in (forms.TextInput, forms.Textarea, forms.PasswordInput, forms.HiddenInput):
            if field.empty_value not in (None, ""):
                raise UnsupportedForm("unsupported CharField.empty_value")
            normalize = field_source(forms.CharField.to_python, {
                "empty_values": field.empty_values, "strip": field.strip, "empty_value": field.empty_value})
            normalize.name = fn + "_normalize"
            definitions.append(ast.unparse(ast.fix_missing_locations(normalize)))
            lines.append(f"    value = {normalize.name}(raw)")
            kinds[key] = "str" if field.empty_value == "" else "optional_str"
        elif kind is forms.IntegerField and widget in (forms.NumberInput, forms.TextInput, forms.HiddenInput):
            # IntegerField strips .0* and trailing whitespace before int().
            lines.extend(["    value = None", "    if raw is not None and raw != '':",
                          "        text = raw.rstrip()", "        start = text.rfind('.')",
                          "        if start >= 0 and text[start+1:].strip('0') == '':",
                          "            text = text[:start]", "        try:", "            value = aot_as_int(text)",
                          "        except ValueError:", f"            return (None, [{str(field.error_messages['invalid'])!r}])"])
            kinds[key] = "int" if field.required else "optional_int"
        elif kind is forms.BooleanField and widget is forms.CheckboxInput:
            lines.append("    value = bool(raw) and raw.lower() != 'false'")
            kinds[key] = "bool"
        elif kind is forms.ChoiceField and widget in (forms.Select, forms.RadioSelect):
            choices = tuple(str(v) for v, _ in field.widget.choices if not isinstance(_, (list, tuple)))
            if len(choices) != len(list(field.widget.choices)):
                raise UnsupportedForm("grouped form choices require optgroup support")
            lines.extend(["    value = raw or ''", f"    if value and value not in {choices!r}:",
                          f"        return (None, [{str(field.error_messages['invalid_choice'])!r} % {{'value': value}}])"])
            kinds[key] = "str"
        else:
            raise UnsupportedForm(f"unsupported Django field/widget: {kind.__name__}/{widget.__name__}")
        empty = "not value" if kind is forms.BooleanField else "value is None or value == ''"
        if field.required:
            lines.extend([f"    if {empty}:", f"        return (None, [{str(field.error_messages['required'])!r}])"])
        checks = validator_lines(field)
        if checks:
            lines.extend([f"    if not ({empty}):", *checks])
        definitions.append("\n".join([*lines, "    return (value, errors)"]))
        fields.extend([f"        value, errors = {fn}(aot_get(self.data, self.prefix + {key!r}, None))",
                       f"        if errors:", f"            self.problems[{key!r}] = errors", "        else:",
                       f"            self.cleaned_data[{key!r}] = value"])
    save, model_type, initialize = [], None, []
    if model_bound:
        from django_model_forms import model_form
        try:
            helpers, post, save, model_type, initialize = model_form(cls, form, symbol, kinds, orm, validator_lines)
        except ValueError as error:
            raise UnsupportedForm(str(error)) from error
        definitions.extend(helpers)
        fields.extend(post)
    definitions.append("\n".join([
        f"class {symbol}:", "    def __init__(self, data, prefix, instance=None):" if model_bound else "    def __init__(self, data, prefix):", "        self.data = data",
        "        self.prefix = prefix + '-' if prefix else ''", "        self.bound = data is not None",
        "        self.done = False", *initialize, "    def get_errors(self):", "        if self.done:",
        "            return self.problems", "        self.problems = {}", "        self.done = True",
        "        if not self.bound:", "            return self.problems", "        self.cleaned_data = {}",
        *fields, "        return self.problems", "    def is_valid(self):",
        "        return self.bound and not self.get_errors()", *save,
    ]))
    return definitions, kinds, model_type, any(type(field) is forms.IntegerField for field in form.fields.values())
