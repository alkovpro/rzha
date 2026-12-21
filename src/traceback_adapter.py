import linecache
import sys
from itertools import islice
from _collections import deque


def _flush_repeats(lines, count):
    if count > 3:
        extra = count - 3
        suffix = "s" if extra > 1 else ""
        lines.append(f"  [Previous line repeated {extra} more time{suffix}]\n")


def format_list(extracted_list):
    lines = []
    previous = None
    count = 0
    for filename, lineno, name, line in extracted_list:
        if line is None and lineno is not None:
            line = linecache.getline(filename, lineno)
        location = (filename, lineno, name)
        if previous != location or filename is None or lineno is None or name is None:
            _flush_repeats(lines, count)
            previous = location
            count = 0
        count += 1
        if count <= 3:
            text = f'  File "{filename}", line {lineno}, in {name}\n'
            if line and line.strip():
                text += "    " + line.strip() + "\n"
            lines.append(text)
    _flush_repeats(lines, count)
    return lines


def print_list(extracted_list, file=None):
    if file is None:
        file = sys.stderr
    for text in format_list(extracted_list):
        print(text, file=file, end="")


class FrameSummary:
    __slots__ = ("filename", "lineno", "name", "_line", "locals", "end_lineno", "colno", "end_colno")

    def __init__(self, filename, lineno, name, *, lookup_line=True, locals=None,
                 line=None, end_lineno=None, colno=None, end_colno=None):
        self.filename = filename
        self.lineno = lineno
        self.name = name
        self._line = line
        self.end_lineno = end_lineno
        self.colno = colno
        self.end_colno = end_colno
        if lookup_line:
            self.line
        self.locals = None
        if locals:
            snapshots = {}
            for key, value in locals.items():
                snapshots[key] = repr(value)
            self.locals = snapshots

    @property
    def line(self):
        if self._line is None:
            if self.lineno is None:
                return None
            self._line = linecache.getline(self.filename, self.lineno)
        return self._line.strip()

    def __iter__(self):
        return iter((self.filename, self.lineno, self.name, self.line))

    def __getitem__(self, index):
        return (self.filename, self.lineno, self.name, self.line)[index]

    def __repr__(self):
        return f"<FrameSummary file {self.filename}, line {self.lineno} in {self.name}>"


class StackSummary(list):
    @classmethod
    def extract(cls, frame_gen, *, limit=None, lookup_lines=True, capture_locals=False):
        if limit is None:
            limit = getattr(sys, "tracebacklimit", None)
            if limit is not None and limit < 0:
                limit = 0
        if limit is not None:
            if limit >= 0:
                frame_gen = islice(frame_gen, limit)
            else:
                frame_gen = deque(frame_gen, maxlen=-limit)
        result = cls()
        for frame, lineno in frame_gen:
            code = frame.f_code
            local_values = frame.f_locals if capture_locals else None
            filename = code.co_filename
            item = FrameSummary(filename, lineno, code.co_name, lookup_line=False, locals=local_values)
            result.append(item)
        if lookup_lines:
            for item in result:
                item.line
        return result

    def format(self):
        if not any(f.locals for f in self):
            return format_list([(f.filename, f.lineno, f.name, f.line) for f in self])
        result = []
        previous = None
        count = 0
        for frame in self:
            location = (frame.filename, frame.lineno, frame.name)
            if location != previous:
                _flush_repeats(result, count)
                previous = location
                count = 0
            count += 1
            if count <= 3:
                text = format_list([(frame.filename, frame.lineno, frame.name, frame.line)])[0]
                if frame.locals:
                    names = list(frame.locals)
                    names.sort()
                    for name in names:
                        text += "    " + name + " = " + frame.locals[name] + "\n"
                result.append(text)
        _flush_repeats(result, count)
        return result


def walk_stack(f):
    if f is None:
        f = sys._getframe().f_back.f_back.f_back.f_back
    while f is not None:
        yield f, f.f_lineno
        f = f.f_back


def extract_stack(f=None, limit=None):
    if f is None:
        f = sys._getframe().f_back
    result = StackSummary.extract(walk_stack(f), limit=limit)
    result.reverse()
    return result


def print_exc(limit=None, file=None, chain=True):
    print_exception(sys.exc_info()[1], limit=limit, file=file, chain=chain)


def format_exc(limit=None, chain=True):
    return "".join(format_exception(sys.exc_info()[1], limit=limit, chain=chain))


def walk_tb(tb):
    while tb is not None:
        yield tb.tb_frame, tb.tb_lineno
        tb = tb.tb_next


class TracebackException:
    __slots__ = ("exc_type", "stack", "_str", "_message", "__cause__", "__context__",
                 "__suppress_context__", "exceptions")

    def __init__(self, exc_type, exc_value, exc_traceback, *, limit=None, lookup_lines=True,
                 capture_locals=False, compact=False, _seen=None):
        self.exc_type = exc_type
        self._str = str(exc_value)
        self._message = format_exception(exc_type, exc_value, None, chain=False)
        self.stack = StackSummary.extract(walk_tb(exc_traceback), limit=limit,
                                          lookup_lines=lookup_lines, capture_locals=capture_locals)
        self.__cause__ = None
        self.__context__ = None
        self.__suppress_context__ = getattr(exc_value, "__suppress_context__", False)
        self.exceptions = None
        if _seen is None:
            _seen = []
        _seen.append(exc_value)
        cause = getattr(exc_value, "__cause__", None)
        context = getattr(exc_value, "__context__", None)
        if cause is not None and cause not in _seen:
            self.__cause__ = TracebackException(type(cause), cause, cause.__traceback__,
                    limit=limit, lookup_lines=lookup_lines, capture_locals=capture_locals,
                    compact=compact, _seen=_seen)
        if context is not None and context not in _seen:
            if not compact or (not self.__suppress_context__ and self.__cause__ is None):
                self.__context__ = TracebackException(type(context), context, context.__traceback__,
                        limit=limit, lookup_lines=lookup_lines, capture_locals=capture_locals,
                        compact=compact, _seen=_seen)

    @classmethod
    def from_exception(cls, exc, *args, **kwargs):
        return cls(type(exc), exc, exc.__traceback__, *args, **kwargs)

    def __str__(self):
        return self._str

    def format_exception_only(self):
        yield from self._message

    def format(self, *, chain=True):
        previous = None
        separator = ""
        if chain:
            if self.__cause__ is not None:
                previous = self.__cause__
                separator = "\nThe above exception was the direct cause of the following exception:\n\n"
            elif self.__context__ is not None and not self.__suppress_context__:
                previous = self.__context__
                separator = "\nDuring handling of the above exception, another exception occurred:\n\n"
        if previous is not None:
            yield from previous.format(chain=True)
            yield separator
        if self.stack:
            yield "Traceback (most recent call last):\n"
            yield from self.stack.format()
        yield from self.format_exception_only()

def clear_frames(tb):
    while tb is not None:
        try:
            tb.tb_frame.clear()
        except RuntimeError:
            pass
        tb = tb.tb_next
