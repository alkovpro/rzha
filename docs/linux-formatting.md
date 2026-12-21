# Linux datetime formatting and Django text operations

The installed-package probe advanced from `off.days` in `_format_offset`, through
`push = newformat.append`, to `object.utcoffset()` in `_wrap_strftime` on Linux
CPython 3.11. The probe compiles the unmodified Django 4.2.27 import entry.
It stops while linking the method access. That method need not have run during
package initialization.

A separate integration test takes four unchanged functions from the installed
Linux `datetime.py`: `_format_time`, `_format_offset`, `_is_ascii_digit`, and
`_find_isoformat_datetime_separator`. It imports the native adapter for
`_datetime.timedelta` to supply duration objects. In the full stdlib source
the name `timedelta` is also defined by a Python class. Compiling that entire
class and module is still open.

## 20 duration, formatting and language capabilities

1. Construct a duration from integer positional or named components, from weeks through microseconds; enforce the Python day range.
2. Read normalized `days`, `seconds`, and `microseconds` for positive and negative durations.
3. Negate a duration and enforce overflow limits.
4. Divide durations with Python floor, modulo and `divmod` semantics; the remainder is a duration.
5. Scale a duration by an integer and floor-divide by an integer.
6. Add and subtract durations, including mixed-sign components.
7. Compare durations and test zero-duration truthiness.
8. Convert to seconds with `total_seconds()`.
9. Render durations as text, including day pluralization and the representation inside tuples.
10. Render zero-padded integer percent fields such as `%02d` and `%06d`.
11. Render character percent fields (`%c`).
12. Omit positional arguments with immutable string, integer, boolean or None defaults.
13. Update a binding with floor division assignment (`//=`).
14. Catch a named error from a local assignment in a function.
15. Execute a try-else body after a successful assignment, outside its handler.
16. Raise a supported built-in exception with one message argument.
17. Format positional brace fields, including zero-padded decimal fields and escaped braces.
18. Run a while loop that re-evaluates its condition.
19. Break out of a for or while loop.
20. Capture and invoke a list's bound append method after rebinding the original variable.

## 30 additional string methods

Each method below has a native-versus-CPython test. The package examples
identify users of the operation. Compiling those larger modules remains separate work.

- 21–26: `capitalize`, `casefold`, `center`, `count`, `endswith`, `find`.
  Examples include forms label generation, auth name matching, template padding,
  locale number formats, hostnames and ISO timezone separators.
- 27–32: `index`, `isdigit`, `isidentifier`, `isprintable`, `isspace`, `isupper`.
  Examples include base conversion, admin token parsing, URL resolver parameters,
  multipart filenames, HTML whitespace, and app configuration.
- 33–38: `join`, `ljust`, `lower`, `lstrip`, `partition`, `replace`.
  General positional `join(iterable)` complements the earlier generator specialization.
  Uses include fractional seconds, header names, archive paths and MIME types.
- 39–44: `rfind`, `rindex`, `rjust`, `rpartition`, `rsplit`, `rstrip`.
  Uses include HTML punctuation, URL callbacks, number formatting, dotted
  migration paths and multipart filenames.
- 45–50: `split`, `splitlines`, `startswith`, `strip`, `title`, `upper`.
  Uses include cookies, multiline text, content types and HTTP header names.

The methods support positional arguments. Search offsets count Unicode code
points. Whitespace splitting handles limited and reverse splits. Case folding,
title/capitalize, and several Unicode predicates currently accept ASCII input
and report an explicit limitation on other characters. Duration inputs in this
batch are integers. Exception handling covers a single assignment with one
typed handler and optional else, within a function.

Run `make check` for the host tests or build `Dockerfile.linux` via OrbStack.
`tests/datetime_text.py --source /path/to/python3.11/datetime.py` can also
exercise the Linux source on a host with a different standard-library layout.
The final Linux image runs the generated formatting binary and compares it
byte-for-byte with output recorded from CPython in the build stage.
