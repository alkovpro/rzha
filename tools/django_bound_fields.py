"""Specialize reachable BoundField output using the configured Django widget templates."""
import re
from uuid import uuid4

from django import forms
from django.forms.utils import ErrorDict, ErrorList


def bound_field_source(cls, key, attr, symbol):
    marker = uuid4().hex
    prefix, content = "p" + marker, "v" + marker
    form = cls(prefix=prefix)
    field = form.fields[key]
    bound = form[key]
    if type(bound) is not forms.BoundField or field.show_hidden_initial:
        raise ValueError("custom BoundField or hidden initial input requires additional rendering support")
    if callable(field.initial) or type(field.initial) not in (str, int, bool, type(None)):
        raise ValueError(f"expected a scalar initial value for {key}")
    widget = field.widget
    name = bound.html_name
    lines = [f"def {symbol}(form):"]
    def expand(html, *, escape_prefix=True, replacement="aot_escape(value)"):
        parts = re.split(f"({prefix}-|{content})", str(html))
        terms = [("aot_escape(form.prefix)" if escape_prefix else "form.prefix") if part == prefix + "-"
                 else replacement if part == content else repr(part) for part in parts if part]
        return " + ".join(terms) or "''"

    def sample(value, invalid):
        sample_form = cls(data={name: value} if value is not None else {}, prefix=prefix)
        sample_form._errors = ErrorDict()
        if invalid:
            sample_form._errors[key] = sample_form.error_class([content], field_id=sample_form[key].auto_id,
                                                                renderer=sample_form.renderer)
        return sample_form[key]

    if attr in ("label", "id_for_label", "html_name", "label_tag"):
        value = bound.label_tag() if attr == "label_tag" else getattr(bound, attr)
        lines.append("    return " + expand(value, escape_prefix=attr == "label_tag"))
    elif attr == "errors":
        if form.error_class is not ErrorList:
            raise ValueError("custom form error rendering requires additional support")
        errors = sample(None, True).errors
        # Derive the repeated list element from the difference between one and two errors.
        one = str(errors)
        errors.append(content)
        two = str(errors)
        item = f"<li>{content}</li>"
        if one.count(item) != 1 or two != one.replace(item, item * 2):
            raise ValueError("unsupported ErrorList markup")
        before, after = one.split(item)
        lines += [f"    messages = form.get_errors().get({key!r}, [])", "    if not messages:", "        return ''",
                  f"    items = [{expand(item, replacement='aot_escape(message)')} for message in messages]",
                  f"    return {expand(before)} + ''.join(items) + {expand(after)}"]
    elif attr in ("value", "widget"):
        initial = f"form.initial_values.get({key!r}, {field.initial!r})" if issubclass(cls, forms.ModelForm) else repr(field.initial)
        lines += [f"    value = {initial}", "    if form.bound:",
                  f"        value = aot_get(form.data, form.prefix + {key!r}, None)"]
        if type(widget) is forms.CheckboxInput:
            lines += ["        value = bool(value) and value.lower() != 'false'"]
        if attr == "value":
            lines.append("    return value")
        else:
            lines.append(f"    invalid = {key!r} in form.get_errors()")
            for invalid, indent in ((True, "        "), (False, "    ")):
                if invalid:
                    lines.append("    if invalid:")
                def emit(statement):
                    lines.append(indent + statement)
                if type(widget) in (forms.Select, forms.RadioSelect):
                    choices = ["", *(str(v) for v, _ in widget.choices)]
                    for value in dict.fromkeys(choices):
                        emit(f"if ('' if value is None else str(value)) == {value!r}:")
                        emit("    return " + expand(sample(value, invalid).as_widget()))
                    emit("return " + expand(sample(content, invalid).as_widget()))
                elif type(widget) is forms.CheckboxInput:
                    emit("if value:")
                    emit("    return " + expand(sample(True, invalid).as_widget()))
                    emit("return " + expand(sample(False, invalid).as_widget()))
                else:
                    emit("if value is None or value == '':")
                    emit("    return " + expand(sample(None, invalid).as_widget()))
                    emit("return " + expand(sample(content, invalid).as_widget()))
    else:
        raise ValueError(f"unsupported BoundField attribute {attr}")
    return "\n".join(lines)


def form_layout_source(cls, attr, symbol, field_output):
    from django.forms.renderers import DjangoTemplates
    from django.template import Context
    from django.template.defaulttags import ForNode
    from django.utils.safestring import mark_safe

    prefix = uuid4().hex
    form = cls(prefix=prefix)
    if type(form.renderer) is not DjangoTemplates or cls.get_context is not forms.BaseForm.get_context:
        raise ValueError("expected the stock Django form layout")
    template_name = getattr(form, "template_name_" + attr[3:]) if attr != "render" else form.template_name
    if template_name not in {f"django/forms/{layout}.html" for layout in ("div", "p", "table", "ul")}:
        raise ValueError(f"unsupported form layout {template_name}")
    template = form.renderer.get_template(template_name).template
    fields = list(form)
    if any(type(f) is not forms.BoundField or f.is_hidden or f.field.show_hidden_initial for f in fields):
        raise ValueError("whole-form layouts require visible stock bound fields")
    ctx = Context(form.get_context())
    output = [f"def {symbol}(form):", "    parts = []"]
    widget_marker = "w" + prefix
    errors_marker = "e" + prefix

    class WidgetSlot(forms.BoundField):
        def as_widget(self, *args, **kwargs):
            return mark_safe(widget_marker)

    class ErrorSlot(ErrorList):
        def __str__(self):
            return mark_safe(errors_marker)

    def expression(html, key):
        slots = {prefix + "-": "aot_escape(form.prefix)"}
        if key is not None:
            for marker, method in ((widget_marker, "widget"), (errors_marker, "errors")):
                if marker in html:
                    slots[marker] = field_output(key, method)
        pieces = re.split("(" + "|".join(map(re.escape, slots)) + ")", html)
        return " + ".join(slots.get(part, repr(part)) for part in pieces if part) or "''"

    with ctx.bind_template(template):
        for node in template.nodelist:
            if not isinstance(node, ForNode):
                text = str(node.render_annotated(ctx))
                if text:
                    output.append(f"    parts.append({expression(text, None)})")
                continue
            if node.loopvars != ["field", "errors"] or str(node.sequence) != "fields":
                raise ValueError(f"unsupported field loop in {template_name}")
            for index, field in enumerate(fields):
                slot = WidgetSlot(form, field.field, field.name)
                loop = {"first": index == 0, "last": index + 1 == len(fields)}
                versions = []
                for invalid in (False, True):
                    errors = ErrorSlot(["error"]) if invalid else ErrorList()
                    form._errors = ErrorDict({field.name: errors}) if invalid else ErrorDict()
                    with ctx.push(field=slot, errors=errors, forloop=loop):
                        versions.append(expression(node.nodelist_loop.render(ctx), field.name))
                plain, invalid = versions
                value = plain if plain == invalid else f"({invalid} if {field.name!r} in form.get_errors() else {plain})"
                output.append(f"    parts.append({value})")
    output.append("    return ''.join(parts).strip()")
    return "\n".join(output)
