# Native fixed-offset datetimes on Linux

The full Django import now reaches CPython 3.11's `datetime._cmperror`. The first
linking diagnostic is the lookup of `__name__` on `type(x)`. The probe parsed 535
modules and reported 22 unresolved imports. Parsing a module does not establish
that it compiles.

## Accounting for this batch

The 50 items below count independently observable native behaviors. Format
directives that share an implementation or are aliases are grouped together.
Several behaviors together unblock one Python library function.

| Items | Behavior exercised by the differential test |
| --- | --- |
| 1–4 | Construct a date, a time, a datetime and a named fixed-offset timezone |
| 5–8 | Resolve UTC, retrieve a fixed offset, retrieve a zone name containing a percent sign, query daylight saving time |
| 9–12 | Read fold, extract the date, extract the local time, extract the time with its zone |
| 13–16 | Compute an ordinal, Monday-zero weekday, ISO weekday and aware POSIX timestamp |
| 17–20 | Produce local and UTC time tuples, format a datetime with a custom ISO separator, compare equivalent times across offsets |
| 21–25 | Abbreviated weekday, full weekday, abbreviated month, full month, four-digit year |
| 26–30 | Two-digit year, century, month number, zero-padded day, space-padded day |
| 31–35 | 24-hour clock, 12-hour clock, minute, second, AM/PM |
| 36–40 | Sunday-zero weekday, ISO weekday number, day of year, Sunday-based week, Monday-based week |
| 41–45 | ISO week year, two-digit ISO week year, ISO week number, ISO calendar date, C-locale short date |
| 46–50 | Clock with seconds, clock with minutes, C-locale date and time, numeric offset with fractional seconds, timezone name in formatted output |

The formatting test uses 1 January 2016 (ISO week 53 of 2015), leap day, a naive
datetime, and a plain date. The Linux test extracts the installed source of
`_wrap_strftime`, `_parse_hh_mm_ss_ff`, `_parse_isoformat_time`, and
`_is_ascii_digit`. It also extracts Django's `is_aware` and `is_naive`.
The ISO parser exercises range iteration, indexed list writes and multiplication,
short-circuit digit checks, fractional-second truncation, and signed offsets.
A separate statement sequence reads a class defined after the referring function
and observes an attribute set after the class definition.

Run `make check PYTHON=/path/to/django-venv/bin/python` for host tests. Building
`Dockerfile.linux` additionally compares the generated executable's output with
CPython in the final Python-free stage. The supported scope is the C locale and
fixed-offset zones. Geographic timezone rules, general Python classes and the
full Django application remain open.
