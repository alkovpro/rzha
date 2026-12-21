"""Build compact byte-decoding tables from the target Python's codec registry."""
import codecs
import encodings
from encodings import aliases
import importlib
import json
import pkgutil


def write_charsets(path):
    names = set(aliases.aliases) | set(aliases.aliases.values())
    names.update(m.name for m in pkgutil.iter_modules(encodings.__path__))
    groups = {}
    for name in sorted(names):
        try:
            codec = codecs.lookup(name)
        except LookupError:
            continue
        groups.setdefault(codec.name, set()).update((name, codec.name))
    lines = ["fn app_charset(name: &str) -> Option<FormEncoding> {",
             "    match normalize_codec(name).as_str() {"]
    for canonical, spellings in sorted(groups.items()):
        module = encodings.normalize_encoding(canonical)
        try:
            table = getattr(importlib.import_module("encodings." + module), "decoding_table", None)
        except ImportError:
            table = None
        if canonical == "utf-8":
            value = "FormEncoding::Utf8"
        elif canonical in ("ascii", "iso8859-1") or isinstance(table, str) and len(table) == 256:
            # Python uses U+FFFE to represent undefined charmap entries.
            data = [ord(bytes([b]).decode(canonical, errors="replace")) for b in range(256)]
            value = "FormEncoding::Single(&" + repr(data) + ")"
        else:
            value = "FormEncoding::Unsupported"
        keys = sorted({encodings.normalize_encoding(s).lower() for s in spellings})
        lines.append("        " + " | ".join(map(json.dumps, keys)) + f" => Some({value}),")
    lines.extend(["        _ => None,", "    }", "}"])
    path.write_text("\n".join(lines))


def write_filename_tables(path):
    """Use the build interpreter's HTML entities and Unicode printability rules."""
    import html
    import itertools
    from html.entities import html5

    def rust_string(s):
        return '"' + "".join(f"\\u{{{ord(c):x}}}" for c in s) + '"'
    lines = ["fn named_entity(name: &str) -> Option<&'static str> { match name {"]
    lines.extend(f"{json.dumps(k)} => Some({rust_string(v)})," for k, v in sorted(html5.items()))
    lines += ["_ => None, } }", "fn numeric_entity(cp: u32) -> String { match cp {"]
    for cp in sorted(html._invalid_codepoints | html._invalid_charrefs.keys()):
        lines.append(f"{cp} => {rust_string(html.unescape(f'&#{cp};'))}.to_owned(),")
    lines += ["_ => char::from_u32(cp).unwrap_or(char::REPLACEMENT_CHARACTER).to_string(), } }"]
    limits = [next(group) for _, group in itertools.groupby(range(0x110000), key=lambda i: chr(i).isprintable())]
    lines += [f"const PRINT_BOUNDARIES: &[u32] = &{limits!r};"]
    path.write_text("\n".join(lines))
