"""Validate a JSON array of products with Luhn-checked numeric inventory IDs."""
import json
import sys

from luhn import verify


def validate(records):
    if not isinstance(records, list):
        return "expected a JSON array"
    ids = set()
    for index, row in enumerate(records):
        label = f"product {index + 1}"
        if not isinstance(row, dict):
            return f"{label}: expected an object"
        sku = row.get("sku")
        if not isinstance(sku, str) or len(sku) < 2:
            return f"{label}: expected a numeric SKU with a Luhn check digit"
        if any(c not in "0123456789" for c in sku) or not verify(sku):
            return f"{label}: invalid SKU checksum or digits"
        if sku in ids:
            return f"{label}: duplicate SKU {sku}"
        ids.add(sku)
        title = row.get("title")
        if not isinstance(title, str) or not title.strip():
            return f"{label}: title must be a nonempty string"
        stock = row.get("stock")
        if type(stock) is not int or stock < 0:
            return f"{label}: stock must be a nonnegative integer"
    return None


def validate_file(catalog):
    try:
        text = catalog.read_text(encoding="utf-8")
    except OSError:
        sys.stderr.write("cannot read catalog file\n")
        return 1
    except UnicodeError:
        sys.stderr.write("catalog must be UTF-8\n")
        return 1
    try:
        products = json.loads(text)
    except ValueError:
        sys.stderr.write("invalid JSON\n")
        return 1
    error = validate(products)
    if error is not None:
        sys.stderr.write(error + "\n")
        return 1
    print(f"Valid catalog: {len(products)} products")
    return 0
