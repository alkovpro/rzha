# Linux Django import: calendar dependencies

The acceptance command is `make django-import PYTHON=/venv/bin/python` in the
Linux build environment. At the end of this calendar batch it stopped inside CPython 3.11's `datetime.py`,
at `off.days` in `_format_offset`. The linker checks function bodies during
module loading. That diagnostic does not imply that Django called the function
while importing. The [next batch](linux-formatting.md) advances beyond this diagnostic.

The original full-import diagnostic stopped at the import of `math`. A second
probe passed the four module imports at the top of `datetime.py` and stopped at
`_time.struct_time`. A third passed that lookup and identified `off.days`.
The 20 items below are concrete requirements in that dependency and its callers.
The full import probes expose the first linking error. To exercise the code
behind those imports, the differential test also compiles the original prefix
of Linux's installed datetime.py through `_build_struct_time`. It retains the
imports, table initialization, assertions and function definitions in order.

1. **Native math binding.** `math.modf` accepts floats and integers and returns fractional and integral parts, including signed zero.
2. **Python version checks.** `sys.version_info` uses metadata from the interpreter selected with `--python`, with fields, tuple comparison and slicing.
3. **Integer-index protocol for native scalar types.** The standard-library `operator.index` accepts integers and converts booleans to integers.
4. **List literals.** The month-length and cumulative-offset tables initialize as mutable native lists.
5. **List indexing and slicing.** The calendar initialization loops over a shallow copy from `_DAYS_IN_MONTH[1:]`.
6. **Shared list mutation.** `append` changes the list seen through all aliases.
7. **For loops over sequences.** A simple loop target binds each element. List iteration observes appended elements.
8. **Augmented addition.** The month-table initializer accumulates `dbm += dim`. In-place list extension preserves aliases.
9. **Name deletion.** The module removes its temporary `dbm` and `dim` bindings after initialization.
10. **Integer remainder.** The leap-year predicate uses Python's divisor-sign convention.
11. **Integer multiplication.** The year-to-day conversion preserves arbitrary integer magnitude.
12. **Integer floor division.** Gregorian cycle counts round toward negative infinity.
13. **Chained comparisons.** Month and day bounds evaluate middle operands once and short-circuit.
14. **Assertion messages.** Error expressions run only on the failing branch.
15. **Augmented subtraction.** Ordinal conversion offsets the input and adjusts the month estimate.
16. **Integer divmod.** The quotient and remainder are computed together with Python's floor semantics.
17. **Tuple-target assignment.** Cycle decomposition unpacks a checked number of items before storing bindings.
18. **Arithmetic right shift.** Ordinal conversion estimates the month using `(n + 50) >> 5`.
19. **struct_time construction.** `_build_struct_time` returns a nine-element sequence with named time fields.
20. **Float literals and mixed numeric operations.** The timedelta source uses `dayfrac * (24.*3600.)`. Native floats support multiplication, addition, subtraction, unary signs and comparisons with integers beyond the exact float range.

Run `python3 tests/datetime_calendar.py` after `make debug`. The Linux Dockerfile
compiles this calendar program, saves CPython output, and runs the generated
executable in the final Python-free stage. The tests cover leap-century and
four-hundred-year boundaries, years 1 and 9999, 32 seeded sample dates, signed
80-digit arithmetic, aliasing, exception classes and short-circuit evaluation.
On hosts with a different datetime layout, pass `--source /path/to/datetime.py`
to test the Linux implementation.

Scope includes integer arithmetic and acyclic lists. Floating-point support is
partial. Loops support simple targets without loop-else, and unpacking supports
flat tuple targets. Module adapters provide only their listed exports. Target
metadata should come from the target Python environment.
