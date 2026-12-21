__version__ = "1.0"
__doc__ = "CSV parsing and writing."
QUOTE_MINIMAL = 0
QUOTE_ALL = 1
QUOTE_NONNUMERIC = 2
QUOTE_NONE = 3
_dialects = {}
_limit = 131072


class Error(Exception):
    pass


def field_size_limit(*args):
    global _limit
    previous = _limit
    if len(args) > 1:
        raise TypeError('field_size_limit takes at most one argument')
    if args:
        new_limit = args[0]
        if type(new_limit) is not int:
            raise TypeError("limit must be an integer")
        if new_limit < -9223372036854775808 or new_limit > 9223372036854775807:
            raise OverflowError("Python int too large to convert to C long")
        _limit = new_limit
    return previous


def list_dialects():
    return list(_dialects)


def get_dialect(name, /):
    if name not in _dialects:
        raise Error("unknown dialect")
    return _dialects[name]


def unregister_dialect(name, /):
    if name not in _dialects:
        raise Error("unknown dialect")
    del _dialects[name]


def _option(base, options, name, default):
    if name in options:
        return options[name]
    return getattr(base, name, default)


def _char(name, value, optional):
    if optional and value is None:
        return None
    if not isinstance(value, str) or len(value) != 1:
        raise TypeError('"' + name + '" must be a 1-character string')
    return value


class Dialect:
    def __init__(self, dialect=None, **options):
        if isinstance(dialect, str):
            dialect = get_dialect(dialect)
        for key in options:
            if key not in ("delimiter", "doublequote", "escapechar", "lineterminator", "quotechar", "quoting", "skipinitialspace", "strict"):
                raise TypeError("'" + key + "' is an invalid keyword argument for this function")
        self._delimiter = _char("delimiter", _option(dialect, options, "delimiter", ","), False)
        self._quotechar = _char("quotechar", _option(dialect, options, "quotechar", '"'), True)
        self._escapechar = _char("escapechar", _option(dialect, options, "escapechar", None), True)
        self._lineterminator = _option(dialect, options, "lineterminator", "\r\n")
        if not isinstance(self._lineterminator, str):
            raise TypeError("lineterminator must be set")
        self._doublequote = bool(_option(dialect, options, "doublequote", True))
        self._strict = bool(_option(dialect, options, "strict", False))
        self._skipinitialspace = bool(_option(dialect, options, "skipinitialspace", False))
        self._quoting = _option(dialect, options, "quoting", QUOTE_MINIMAL)
        if self._quotechar is None and "quoting" not in options and "quotechar" in options:
            self._quoting = QUOTE_NONE
        if type(self._quoting) is not int or self._quoting not in (0, 1, 2, 3):
            raise TypeError('bad "quoting" value')
        if self._quotechar is None and self._quoting != QUOTE_NONE:
            raise TypeError("quotechar must be set if quoting enabled")

    @property
    def delimiter(self):
        return self._delimiter

    @property
    def quotechar(self):
        return self._quotechar

    @property
    def escapechar(self):
        return self._escapechar

    @property
    def lineterminator(self):
        return self._lineterminator

    @property
    def quoting(self):
        return self._quoting

    @property
    def doublequote(self):
        return self._doublequote

    @property
    def strict(self):
        return self._strict

    @property
    def skipinitialspace(self):
        return self._skipinitialspace


def _format(dialect, options):
    if isinstance(dialect, str):
        dialect = get_dialect(dialect)
    if isinstance(dialect, Dialect) and not options:
        return dialect
    return Dialect(dialect, **options)


def register_dialect(name, dialect=None, **options):
    if not isinstance(name, str):
        raise TypeError("dialect name must be a string")
    _dialects[name] = _format(dialect, options)


class reader:
    def __init__(self, iterable, dialect=None, **options):
        self._lines = iter(iterable)
        self.dialect = _format(dialect, options)
        self.line_num = 0

    def __iter__(self):
        return self

    def __next__(self):
        fmt = self.dialect
        row = []
        field = []
        mode = "start"
        numeric = False
        for line in self._lines:
            if not isinstance(line, str):
                raise Error("iterator should return strings, not " + type(line).__name__ + " (the file should be opened in text mode)")
            self.line_num += 1
            for ch in line:
                if mode == "end":
                    if ch not in "\r\n":
                        raise Error("new-line character seen in unquoted field - do you need to open the file with newline=''?")
                elif mode == "escaped" or mode == "quoted escape":
                    field.append(ch)
                    if mode == "quoted escape":
                        mode = "quoted"
                    elif ch in "\r\n":
                        mode = "escaped newline"
                    else:
                        mode = "plain"
                elif mode == "quoted":
                    if ch == fmt.escapechar:
                        mode = "quoted escape"
                    elif ch == fmt.quotechar:
                        mode = "after quote" if fmt.doublequote else "plain"
                    else:
                        field.append(ch)
                elif mode == "after quote" and ch == fmt.quotechar:
                    field.append(ch)
                    mode = "quoted"
                elif mode == "start" and ch == fmt.quotechar and fmt.quoting != QUOTE_NONE:
                    mode = "quoted"
                elif ch == fmt.delimiter or ch in "\r\n":
                    if ch == fmt.delimiter or row or mode != "start":
                        text = "".join(field)
                        row.append(float(text) if numeric else text)
                    numeric = False
                    field = []
                    mode = "start" if ch == fmt.delimiter else "end"
                elif mode == "after quote" and fmt.strict:
                    raise Error("'" + fmt.delimiter + "' expected after '" + fmt.quotechar + "'")
                elif ch == fmt.escapechar:
                    mode = "escaped"
                elif mode != "start" or ch != " " or not fmt.skipinitialspace:
                    if mode == "start":
                        numeric = fmt.quoting == QUOTE_NONNUMERIC
                    field.append(ch)
                    mode = "plain"
                if field and len(field) > _limit:
                    raise Error("field larger than field limit (" + str(_limit) + ")")
            if mode == "escaped" or mode == "quoted escape":
                field.append("\n")
                mode = "quoted" if mode == "quoted escape" else "escaped newline"
            elif mode not in ("quoted", "escaped newline"):
                if mode != "end" and (mode != "start" or row):
                    text = "".join(field)
                    row.append(float(text) if numeric else text)
                return row
        if mode != "start":
            if fmt.strict:
                raise Error("unexpected end of data")
            row.append("".join(field))
            return row
        raise StopIteration()


class writer:
    def __init__(self, output, dialect=None, **options):
        self._write = getattr(output, "write", None)
        if not callable(self._write):
            raise TypeError('argument 1 must have a "write" method')
        self.dialect = _format(dialect, options)

    def writerow(self, values, /):
        fmt = self.dialect
        fields = []
        for value in values:
            quoted = fmt.quoting == QUOTE_ALL or (fmt.quoting == QUOTE_NONNUMERIC and not (isinstance(value, (int, float)) or hasattr(type(value), '__float__') or hasattr(type(value), '__index__')))
            text = "" if value is None else str(value)
            output = []
            for ch in text:
                if ch in fmt.lineterminator or ch in (fmt.delimiter, fmt.quotechar, fmt.escapechar):
                    escape = fmt.quoting == QUOTE_NONE or ch == fmt.escapechar
                    if ch == fmt.quotechar and fmt.quoting != QUOTE_NONE:
                        if fmt.doublequote:
                            output.append(ch)
                        else:
                            escape = True
                    if escape:
                        if fmt.escapechar is None:
                            raise Error("need to escape, but no escapechar set")
                        output.append(fmt.escapechar)
                    else:
                        quoted = True
                output.append(ch)
            text = "".join(output)
            fields.append(fmt.quotechar + text + fmt.quotechar if quoted else text)
        if fields == [""]:
            if fmt.quoting == QUOTE_NONE:
                raise Error("single empty field record must be quoted")
            fields[0] = fmt.quotechar + fmt.quotechar
        return self._write(fmt.delimiter.join(fields) + fmt.lineterminator)

    def writerows(self, rows, /):
        for row in rows:
            self.writerow(row)
