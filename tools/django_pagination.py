"""Generate pagination for stock ListView backed by a bounded SQLite query."""
import ast

from django.core.paginator import Paginator


def compile_page(builder, view, model, query, kwargs, row_type):
    if (view.paginator_class is not Paginator or type(view.paginate_by) is not int or view.paginate_by <= 0
            or type(view.paginate_orphans) is not int or view.paginate_orphans < 0 or type(view.page_kwarg) is not str):
        raise ValueError("expected the stock paginator with positive page size and nonnegative orphans")
    per_page = view.paginate_by
    orphans = view.paginate_orphans
    capture_type = kwargs.get(view.page_kwarg, (None, "NoneType"))[1]
    if capture_type not in ("str", "int", "NoneType"):
        raise ValueError("unsupported page URL converter")
    builder.request_fields.add("GET")
    # Share the target interpreter's integer-digit limit with URL converters.
    parse = ast.unparse(builder.integer(ast.Name("page", ast.Load())))
    count, _ = builder.orm.plan(model, model._default_manager, [("count", [], [])], "", None)
    lines = [
        f"    count = {ast.unparse(count)}",
        f"    pages = (max(1, count - {orphans}) + {per_page - 1}) // {per_page}",
    ]
    if not view.get_allow_empty():
        lines += ["    if count == 0:", "        raise AotHttp404()"]
    lines += [
        f"    page = state['kwargs'].get({view.page_kwarg!r}) or aot_get(aot_checked(request.GET), {view.page_kwarg!r}, None) or 1",
        "    if page == 'last':", "        number = pages", "    elif isinstance(page, int):",
        "        number = page", "    else:", "        try:", f"            number = {parse}",
        "        except ValueError:", "            raise AotHttp404()",
        "    if number < 1 or number > pages:", "        raise AotHttp404()",
        f"    offset = (number - 1) * {per_page}",
        f"    limit = count - offset if number == pages else {per_page}",
        f"    records = {ast.unparse(query)}",
        f"    paginator = {{'count': count, 'num_pages': pages, 'per_page': {per_page}, 'orphans': {orphans},"
        f" 'allow_empty_first_page': {view.get_allow_empty()!r}, 'page_range': pages}}",
        "    page_obj = {'number': number, 'paginator': paginator, 'object_list': records,"
        " 'has_next': number < pages, 'has_previous': number > 1, 'has_other_pages': pages > 1,"
        " 'start_index': offset + 1 if count else 0, 'end_index': offset + limit}",
    ]
    paginator_type = ("mapping", (("count", "int"), ("num_pages", "int"), ("per_page", "int"), ("orphans", "int"),
                                  ("allow_empty_first_page", "bool"), ("page_range", ("page_range", "int"))))
    page_type = ("mapping", (("number", "int"), ("paginator", paginator_type), ("object_list", row_type),
                             ("has_next", "bool"), ("has_previous", "bool"), ("has_other_pages", "bool"),
                             ("start_index", "int"), ("end_index", "int")))
    return lines, {
        "paginator": (ast.Name("paginator", ast.Load()), paginator_type),
        "page_obj": (ast.Name("page_obj", ast.Load()), page_type),
        "is_paginated": (ast.parse("pages > 1", mode="eval").body, "bool"),
    }
