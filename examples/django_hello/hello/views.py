from functools import partial
from json import loads
from django.db import IntegrityError, transaction
from django.db.transaction import TransactionManagementError
from django.db.models import Avg, Count, F, Max, Min, Q, Sum
from django.http import HttpResponse, JsonResponse
from django.shortcuts import get_list_or_404, get_object_or_404, render
from django.views.decorators.cache import cache_control
from django.views.decorators.vary import vary_on_cookie, vary_on_headers
from django.views.decorators.http import etag, require_http_methods
from .models import Category, Product, Submission
from .forms import FeedbackForm, SubmissionForm


def index(request):
    return render(request, "home.html")


def item(request, label, item_id):
    return HttpResponse(f"Item {item_id}: {label}", content_type="text/plain")


def item_json(request, item_id, label):
    return JsonResponse({"id": item_id, "label": label})


def parameters(request):
    data = request.POST if request.method == "POST" else request.GET
    return JsonResponse({"keys": list(data), "values": list(data.values()), "items": list(data.items()),
                         "groups": list(data.lists()), "all": dict(data), "last": data.dict()})


def search(request):
    params = request.GET
    return JsonResponse({"q": params.get("q"), "tags": params.getlist("tag"), "page": params.get("page", "1")})


@require_http_methods(["POST", "PUT"])
def echo(request):
    return HttpResponse(request.body, content_type="application/octet-stream")


@require_http_methods(["POST", "PUT"])
def form(request):
    return JsonResponse({"title": request.POST.get("title"), "tags": request.POST.getlist("tag"),
                         "type": request.content_type, "encoding": request.encoding, "params": request.content_params})


@require_http_methods(["POST"])
def feedback(request):
    form = FeedbackForm(request.POST)
    if form.is_valid():
        return JsonResponse(form.cleaned_data)
    return JsonResponse(form.errors, status=422)


def item_page(request, item_id, label):
    return render(request, "item.html", {"number": item_id, "label": label, "tags": request.GET.getlist("tag")})


def product(request, pk):
    item = get_object_or_404(Product, pk=pk)
    return JsonResponse({"id": item.pk, "title": item.title, "available": item.available, "stock": item.stock})


def catalog(request):
    items = list(Product.objects.filter(available=True).order_by("title", "pk").values("pk", "title", "stock"))
    return JsonResponse(items, safe=False)


def catalog_matches(request):
    term = request.GET.get("q", "")
    first = Product.objects.filter(title__icontains=term).first()
    last = Product.objects.filter(title__icontains=term).order_by("-title", "pk").last()
    if first is None:
        return JsonResponse({"first": None, "last": None})
    return JsonResponse({"first": first.pk, "last": last.pk,
                         "prefix": Product.objects.filter(title__startswith=term).count(),
                         "suffix": Product.objects.exclude(title__iendswith=term).count()})


def catalog_totals(request, minimum):
    totals = Product.objects.filter(pk__gte=minimum).aggregate(
        Min("stock"), rows=Count("*"), stocked=Count("stock"), titles=Count("title", distinct=True),
        units=Sum("stock", default=0), average=Avg("stock"), last_title=Max("title"),
    )
    return JsonResponse(totals)


def catalog_lookup(request, title):
    try:
        product = Product.objects.get(title=title)
    except Product.DoesNotExist:
        return JsonResponse({"error": "unknown title"}, status=404)
    try:
        other = Product.objects.get(available=product.available)
    except Product.MultipleObjectsReturned:
        return JsonResponse({"id": product.pk, "only": False})
    return JsonResponse({"id": product.pk, "only": True})


def lookup_result(request, title):
    try:
        product = Product.objects.get(title=title)
    except Product.DoesNotExist as error:
        return JsonResponse({"error": str(error)}, status=404)
    except Product.MultipleObjectsReturned as error:
        return JsonResponse({"error": str(error)}, status=409)
    else:
        return JsonResponse({"id": product.pk})


@require_http_methods(["DELETE"])
def discard_submissions(request, title):
    count, details = Submission.objects.filter(title=title).delete()
    return JsonResponse({"deleted": count, "models": details})


@require_http_methods(["POST"])
def claim_title(request, title):
    try:
        item = Submission.objects.create(title=title, rating=1, notify=False)
    except IntegrityError as error:
        return JsonResponse({"conflict": str(error)}, status=409)
    return JsonResponse({"title": item.title}, status=201)


@require_http_methods(["POST"])
def ensure_submission(request, title):
    row, created = Submission.objects.get_or_create(title=title, defaults={"rating": 2, "notify": True})
    return JsonResponse({"id": row.pk, "rating": row.rating, "created": created})


@require_http_methods(["POST"])
@transaction.atomic
def atomic_submission(request, title):
    row = Submission.objects.create(title=title, rating=1, notify=False)
    try:
        with transaction.atomic():
            inner = Submission.objects.create(title=title + "-child", rating=2, notify=True)
            if request.GET.get("inner"):
                raise ValueError("cancel child")
    except ValueError:
        pass
    if request.GET.get("outer"):
        raise ValueError("cancel transaction")
    return JsonResponse({"id": row.pk, "child": Submission.objects.filter(title=title + "-child").exists()})


@require_http_methods(["POST", "DELETE"])
def submission_instance(request, title):
    row = get_object_or_404(Submission, title=title)
    if request.method == "DELETE":
        count, details = row.delete()
        return JsonResponse({"count": count, "pk": row.pk})
    row.rating = 4
    row.notify = True
    row.save(update_fields=["rating"])
    row.refresh_from_db(fields=["rating", "notify"])
    before = row.notify
    row.notify = True
    row.save()
    return JsonResponse({"rating": row.rating, "before": before, "after": row.notify})


@require_http_methods(["DELETE"])
def remove_category(request, slug):
    count, details = Category.objects.filter(slug=slug).delete()
    return JsonResponse({"deleted": count, "models": details})


@require_http_methods(["POST"])
def upsert_submission(request, title, rating):
    row, created = Submission.objects.update_or_create(
        title=title, defaults={"rating": rating}, create_defaults={"rating": 1, "notify": True}
    )
    return JsonResponse({"id": row.pk, "rating": row.rating, "notify": row.notify, "created": created})


def catalog_selection(request):
    titles = request.GET.getlist("title")
    matches = list(Product.objects.filter(title__in=titles).order_by("pk").values_list("pk", flat=True))
    others = Product.objects.exclude(title__in=titles).count()
    stocked = Product.objects.filter(title__in=titles, stock__in=[None, 0, 3, 3]).count()
    empty = Product.objects.exclude(stock__in=(None,)).count()
    return JsonResponse({"matches": matches, "others": others, "stocked": stocked, "empty_excluded": empty})


def catalog_categories(request, minimum):
    rows = list(Product.objects.filter(pk__gte=minimum).values_list("category_id", flat=True).distinct().order_by("category_id"))
    count = Product.objects.filter(pk__gte=minimum).values("category_id").distinct().count()
    exists = Product.objects.filter(pk__gte=minimum).values("category_id").distinct().exists()
    return JsonResponse({"categories": rows, "count": count, "exists": exists})


def catalog_window(request, start, stop):
    rows = list(Product.objects.order_by("pk").values("pk", "title")[start:stop])
    return JsonResponse({"rows": rows})


def catalog_at(request, offset):
    try:
        row = Product.objects.order_by("-pk").values_list("title", flat=True)[offset]
    except IndexError:
        return JsonResponse({"title": None}, status=404)
    return JsonResponse({"title": row})


def catalog_projection(request, pk):
    row = Product.objects.values("title", "stock").filter(pk=pk).first()
    pair = Product.objects.filter(pk=pk).values_list("title", "stock").last()
    stock = Product.objects.filter(pk=pk).values_list("stock", flat=True).first()
    if row is None:
        return JsonResponse({"row": row, "pair": pair, "stock": stock})
    title = Product.objects.values("title").get(pk=pk)["title"]
    return JsonResponse({"row": row, "pair": pair, "stock": stock, "title": title})


def inventory(request, title):
    return JsonResponse({
        "count": Product.objects.filter(title=title).count(),
        "in_stock": Product.objects.filter(title=title, available=True).exists(),
        "stock": list(Product.objects.filter(title=title).order_by("-pk").values_list("stock", flat=True)),
    })


@require_http_methods(["POST"])
def upload(request):
    data = request.FILES.get("attachment")
    if data is None:
        return JsonResponse({"error": "missing attachment"}, status=400)
    return JsonResponse({"name": data.name, "size": data.size, "type": data.content_type})


@require_http_methods(["POST"])
def upload_batch(request):
    files = request.FILES.getlist("attachment")
    if len(files) == 0:
        return JsonResponse({"count": 0})
    first = files[0]
    first.read(2)
    return JsonResponse({"count": len(files), "first": first.name, "last": files[-1].name,
                         "first_offset": request.FILES.getlist("attachment")[0].tell(),
                         "last_offset": request.FILES["attachment"].tell()})


@require_http_methods(["POST"])
def upload_content(request):
    data = request.FILES["attachment"]
    prefix = data.read(2)
    return HttpResponse(prefix + data.read(), content_type="application/octet-stream")


def classification(request, pk):
    product = get_object_or_404(Product, pk=pk)
    group = product.category
    if group is None:
        return JsonResponse({"category": None})
    return JsonResponse({"category": group.title, "slug": product.category.slug})


def category_items(request, slug):
    return JsonResponse(list(Product.objects.filter(category__slug=slug).order_by("pk").values("title", "category__title")), safe=False)


@require_http_methods(["POST"])
def submit(request):
    form = FeedbackForm(request.POST)
    if form.is_valid():
        data = form.cleaned_data
        entry = Submission.objects.create(title=data["title"], rating=data["rating"], notify=data["notify"])
        return JsonResponse({"id": entry.pk, "title": entry.title}, status=201)
    return JsonResponse(form.errors, status=422)


@require_http_methods(["POST"])
def revise_submission(request, pk):
    form = FeedbackForm(request.POST)
    if form.is_valid():
        data = form.cleaned_data
        matched = Submission.objects.filter(pk=pk).update(title=data["title"], rating=data["rating"], notify=data["notify"])
        return JsonResponse({"updated": matched})
    return JsonResponse(form.errors, status=422)


@require_http_methods(["POST"])
def reserve(request, pk, units):
    matched = Product.objects.filter(pk=pk, stock__gte=units).update(stock=F("stock") - units)
    return JsonResponse({"reserved": matched})


def address(request):
    return JsonResponse({"host": request.get_host(), "path": request.get_full_path()})


def preferences(request):
    response = JsonResponse({"previous": request.COOKIES.get("color"), "empty_key": request.COOKIES.get("")})
    other = response
    headers = other.headers
    headers["X-View"] = request.GET.get("label", "preferences")
    other.setdefault("x-view", "fallback")
    other["X-Transient"] = 1
    del response.headers["x-transient"]
    if request.method == "DELETE":
        other.delete_cookie("color", path="/", samesite="None")
    else:
        other.set_cookie("color", request.GET.get("color", ""), httponly=True, samesite="Lax")
        other.set_cookie("theme", "light", path="/preferences/")
    return response


@require_http_methods(["POST"])
def model_submission(request):
    form = SubmissionForm(request.POST)
    if form.is_valid():
        entry = form.save()
        return JsonResponse({"id": entry.pk, "title": entry.title, "notify": entry.notify}, status=201)
    return JsonResponse(form.errors, status=422)


@require_http_methods(["POST"])
def edit_submission(request, pk):
    instance = get_object_or_404(Submission, pk=pk)
    form = SubmissionForm(request.POST, instance=instance)
    if form.is_valid():
        if request.GET.get("preview") == "1":
            entry = form.save(commit=False)
        else:
            entry = form.save()
        return JsonResponse({"id": entry.pk, "title": instance.title, "rating": entry.rating})
    return JsonResponse(form.errors, status=422)


def formatted(request):
    return JsonResponse({"π": [3.141592653589793, -0.0, 1e-7], "name": request.GET.get("q"), "a": {}},
                        json_dumps_params={"indent": 2, "sort_keys": True, "ensure_ascii": False, "separators": (",", ": ")})


@require_http_methods(["POST"])
def json_echo(request):
    try:
        data = loads(request.body)
    except ValueError:
        return JsonResponse({"error": "invalid JSON"}, status=400)
    return JsonResponse(data, safe=False)


def uuid_json(request, token):
    return JsonResponse({"tokens": [token], "single": token})


@require_http_methods(["POST"])
def json_label(request):
    try:
        payload = loads(request.body)
    except ValueError:
        return JsonResponse({"error": "invalid JSON"}, status=400)
    if not isinstance(payload, dict):
        return JsonResponse({"error": "object required"}, status=422)
    name = payload.get("name")
    if not isinstance(name, str):
        return JsonResponse({"error": "name required"}, status=422)
    return JsonResponse({"label": name.strip().upper()})


@vary_on_headers("Accept")
@cache_control(public=True, max_age=30)
def preferred(request):
    return JsonResponse({"json": request.accepts("application/json"),
                         "best": request.get_preferred_type(["text/html", "application/json", "text/plain;format=flowed"])})

@vary_on_cookie
@require_http_methods(["GET"])
@cache_control(public=True, max_age=120, no_transform=True)
@vary_on_headers("Accept", "X-Theme")
def cacheable(request):
    response = HttpResponse("cached", headers={"Cache-Control": "private, max-age=40"})
    response["Vary"] = request.GET.get("vary", "accept")
    response.set_cookie("theme", "dark")
    response.set_cookie("language", "fr")
    return response

def revision_tag(request, revision):
    return request.GET.get("tag", revision)


@etag(revision_tag)
def revision_detail(request, revision):
    return JsonResponse({"revision": revision})


@require_http_methods(["POST"])
@transaction.atomic(durable=True)
def transaction_options(request, title):
    parent = Submission.objects.create(title=title, rating=1, notify=False)
    try:
        with transaction.atomic(using="default", savepoint=False):
            child = Submission.objects.create(title=title + "-child", rating=2, notify=True)
            if request.GET.get("cancel"):
                raise ValueError("cancel both")
    except ValueError:
        pass
    try:
        with transaction.atomic(durable=True):
            pass
    except RuntimeError as error:
        message = str(error)
    else:
        message = ""
    try:
        present = Submission.objects.filter(title=title).exists()
    except TransactionManagementError as error:
        return JsonResponse({"rollback": str(error)}, status=409)
    with transaction.atomic():
        return JsonResponse({"visible": present, "durable": message})


def catalog_summary(request, minimum):
    distinct = Product.objects.filter(pk__gte=minimum).values("title").distinct().aggregate(rows=Count("*"))
    first = Product.objects.filter(pk__gte=minimum).order_by("-stock", "pk")[:2].aggregate(rows=Count("*"), units=Sum("stock", default=0))
    page = Product.objects.filter(pk__gte=minimum).order_by("pk")[1:3].count()
    return JsonResponse({"titles": distinct, "first": first, "page": page})


def catalog_groups(request, minimum):
    groups = list(Product.objects.values("available").annotate(rows=Count("*"), units=Sum("stock", default=0),
                       average=Avg("stock")).filter(rows__gte=minimum).order_by("-rows", "available"))
    categories = list(Category.objects.annotate(items=Count("product")).order_by("pk").values("slug", "items"))
    total = Product.objects.values("title").annotate(items=Count("pk")).aggregate(largest=Max("items"), groups=Count("*"))
    empty = Product.objects.order_by("pk")[:0].aggregate(rows=Count("*"), total=Sum("stock", default=5))
    return JsonResponse({"groups": groups, "categories": categories, "total": total, "empty": empty})


def catalog_predicates(request, minimum):
    title = request.GET.get("title", "A")
    union = list(Product.objects.filter(Q(stock__gte=minimum) | Q(title=title), available=True).order_by("pk").values_list("pk", flat=True))
    neither = list(Product.objects.exclude(Q(title=title) | Q(stock__lt=minimum)).order_by("pk").values_list("pk", flat=True))
    parity = list(Product.objects.filter((Q(title=title) ^ Q(available=True)) & ~Q(pk=minimum)).order_by("pk").values_list("pk", flat=True))
    return JsonResponse({"union": union, "neither": neither, "parity": parity})


@require_http_methods(["POST"])
@transaction.atomic
def category_snapshot(request, pk):
    item = Product.objects.select_related("category").get(pk=pk)
    if item.category_id is None:
        return JsonResponse({"cached": None})
    changed = Category.objects.filter(pk=item.category_id).update(title="Transient")
    previous = item.category
    cached = previous.title
    item.refresh_from_db(fields=["category"])
    observed = item.category.title
    item.category = None
    item.save(update_fields=["category"])
    detached = item.category_id
    item.category = previous
    item.save(update_fields=["category"])
    changed = Category.objects.filter(pk=item.category_id).update(title=cached)
    return JsonResponse({"cached": cached, "fresh": observed, "detached": detached, "reattached": item.category_id})


@require_http_methods(["POST"])
@transaction.atomic
def queryset_snapshot(request, label):
    original = label
    base = Product.objects.filter(Q(title=label))
    if base.exists():
        return JsonResponse({"error": "label already in use"}, status=409)
    label = "reassigned"
    ordered = base.order_by("pk")
    ids = ordered.values_list("pk", flat=True)
    item = Product.objects.create(title=original, available=True, stock=1)
    visible = list(ids)
    length = len(ordered)
    other = Product.objects.create(title=original, available=False, stock=2)
    cached = ids.count()
    fresh = ids.all().count()
    changed = ordered.update(stock=3)
    refreshed = len(ordered)
    removed = base.delete()
    retained = ids[0]
    window = list(ids[0:2])
    first = ids.first()
    return JsonResponse({"snapshot": visible, "retained": retained, "first": first, "window": window, "cached": cached, "fresh": fresh, "changed": changed,
                         "length": length, "refreshed": refreshed, "cached_exists": ids.exists(), "exists": base.exists()})


def catalog_iteration(request, minimum):
    rows = Product.objects.filter(pk__gte=minimum).order_by("pk")
    if request.GET.get("html"):
        return render(request, "catalog_iteration.html", {"items": rows})
    visible = [p.title for p in rows if p.available]
    titles = []
    for pk, title in rows.values_list("pk", "title"):
        if title == request.GET.get("skip"):
            continue
        if title == request.GET.get("stop"):
            break
        titles.append({"id": pk, "title": title})
    else:
        titles.append({"done": True})
    return JsonResponse({"visible": visible, "titles": titles, "empty": not rows})


def record_commit(title):
    Submission.objects.create(title=title, rating=1, notify=False)


@require_http_methods(["POST"])
def commit_callbacks(request, title):
    transaction.on_commit(partial(record_commit, title + "-immediate"))
    try:
        with transaction.atomic():
            transaction.on_commit(partial(record_commit, title=title + "-first"))
            with transaction.atomic():
                transaction.on_commit(partial(record_commit, title + "-second"))
            try:
                with transaction.atomic():
                    transaction.on_commit(partial(record_commit, title + "-skip"))
                    raise ValueError("discard inner hook")
            except ValueError:
                pass
            transaction.on_commit(partial(record_commit, title + "-last"))
            if request.GET.get("cancel"):
                raise ValueError("discard outer hooks")
    except ValueError:
        pass
    return JsonResponse(list(Submission.objects.filter(title__startswith=title).order_by("pk").values_list("title", flat=True)), safe=False)

def catalog_shortcuts(request, pk):
    selection = Product.objects.filter(available=True)
    row = get_object_or_404(selection, pk=pk)
    matches = get_list_or_404(selection.order_by("pk").values_list("title", flat=True), stock__isnull=True)
    return JsonResponse({"id": row.pk, "titles": matches})


@require_http_methods(["POST"])
@transaction.atomic
def related_catalog(request, slug):
    group = get_object_or_404(Category, slug=slug)
    before = group.product_set.count()
    selection = group.product_set.filter(available=True).order_by("pk")
    child = group.product_set.create(title="Temporary product", available=False, stock=1)
    group.title = "In memory"
    matches = [row.category.title for row in selection]
    after = group.product_set.count()
    created_for = child.category.title
    removed = child.delete()
    return JsonResponse({"before": before, "after": after, "matches": matches, "created_for": created_for})


@require_http_methods(["POST"])
@transaction.atomic
def prefetched_catalog(request, slug):
    group = get_object_or_404(Category, slug=slug)
    child = group.product_set.create(title="Prefetched peer", available=True, stock=0)
    records = Product.objects.filter(category_id=group.pk).order_by("pk").prefetch_related("category")
    count = len(records)
    changed = Category.objects.filter(pk=group.pk).update(title="Changed in DB")
    first = records[0]
    previous = first.category.title
    first.category.title = "Shared in memory"
    labels = [record.category.title for record in records]
    fresh = Product.objects.prefetch_related("category").get(pk=child.pk)
    changed = Category.objects.filter(pk=group.pk).update(title=previous)
    removed = child.delete()
    return JsonResponse({"count": count, "previous": previous, "labels": labels, "fresh": fresh.category.title})


def catalog_bulk(request, pk):
    lookup = Product.objects.filter(available=True).in_bulk([pk, 1, pk])
    groups = Category.objects.in_bulk(request.GET.getlist("slug"), field_name="slug")
    items = [row.title for row in lookup.values()]
    group_names = [row.title for row in groups.values()]
    row = lookup.get(pk)
    if row is None:
        return JsonResponse({"items": items, "groups": group_names})
    return JsonResponse({"items": items, "groups": group_names, "selected": lookup[pk].title})


@require_http_methods(["POST"])
@transaction.atomic
def construct_catalog(request, slug):
    group = Category(slug=slug, title="New category")
    item = Product(title="Constructed", category=group)
    try:
        item.refresh_from_db()
    except Product.DoesNotExist as error:
        missing = str(error)
    else:
        missing = ""
    try:
        item.save()
    except ValueError as error:
        unsaved = str(error)
    else:
        unsaved = ""
    group.save(force_insert=True)
    item.save(force_insert=True)
    item.stock = 7
    item.save(force_update=True)
    item.refresh_from_db()
    snapshot = {"id": item.pk, "parent": item.category_id, "available": item.available,
                "stock": item.stock, "missing": missing, "unsaved": unsaved}
    item.delete()
    group.delete()
    return JsonResponse(snapshot)


@require_http_methods(["POST"])
def batch_submissions(request, title):
    a = Submission(title=title, rating=1)
    b = Submission(title=title + "-b", rating=2)
    try:
        rows = Submission.objects.bulk_create([a, b], batch_size=1)
    except IntegrityError:
        return JsonResponse({"conflict": True}, status=409)
    newer = Submission(title=title, rating=5)
    updated = Submission.objects.bulk_create([newer], update_conflicts=True, update_fields=["rating"], unique_fields=["title"])
    skipped = Submission(title=title, rating=7)
    ignored = Submission.objects.bulk_create([skipped], ignore_conflicts=True)
    return JsonResponse({"ids": [item.pk for item in rows], "updated": newer.pk, "ignored": skipped.pk,
                         "ratings": list(Submission.objects.filter(title__startswith=title).order_by("pk").values_list("rating", flat=True))})

@require_http_methods(["POST"])
def batch_revisions(request, title):
    a = Submission(title=title, rating=1)
    b = Submission(title=title + "-b", rating=2)
    saved = Submission.objects.bulk_create([a, b])
    a.rating = 3
    a.notify = True
    b.rating = 4
    duplicate = Submission(pk=a.pk, title=title, rating=9)
    affected = Submission.objects.bulk_update([a, duplicate, b], ["rating", "notify"])
    updated = list(Submission.objects.filter(title__startswith=title).order_by("pk").values_list("rating", "notify"))
    a.title = title + "-unique"
    b.title = title + "-unique"
    try:
        Submission.objects.bulk_update(saved, ["title"], batch_size=1)
    except IntegrityError:
        rolled_back = Submission.objects.filter(title=title).exists()
    else:
        rolled_back = False
    return JsonResponse({"updated": updated, "affected": affected, "rollback": rolled_back})

def empty_catalog(request):
    rows = Product.objects.none()
    found = rows.first()
    summary = rows.aggregate(rows=Count("*"), stock=Sum("stock", default=17))
    return JsonResponse({"count": rows.count(), "exists": rows.exists(), "missing": found is None,
                         "titles": list(rows.values_list("title", flat=True)), "aggregate": summary})


def reverse_catalog(request):
    ordered = Product.objects.order_by("title", "pk")
    backwards = ordered.reverse()
    return JsonResponse({"reverse": list(backwards.values_list("pk", flat=True)),
                         "forward": list(backwards.reverse().values_list("pk", flat=True))})


def catalog_range(request, low, high):
    bounds = Product.objects.filter(stock__range=(low, high))
    title = request.GET.get("title", "A")
    return JsonResponse({"matching": list(bounds.order_by("pk").values_list("pk", flat=True)),
                         "exact": list(Product.objects.filter(title__iexact=title).order_by("pk").values_list("pk", flat=True))})
