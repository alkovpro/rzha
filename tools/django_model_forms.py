"""Specialize scalar model validation and persistence for stock Django ModelForms."""
import ast
import inspect
from types import SimpleNamespace

from django.db import models
from django.forms import ModelForm

from django_orm import field_kind


def model_form(cls, form, symbol, kinds, orm, validator_lines):
    model = cls._meta.model
    if (model._meta.constraints or model._meta.unique_together or model._meta.parents or
            any(inspect.getattr_static(model, hook) is not inspect.getattr_static(models.Model, hook)
                for hook in ("clean", "clean_fields", "validate_unique", "validate_constraints", "full_clean"))):
        raise ValueError("custom model validation or compound constraints require specialization")
    for hook in ("save", "validate_unique", "_get_validation_exclusions", "_update_errors", "_save_m2m"):
        if inspect.getattr_static(cls, hook) is not inspect.getattr_static(ModelForm, hook):
            raise ValueError(f"unsupported ModelForm hook {cls.__qualname__}.{hook}")
    columns = {f.name: f for f in model._meta.concrete_fields}
    if set(form.fields) - columns.keys():
        raise ValueError("ModelForm requires scalar model fields")
    post, helpers, checks, assign = [], [], [], []
    pk_value = ast.parse("self.saved['pk']", mode="eval").body
    pk = (pk_value, field_kind(model._meta.pk))
    defaults = {}
    bindings = {}
    for f in model._meta.concrete_fields:
        if f.generated or f.has_db_default() or f.has_default() and callable(f.default):
            raise ValueError(f"unsupported ModelForm model default for {f.name}")
        value = f.get_default()
        if value is not None and type(value) not in (int, str, bool):
            raise ValueError(f"unsupported ModelForm default for {f.name}")
        defaults[f.attname] = value
        if not f.primary_key:
            bindings[f.attname] = (ast.parse(f"self.saved[{f.attname!r}]", mode="eval").body, field_kind(f))
    defaults["pk"] = defaults[model._meta.pk.attname]
    for key, widget_field in form.fields.items():
        f = columns[key]
        kind = field_kind(f)
        if (f.is_relation or f.primary_key or f.choices or f.unique_for_date or f.unique_for_month or f.unique_for_year
                or key in cls.declared_fields or kinds[key] not in (kind, "optional_" + kind)):
            raise ValueError(f"unsupported ModelForm field {model._meta.label}.{key}")
        field_errors = {**f.error_messages, **widget_field.error_messages}
        validate = validator_lines(SimpleNamespace(validators=f.validators, error_messages=field_errors))
        ref = f"self.cleaned_data[{key!r}]"
        if validate:
            fn = f"{symbol}_model_field_{len(helpers)}"
            helpers.append("\n".join([f"def {fn}(value):", "    errors = []", "    if value is not None and value != '':",
                                      *validate, "    return errors"]))
            post += [f"        if {key!r} in self.cleaned_data:", f"            errors = {fn}({ref})",
                     "            if errors:", f"                self.problems[{key!r}] = errors",
                     f"                del self.cleaned_data[{key!r}]"]
        if f.unique:
            msg = model().unique_error_message(model, [key])
            msg.message = field_errors.get("unique", msg.message)
            filter_term = ("filter", [], [ast.keyword(key, (ast.parse(ref, mode="eval").body, kind))])
            exists = ("exists", [], [])
            create_match, _ = orm.plan(model, model._default_manager, [exists, filter_term], "", lambda a: a)
            edit_match, _ = orm.plan(model, model._default_manager, [
                exists, ("exclude", [], [ast.keyword("pk", pk)]), filter_term], "", lambda a: a)
            checks += [f"        if {key!r} in self.cleaned_data and {ref} is not None:",
                       f"            duplicate = {ast.unparse(create_match)} if self.adding else {ast.unparse(edit_match)}",
                       "            if duplicate:", f"                self.problems[{key!r}] = {msg.messages!r}",
                       f"                del self.cleaned_data[{key!r}]"]
        guard = f"{key!r} in self.cleaned_data"
        if f.has_default() and kind != "bool":
            guard += f" and (self.prefix + {key!r} in self.data or {ref} not in (None, ''))"
        assign += [f"        if {guard}:", f"            self.saved[{f.attname!r}] = {ref}"]
    keys = [ast.keyword(k, v) for k, v in bindings.items()]
    insert, shape = orm.plan(model, model._default_manager, [("create", [], keys)], "", lambda a: a)
    update, _ = orm.plan(model, model._default_manager, [("update", [], keys), ("filter", [], [
        ast.keyword("pk", pk)])], "", lambda a: a)
    explicit = [*keys, ast.keyword("pk", pk)]
    fallback, _ = orm.plan(model, model._default_manager, [("create", [], explicit)], "", lambda a: a)
    save = ["    def save(self, commit=True):", "        if self.get_errors():", "            raise ValueError('cannot save invalid form')",
            "        if commit:", "            if self.saved['pk'] is None:",
            f"                row = {ast.unparse(insert)}", "                self.saved.update(row)",
            f"            elif not {ast.unparse(update)}:", f"                row = {ast.unparse(fallback)}",
            "                self.saved.update(row)", "            self.adding = False", "        return self.saved"]
    initialize = ["        self.adding = instance is None", f"        self.saved = {defaults!r} if self.adding else instance",
                  "        self.initial_values = {} if self.adding else dict(instance)"]
    return helpers, assign + post + checks, save, shape, initialize
