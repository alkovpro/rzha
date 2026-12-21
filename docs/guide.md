# Rzha technical guide

Run commands from the repository root. Start with the [quick start](../README.md#quick-start) to check your toolchain. The later sections record compiler experiments across multiple Django versions.

## Target platform

**Linux is the primary output platform.** The application acceptance target builds and runs a stripped ARM64 executable on Debian Bookworm. The runtime image supplies glibc, libm and libgcc. Its HTTP transport, regex engine and SQLite support are linked into the executable. The project also builds a separate native macOS executable.

The build environment determines which Python modules, extension metadata and platform branches the transpiler sees. The Docker stages collect these inputs on Linux. The independent full-library dependency report includes imports discovered in conditional branches. Additional architectures and libc implementations require their own builds and acceptance tests.

## Build the Django 5.2.15 application

The application build starts from `examples/django_hello/hello/wsgi.py`. It loads the WSGI configuration with the pinned Django installation at build time, reads the URL resolver in matching order, and follows calls from each reachable view into project helpers. It sends the resulting Python functions and Django’s selected `HttpResponseBase.make_bytes` expression through the Rust transpiler. At runtime the executable routes HTTP requests, calls the compiled view and encodes its response. The executable accepts a listen address and defaults to `127.0.0.1:8000`.

Set up the [Django environment](../README.md#django-example) first. For a native macOS build, use the project Python environment, Rust, the Xcode Command Line Tools and these Homebrew dependencies. The check builds the application and compares its HTTP responses with Django.

```sh
brew install libevent pcre2 pkgconf
make check-django-application PYTHON=.venv/bin/python
out/macos-django-application/application migrate --run-syncdb
out/macos-django-application/application 127.0.0.1:8000
```

### Run the catalog with local PostgreSQL on macOS

The PostgreSQL executable uses libpq for queries and schema creation. This example assumes a local test database named `django_hello` on `127.0.0.1:5432` and an existing libpq password file at `out/local-db.pgpass` (mode `0600`). From the repository root, select the application login and start the app:

```sh
export PGUSER=django_hello
export PGPASSFILE="$PWD/out/local-db.pgpass"
./out/macos-django-postgres/application migrate --run-syncdb
./out/macos-django-postgres/application 127.0.0.1:8001
```

Open [Product catalog](http://127.0.0.1:8001/catalog/), choose **Add a product**, enter its title and stock, then save. The app opens the saved product and lists it in the catalog. On its detail page, **Edit product** opens the prefilled form. **Delete product** opens a confirmation page where you can cancel or confirm and return to the catalog. The [homepage](http://127.0.0.1:8001/) also links to submissions and feedback.

For a different server, use your own libpq credentials and set `PGHOST`, `PGPORT`, or `PGDATABASE` to override the connection.

Static files are embedded by default. To edit CSS while the app runs, use the database environment above and start it with a local folder:

```sh
DJANGO_STATIC_DIR="$PWD/examples/django_hello/hello/assets" \
  ./out/macos-django-postgres/application 127.0.0.1:8001
```

Edit `catalog.css` in that folder and refresh. In this mode the existing `/assets/` routes read regular files on each request and send `Cache-Control: no-store`. Added files are immediately available, and missing files return 404. To switch back to the embedded assets, restart with `DJANGO_STATIC_DIR` unset.

For a rebuild, put PostgreSQL's `pg_config` on PATH, install the build-time driver with `.venv/bin/python -m pip install 'psycopg[binary]==3.3.9'`, and run `make check-django-postgres`. The check uses temporary schemas in that database and compares product creation, editing, validation, deletion, redirects, and persisted rows with Django 5.2.15.

### Linux application build

To produce the Linux image on macOS, build and serve it through OrbStack.

```sh
docker --context orbstack build --target django-application -f Dockerfile.linux -t rzha-django-application:5.2.15 .
mkdir -p out/app-data
docker --context orbstack run --rm -v "$PWD/out/app-data:/data" -w /data \
  rzha-django-application:5.2.15 migrate --run-syncdb
docker --context orbstack run --rm -v "$PWD/out/app-data:/data" -w /data \
  -p 127.0.0.1:8000:8000 rzha-django-application:5.2.15
```

On Linux with the project Python environment, Rust, a C toolchain, pkg-config, and the libevent, PCRE2 and SQLite development files, run:

```sh
make check-django-application PYTHON=.venv/bin/python
out/linux-django-application/application migrate --run-syncdb
out/linux-django-application/application 127.0.0.1:8000
```

`application.json` lists the embedded routes, view functions and project helpers. The parity test compares the status, reason, content type, custom headers and raw body against Django, including a response whose bytes change between requests. The stripped Linux ARM64 executable runs in Debian Bookworm with glibc and libgcc. Both native builds include the HTTP transport and require no Python installation or project source files at runtime.

The application profile accepts project-local model apps with stock initialization. It specializes ordered `path()` routes, supported `re_path()` patterns, nested includes, synchronous function and class-based views, method decorators, HEAD and OPTIONS. The middleware pipeline supports SecurityMiddleware, CommonMiddleware and XFrameOptionsMiddleware with supported settings. Views can read headers, cookies, form fields and raw bodies, select a response status, update headers, set cookies and redirect. Unmatched paths receive a plain 404. Rebuild after changing views, routing, templates, embedded static files or settings.

The separate `make django-import` check exercises full-library linking. The application build covers reachable code in this profile. General WSGI hosting, Django debug error pages, arbitrary middleware, async views and arbitrary third-party apps remain outside it.

All five built-in path converters (`str`, `int`, `slug`, `uuid`, and `path`) use Django’s route regex. The application passes captures to the view by name, including keyword-only parameters and statically keyed `**kwargs`. For example, `GET /items/0007/blue-widget/` returns `Item 7: blue-widget`. Each included URLconf consumes its own prefix. Child captures and URL defaults follow Django’s precedence. A converter raising `ValueError` lets the resolver try the next route.

For a project-defined converter, the builder specializes a stateless `to_python()` method using the supported Python expressions. Its regex must compile with the native regex engine. Unsupported reachable converter code produces a build diagnostic. Incoming route matching uses `to_python()`. Named URL generation uses the pinned reverse table, built-in converters and UTF-8 percent encoding.

Views can return `JsonResponse` from nested dictionaries, sequences, strings, integers, floats, booleans, nulls and UUIDs. For example, `GET /api/items/0007/blue/` returns `{"id": 7, "label": "blue"}`. Top-level arrays and scalars require `safe=False`. Supported literal encoder options include indentation, separators, key ordering, ASCII escaping and non-finite float handling. The `/api/json/` endpoint decodes JSON request bodies at runtime. Custom encoder classes require additional support.

The example includes `/api/search/?q=blue&tag=a&tag=b` for multi-valued UTF-8 query input, `/api/echo/` for binary POST and PUT bodies, and `/page/7/blue/` for HTML. The application reads configured Django limits when it builds. Exceeding a limit on a value accessed by a view yields HTTP 400. The HTTP transport accepts bodies up to 8 MiB.

The sample accepts URL-encoded and multipart submissions. `POST /api/feedback/` validates a bound Django form and returns cleaned data or field errors. `POST /api/upload/` reports the attachment’s name, MIME type and decoded size. `POST /api/upload/raw/` returns the bytes read from the uploaded file.

The catalog uses a separate `catalog.sqlite3` in the server’s working directory. From the repository root, initialize it with the native app and start the server:

```sh
./out/macos-django-application/application migrate --run-syncdb
./out/macos-django-application/application 127.0.0.1:8000
```

Open `http://127.0.0.1:8000/` to browse the example. Create a submission, then open **Saved submissions** to find and edit it. The catalog starts empty in a fresh database.

The Linux executable accepts the same arguments. Django generates the SQLite schema at build time. Running syncdb again preserves existing tables and rows. Projects with numbered migrations or migration signal handlers still require Django’s migration runner.

Run both commands from the same working directory so they use the same `catalog.sqlite3`. The Docker example mounts that directory read-write so SQLite can create its journal.

`/catalog/` and `/catalog/1/` render model-backed list and detail pages. `/browse/?page=last` uses SQL pagination. The catalog views support forward foreign-key reads, joins and projections. Form submissions create and edit records, and the reservation endpoint uses a conditional SQL update with an `F()` expression. The catalog also exercises ordered first and last records, indexed projections, slices, and aggregate totals. The build manifest records parameterized SQL from Django’s SQLite compiler. The Linux parity suite exercises writes against independent, disposable Django and native databases.

The catalog lookup endpoint catches the model-specific `DoesNotExist` and `MultipleObjectsReturned` exceptions. Submission views use `get_or_create()`, `update_or_create()`, instance saves and field refreshes. Deleting a category removes its aliases and clears the nullable category on its products. Run `migrate --run-syncdb` on an existing example database to add the alias table.

The SQLite executor shares one connection for the lifetime of a default-database atomic block. The example tests outer rollback, nested savepoints, rollback without a savepoint, durable blocks and atomic view decorators. The application profile supports the synchronous request lifecycle.

The `/feedback/` form view renders individual bound fields with error lists. `/submissions/new/` and `/submissions/<pk>/` use stock Django generic editing views. The delete view displays a confirmation and accepts POST or DELETE. The build specializes the pinned Django widget templates and visible-field form layouts, including `as_p`, `as_table`, `as_ul` and the default div layout. These routes use the example's configured middleware.

Catalog queries support grouped `annotate()`, filtering on aggregates, `aggregate()` over distinct and sliced querysets, compound `Q` conditions and `in_bulk()` on a unique scalar field. A saved queryset captures its filter values when constructed and caches its rows when evaluated. Views can iterate over model rows and projected tuples, and templates can iterate over querysets. The relationship examples cover reverse foreign-key manager reads and creation, forward `select_related()`, and forward `prefetch_related()` sharing one related object across matching rows.

The batch submission routes exercise `bulk_create()` and `bulk_update()` on concrete SQLite models. They check duplicate keys, conflict updates, ignored conflicts and rollback across multiple batches. A default-database `transaction.on_commit()` callback can be a project function or a `functools.partial` of one. The callback runs after the outer commit. Rolling back a savepoint discards the callbacks registered inside it.

The negotiation endpoint uses Django’s media-type preferences for the request’s Accept header. Cacheable views support Vary and Cache-Control decorators. The revision route checks ETag preconditions before calling its view, including weak tags and wildcard matches. Generic RedirectView routes can reverse a named URL, interpolate path captures and preserve the query string.

The template compiler uses the configured DjangoTemplates loader at build time. It embeds selected templates, literal includes, parent layouts, blocks and `block.super`. It supports scalar interpolation with escaping, `autoescape`, `if`, `with`, sequence loops, named URL reversal and selected request, static, media, timezone and language context values. The sample serves embedded files from its configured static root, including conditional GET and HEAD responses.

To build the application and exercise HTTP parity inside Linux on a Mac, run the dedicated test stage.

```sh
docker --context orbstack build --target django-application-check -f Dockerfile.linux .
```


## Exploring the transpiler with Graphify

From the repository root, build the local code index and inspect how the linker discovers dependencies.

```sh
uv tool install --python 3.12 graphifyy
graphify update .
graphify explain link_nested_sources
graphify path src_linker_compile src_linker_linker_load --directed
```

Open `graphify-out/graph.html` to browse the graph. Run `graphify update .` after editing source. The index covers this repository's Rust and Python code. Use the Linux compilation report for target-specific dependency resolution and a run of the same Django entry point under CPython to check which imports execute.

## First compiler experiment

The original prototype used RustPython's parser
and AST visitor, **not its interpreter**. It parses statically discoverable imports,
writes a JSON report of unsupported statements and unresolved imports, and exits
with status 2 when translation is blocked. The initial lowering accepts only
strings, integers, booleans, `None`, name assignments/reassignment, addition/subtraction,
single-argument `print`, and top-level functions with positional parameters.
Functions may omit annotations or use `str`, `int`, `bool` and `None` annotations.
Annotations are not runtime type checks, matching Python. Bare returns and
fallthrough return `None`. Calls can target
previously defined supported functions; their discarded return values still
execute. Other constructs fail explicitly. Status 1 indicates an input/tool error.

Compilation now uses a serializable intermediate representation:
Python AST → checked IR → Rust source. Successful runs emit `ir.json` alongside
`main.rs`; blocked runs remove both old files. Functions have their own local
scope. A native Rust enum represents values. Lists share mutable storage across bindings;
helpers in `src/value_runtime.rs` are compiled into generated code, not interpreted.
Integers use canonical signed decimal digits with arbitrary magnitude, not
fixed-width Rust integers. Addition/subtraction and comparisons preserve large
values without overflow; unary signs and bool/integer numeric behavior are
supported. This is a deliberately simple representation, not an optimized bigint
library. Integer multiplication, floor division, modulo, divmod and right shift use
Python sign rules. Float literals and selected float operations are supported. See `examples/pure/integers.py`.
Identity comparisons with literal `None` are supported; general identity remains
blocked. Python
identifiers are encoded before emission to avoid Rust keyword collisions.

Module assignments now populate native state, and functions read that
state at call time. Reassignment is visible to subsequent calls, including globals
initialized after a function definition. A read before initialization exits with
`NameError` (without a CPython traceback). Function-local assignments still follow
whole-function scoping and cannot accidentally fall back to a global. `global`
declarations and writes to globals from functions remain unsupported.

This is not general Python type inference. User classes,
forward calls across intervening module statements, nonliteral defaults, general keyword calls, decorators,
closures, function rebinding and first-class functions remain unsupported.
The compiler checks positional arity and local binding before emission. It also
accounts for Python's whole-function local scope when a local assignment shadows
a function. Rebinding `print`/`str` is rejected.

### Conditional control flow

Functions support nested `if`/`elif`/`else`, early returns and `pass`. Tests may
use scalar truthiness, `not`, short-circuit `and`/`or`, and single
comparisons (`==`, `!=`, `<`, `<=`, `>`, `>=`). Boolean operations also work in
value context: `and`/`or` return the selected operand without coercion, and skip
unneeded calls. Printing uses Python's `True`, `False` and `None` spellings.
Mixed supported-type equality works; invalid ordering or concatenation raises
`TypeError` in generated code. Booleans participate in integer addition,
subtraction and comparison (`True == 1`, `False == 0`). Ordered and equality comparisons can be chained. Conditional imports remain restricted. See `examples/pure/values.py`.

Module initialization also supports nested conditions, scalar assignments,
reassignment, calls and `pass`. Functions observe the state established by those
branches. Direct reads of a conditionally uninitialized global produce `NameError`.
The linker exports new conditional names only when both branches initialize them;
possibly missing exports are conservatively rejected. Conditional imports and
function/class definitions remain unsupported even in an inactive branch.
`examples/pure/module_conditions.py` and the source-package fixture cover this path.

Local assignments use native storage shared across branches. The compiler merges
definite assignments from continuing paths and rejects potentially uninitialized
local reads. Function paths without explicit returns yield `None`. Source linking accounts
for assignments nested in branches when determining whole-function local scope.
`examples/pure/conditions.py` exercises branches, short-circuit side effects,
global reads, local reassignment and complete returns against CPython.

### Source dependency compilation

The static linker now compiles unconditional top-level source imports. It loads
dependencies, runs package initializers before child modules, renames module
symbols, and combines supported statements into the checked IR. Initializers
appear at their first import position and run once. Imported functions become
direct Rust calls, with no runtime Python import machinery.

Supported forms include `import module`, `import package.child as alias`,
`from module import name as alias`, source re-exports, and relative imports inside
dependencies. Imported scalar values and module-qualified function calls are
supported. Imported scalar bindings are copied at import time; module-qualified
value reads use the source module's state. Function references to module aliases
must still be resolvable when the function is defined. A source entrypoint executes as a script, with no enclosing package
initialization or implicit relative-import context.

This is limited to a statically linked subset. Circular imports requiring partial
module state, import hooks, namespace packages during compilation, star imports,
imports inside functions/branches, dynamic imports, import-name rebinding, and
dotted imports without aliases are rejected. Package-attribute/submodule conflicts
are rejected instead of guessing the effect on existing module references. Native
extensions and built-ins still require implementations; none are replaced by
successful stubs. Unsupported code in a dependency blocks the whole binary.

The JSON report distinguishes `compilation_succeeded`/`compilation_errors` from
per-module `standalone_blockers`. The latter describe lowering a module without
its linking context, and may include references resolved by the linker. The
conservative scan's unresolved imports are inventory, not a separate success
criterion; actual compilation must successfully link every import it encounters.
Linked IR diagnostics include the originating source path and byte offset.

Directories: `src/` contains the Rust prototype; `examples/` contains Python
fixtures; `tests/` contains request, output parity, and resolver checks. Generated reports and
Rust output live in ignored `out/`.

### Setup and run

On macOS, install Rust from https://rustup.rs, then run `make` (or `make build-macos`).
The Makefile automatically includes rustup's standard `~/.cargo/bin` directory,
even if the shell hasn't reloaded its PATH. An absent Cargo installation produces
an explicit setup message.
The native release transpiler is `target/release/rzha`, built for the
Mac's architecture. `make debug` builds the development version; `make test` runs
Rust unit tests. `make check` also runs integration tests and requires Python 3.11
with the Django fixture installed as described below. `PYTHON` defaults to the
project virtual environment when present, otherwise `python3`.

`make example` transpiles, compiles and runs the multi-module fixture. Override
it with `make example EXAMPLE=examples/pure/integers.py OUT=out/integers`.
`make help` lists all targets. `CARGO`, `RUSTC`, `RUSTFMT`, and `PYTHON` can be
overridden for a nonstandard toolchain. `make fmt`/`make lint` include the emitted
value-runtime source, which is embedded as text and isn't found by Cargo fmt.

Install a stable Rust toolchain and Python 3.11, then:

```sh
python3.11 -m venv .venv
.venv/bin/pip install -r examples/django_hello/requirements.txt
cargo test
cargo build
python3.11 tests/transpiler_smoke.py
.venv/bin/python tests/resolver_smoke.py
.venv/bin/python tests/linker_smoke.py
.venv/bin/python tests/django_smoke.py
.venv/bin/python examples/django_hello/manage.py runserver 127.0.0.1:8000
```

The Linux import and hello-world targets use Django 5.2.15. The lockfile pins its
dependencies. Historical fixture counts below refer to the releases on which they were measured.

Compile the supported fixture to an actual binary:

```sh
cargo run -- examples/pure/hello.py out/pure
rustc out/pure/main.rs -o out/pure/hello
./out/pure/hello
```

The next native fixture exercises functions and assignments:

```sh
cargo run -- examples/pure/functions.py out/functions
rustc out/functions/main.rs -o out/functions/hello
./out/functions/hello
```

`examples/pure/globals.py` checks global reassignment and initialization timing.

Compile a package and its dependencies:

```sh
cargo run -- examples/modules/main.py out/modules
rustc out/modules/main.rs -o out/modules/hello
./out/modules/hello
```

The differential test compares this four-module executable against CPython,
including package initialization order, repeated imports, aliases, re-exports,
module attributes and call side effects. Negative cases cover unsupported
dependencies, premature reads during circular imports, missing exports, alias rebinding and local/module shadowing.

### Linux verification

```sh
docker --context orbstack build -f Dockerfile.linux -t rzha-linux-test .
docker --context orbstack run --rm rzha-linux-test
```

The multi-stage recipe caches Django's installation before copying compiler
sources, so changing the compiler does not redownload Django. It builds and tests
on Linux, runs differential output checks
against CPython and the Django smoke test, then copies only the generated multi-module example
binary into a Debian runtime image. The final build step checks both the output
and absence of Python. It targets the builder's Linux architecture; this does not
yet establish a cross-architecture release baseline or a static binary.

Verified through OrbStack on 25 November 2026 for **Linux arm64 / Debian
Bookworm (glibc)**. Rust unit tests, native-output parity, dependency resolver,
and source-linker integration tests passed. The generated four-module executable
ran successfully in the final image, whose build also checked that Python was
absent. The Django request smoke test passed under Python in the build stage;
this does **not** establish Django compilation. The example executable is also
exported locally to ignored `out/linux/hello`. It is a dynamically linked ELF
binary, not a static binary. Linux amd64 remains unverified.

OrbStack must be running. Its explicit Docker context avoids changing the user's
default context. On another Linux Docker installation, omit `--context orbstack`.

Attempt the Django application and dependencies (expected exit status **2**):

```sh
cargo run -- examples/django_hello/hello/wsgi.py out/django \
  examples/django_hello --python .venv/bin/python
```

Inspect `out/django/report.json`. Import discovery visits nested function/class
bodies and both branches, so this is a conservative syntactic inventory, not an
execution trace. It follows package initializers as well as explicit modules.
Relative imports and existing `from package import submodule` candidates are
followed. Explicit import roots take precedence; regular packages, module
shadowing, namespace packages and import cycles are handled. `--python` queries
build-time Python for standard-library/site-package locations, native extension
suffixes, and built-in/frozen module names. Paths are canonicalized so symlinked
Python installations retain correct package identity. The application and its
dependencies are not imported during this query.

Reports separate source, native extensions, built-ins, frozen-only modules, and
missing modules. Discovering a native/built-in/frozen dependency does **not**
provide an implementation. Available source is preferred for frozen modules;
no frozen bytecode is embedded. Absent `from package import name` submodule
candidates are recorded as `attribute_or_missing`: they may be valid attributes,
but exports are not verified yet. Calls visibly named `__import__`,
`import_module`, or `*.import_module` are recorded, not followed. This heuristic
does not track aliases, wrappers or reassigned names.

Conditional/optional imports are not pruned. Custom import hooks, `sys.modules`
aliases, package `__path__` changes, zipped/bytecode-only packages, and source
encoding cookies are not supported. UTF-8 source is required. Parse errors are
recorded as blockers while the remaining graph is still analyzed.
Unresolved imports are reported; they are never replaced with working stubs.
This is an incomplete inventory containing potentially unused branches, not an
exact list of runtime requirements.
An unsupported run removes old `main.rs` output but does not manage binaries
previously compiled by the user.

The initial run parsed 54 modules and reported 83 unresolved import names.
The improved WSGI scan reached 548 modules including the entry package
initializer: 20 missing names, 48 native extensions, 29 built-ins, 3 frozen-only
names, and 61 visible dynamic-import sites. No parse or relative-import errors
occurred. Missing names include optional packages and Windows/Jython modules;
they are not necessarily required for the minimal macOS request. Settings and
URL configuration loaded dynamically still need additional entrypoints.
Top-level statement counts are not a full language-feature inventory.
The Django request smoke test passed; a separate emitted Rust
binary was compiled and its Unicode/braces output compared with CPython.

## Compiler experiments and test coverage

The integration test `tests/django_version.py` compiles the installed Django
4.2.27 source of `get_version`, `get_main_version`, `get_complete_version`, and `get_docs_version`
unchanged and in definition order. The docs helper returns `dev` for prereleases and formats final releases with
`"%d.%d" % version[:2]`. Literal percent formats support `%d`, `%s`, and `%%`.
The main version helper calls the complete version helper, selects two or
three version fields, and joins their string forms. The compiler supports a
literal separator consuming `str(x) for x in iterable` over tuples and strings.
The fixture runs the original initializer prefix in order: import the helper,
assign `VERSION`, then compute `__version__`. The helper module is loaded
while its parent package is still initializing. The function-local import reads the existing
binding when its branch runs. An unconditional local `import module` can now
initialize a linked source module on first use. The test compares results and failure classes with
the installed Django package, and the Linux runtime image runs the success cases.

When `--python` identifies `time` as a built-in, the linker supports
`time.gmtime(integer_timestamp)[index]` and slices with an omitted step.
The native implementation computes the nine UTC fields for years 1 through
9999, including Python's Monday-based weekday and one-based day of year.
Native `struct_time` supports sequence operations, field access and display.
See [Linux calendar support](linux-calendar.md) and [duration, formatting, and text support](linux-formatting.md) for the tested scope. The [fixed-offset datetime batch](linux-timezone.md) covers native timezone formatting, ISO time parsing and its import probe. The [Django exception test](../tests/django_exceptions.py)
compiles 50 unchanged direct subclasses of `Exception` from Django 4.2.27
and checks instance arguments, type names and formatting against Python.
The [500 Django source expressions](django-type-sites.md) exercise native
`isinstance`, `list`, `tuple` and `bool` on representative values. The
[differential test](../tests/django_type_sites.py) also compiles the complete
`django.contrib.admin.utils.flatten` and `django.test.testcases.to_list` functions.
The [next 500 Django source expressions](django-collection-sites.md) cover
sets, frozen sets, dictionary lookups and f-strings. The [collection test](../tests/django_collection_sites.py)
also compiles the complete Django test runner helper `_class_shuffle_key`.
The [500 mapping and loop sites](django-mapping-sites.md) cover dictionary views,
mutations and tuple unpacking, including loops over `enumerate` and `zip`.
The [mapping test](../tests/django_mapping_sites.py) compares results and mutated
operands with CPython and runs the complete admin helper `flatten_fieldsets()`.
Dictionary writes currently accept string keys.
The [500 constructor assignments](django-constructor-sites.md) exercise positional
construction of plain classes and instance field storage. The [constructor test](../tests/django_constructor_sites.py)
also runs the complete Django definitions of `Origin` (Jinja2 backend), `Options`
(database cache), `AttributeSetter`, and `ModelFormOptions`.
The Linux linker resolves the guarded re-export of `abc.get_cache_token` using
build-time metadata about the target's built-in `_abc` module. Calls to that
native function still require implementation.

The [500 Django method definitions](django-method-sites.md) cover 404 instance
methods, 80 read-only properties, 12 class methods, and 4 static methods across
139 Django 4.2.27 files. The [method tests](../tests/django_method_sites.py) run
the unchanged methods in plain fixture classes and compare return values and
instance fields with CPython. They also exercise Django’s complete
`IntConverter` and `StringConverter` URL converter classes and the stdlib
`Counter.elements()` implementation. The latter uses native single-pass
`itertools.chain.from_iterable`, `starmap` with `repeat`, and dictionary items.
Linux and macOS also support native `time.time()` and 64-bit `time.localtime()`.

The [500 superclass calls](django-super-sites.md) exercise positional
`super()` dispatch under single inheritance across 143 Django files. The
[differential tests](../tests/django_super_sites.py) run each original call on
two receiver types with fixture parents. They also compile the complete
`StringConverter`, `SlugConverter`, and `PathConverter` definitions and all nine
classes in the Django database exception hierarchy rooted at `django.db.utils.Error`.

The [5,000 Django calls, signatures and attribute reads](django-call-sites.md)
cover 513 files in Django 4.2.27. They include 2,492 calls with keywords or
argument unpacking, 965 function signatures and 1,543 attribute reads. The
[differential tests](../tests/django_call_sites.py) supply the surrounding values
and compare each site with CPython on two inputs. Separate integration cases
run Django's original `View.setup()`, `View.dispatch()` and six `RedirectView`
forwarding methods with fixture handlers. They also run `_get_queryset()` and
the successful `get_list_or_404()` path with a fixture queryset.

Run this batch with `make debug` followed by
`.venv/bin/python tests/django_call_sites.py` in the pinned Django environment.
Pass `--baseline /path/to/previous/transpiler` to check that the previous
compiler rejects every isolated site before comparing the new binaries with CPython.

The [next 5,000 cases](django-definition-sites.md) cover 551 Django
source files. The previous compiler rejected 952 class-body assignments during
translation. The other 4,048 cases failed at runtime when Django's original
`contrib.admindocs.utils.get_view_name()` inspected a compiled callable.
The [definition tests](../tests/django_definition_sites.py) preserve each
callback's module, owning class, signature and raw docstring. They compare the
native metadata with CPython code objects from the unmodified Django files,
use fixture bodies for introspection and execute 11 original simple return bodies. The
suite also compiles the complete Oracle `BulkInsertMapper` class and Django's
`XViewMiddleware` with fixture settings, requests and responses. It compares
the resulting field mappings and `X-View` headers with CPython.

Run `.venv/bin/python tests/django_definition_sites.py` after `make debug`.
The optional `--baseline` argument takes the path to the compiler from before
this batch and checks the original translation or lookup failure for every case.

The [5,000 parameter declarations](django-parameter-sites.md) cover 2,320
callables in 240 Django files. The [inspection tests](../tests/django_parameter_sites.py)
compile the original `django/utils/inspect.py` with native support for inspection
of compiled functions and bound methods. They compare its results with CPython
using code objects from the original Django definitions and the original scalar
defaults. The [routing integration test](../tests/fixtures/django_inspect_routes.py)
compiles the entire `django/urls/converters.py`, checks all five built-in converters,
then registers a replacement and checks cache invalidation. Both Django module
files are copied unchanged into isolated packages for these tests. Python supplies
the build metadata and reference output. Linux replays the binaries in Debian
without Python.

Run `.venv/bin/python tests/django_parameter_sites.py` after `make debug`.
Passing `--baseline /path/to/previous/transpiler` reproduces the shared
translation failure once for each batch of signatures.

The [5,000 template token positions](django-template-sites.md) come from
Django's shipped templates. The [lexer test](../tests/django_template_sites.py)
transpiles the complete original `Lexer`, `DebugLexer` and `TokenType` definitions
with the original token constructor and representation. It compares both lexers
against the installed Django package on all 5,318 tokens in 121 complete files.
Checks include Unicode source spans, starting line, text, type, adjacent tags
and named verbatim blocks. The extracted source isolates package initialization
and leaves tag parsing, including `Token.split_contents()`, outside this test.

The generated executable reads a UTF-8 template from standard input. Its lexer uses native regex alternation, capture groups and lazy repetition.
The compiler emits native Rust for integer-valued enum members and for the
generators that track token boundaries in the debug lexer.
The [runtime checks](../tests/fixtures/template_runtime_checks.py) exercise regex
priority, generator suspension, enum aliases and custom codec search functions.
Run `tests/django_template_sites.py` with the pinned Django interpreter after
`make debug`. Its `--baseline` option reproduces the previous link failure and
`--save DIR` retains the binaries, inputs and CPython output for replay.

The standard-library `keyword.py` compiles, including its bound
`frozenset.__contains__` callables. The Linux linker now recognizes exception
handler locals in `codecs` and skips its script-only demo when imported.
Native strict UTF-8 decoding preserves the offending bytes, offsets and reason
across compiled calls for a single-assignment `try` with a
`UnicodeDecodeError` handler. Linked source modules expose their build-time file and package metadata. The
linker resolves the guarded `_codecs` exports and unaliased dotted imports.
Custom compiled codec search functions support registration, lookup, caching,
and removal. Standard-library CodecInfo lookup and dynamic codec module imports
still require implementation. The full Linux import passes the private marker
in `_collections_abc.MutableMapping.pop` and links the `functools.wraps` decorator in `locale.py`. The Linux import now
links the warning formatter's guarded imports of `linecache` and `tracemalloc`.
It links the conditional import of `re` and gets past `re.compile(message, re.I)`
in `warnings.filterwarnings()`. The Linux linker also passes `sys._getframe()`, `sys.__dict__`,
`linecache.getlines()`, `traceback.format_list()`, `sys.warnoptions`, and
the module-level `str` function in `locale`. The compiler uses the target’s builtin export names to distinguish a missing
`_locale._getdefaultlocale` from a present native function. The guarded lookup
raises `AttributeError` on Linux. The import now reaches `os`, resolves
`sys.builtin_module_names` and the `module.__all__` read. It now passes the
conditional `del posix`, `sys.modules["os.path"]` assignment, POSIX path
imports, `path.exists`, explicit `sys.audit` calls, and the target filesystem
codec accessors. The full import now links the `_io` primitives used by
`os.fdopen()` and the call to `path_type.__fspath__(path)` in `os`. It also
resolves the partially initialized `datetime` module in `calendar`,
`sys.getdefaultencoding()`, and the target's `_locale` star import used to
export `locale.LC_TIME`. It recognizes the missing-name guards for
`strxfrm` and `strcoll` and preserves the old callable when `localeconv` is
redefined. The compiler also builds the target's `sys.implementation` namespace
and resolves `type(sys.implementation)` in `types.py`. The Linux linker
passes `types._cell_factory()`, traceback and frame discovery, deletion of
temporary imports, `types.resolve_bases()`, `types.prepare_class()`, and
function code lookup. The Linux linker now resolves the builtin `_weakref`
exports, explicit in-place method calls in `_weakrefset`, and the counter,
exit-hook registration and receiver selection in `weakref.finalize`.
The import now passes `gc.isenabled()`, the conditional GC disable/enable,
references to `finalize` inside its methods, and the exception hook in
`weakref.finalize._exitfunc()`. It links the callables and union arguments
in `copyreg.pickle_union()` and passes `object.__new__` in
`copyreg._reconstructor()`. The linker now passes the type flag and state lookups in
`copyreg._reduce_ex()`, the four builtin copy registrations and optional
`PyStringMap` path in `copy.py`, and the state setter in `copy._reconstruct()`.
The full Linux linker now also passes both `sys.exit(1)` calls in
`calendar.main()`, its three saved output writers, and the late
`from datetime import timezone` in `_strptime`. The linker also resolves the builtin
`_thread.allocate_lock`. The linker now resolves the timezone reads in `_strptime`, the
`errno` import in `subprocess`, and both `_signal` imports in `signal`. The
linker now passes the three signal enum conversions and the clock and iterator
imports in `threading`, both execution hook setters and the `_thread.stack_size` import.
The Linux linker also passes `os.register_at_fork` at Debian’s
`threading.py:1661` and links the `collections` uses of `sys.intern`,
`__missing__`, `dict.fromkeys`, and `str.maketrans`. The linker now also resolves
`deque` and the class-level exit and enter methods in `contextlib`. The Linux linker also resolves
`selectors.PollSelector` at `subprocess.py:243` and links the POSIX `subprocess` module. The linker follows the
local deprecation-warning import in Django’s `utils/functional.py` into
`asgiref.sync` and the Linux `asyncio` dependency graph.
Multiple inheritance and metaclass dispatch remain outside the tested superclass
support.

The [catalog acceptance test](../tests/django_catalog_sites.py) compiles Django's
original `TranslationCatalog.get()` and compares formatted singular messages
in the installed package with Django on CPython. The native executable reads
revision-zero UTF-8 GNU catalogs directly. Its [Python entry point](../tests/fixtures/django_catalog.py)
reads and validates the binary tables, constructs a single catalog for the
lookup method, and formats its result. This covers lookup and interpolation in
isolation. Catalog discovery, language activation and plural selection remain
open. The [numbered inventory](django-catalog-sites.md) identifies each
message by catalog path, byte offset and source message ID.

For example, on Linux ARM64 with the pinned Django package's French catalog:

```sh
out/linux/django-catalog limit_value=i:7 -- 'Ensure this value is less than or equal to %(limit_value)s.' < django/conf/locale/fr/LC_MESSAGES/django.mo
```

The same suite runs the target Python's original `MutableMapping.pop()` and
its private marker on a compiled mapping subclass. It checks missing and
present keys, an explicit default, a bare re-raise, and default identity after
reassignment of the class attribute. Use `tests/django_catalog_sites.py --save DIR`
to keep the Linux binaries, input catalogs, and CPython output for replay.

The [catalog view test](../tests/django_view_catalog_sites.py) compiles Django's
`JavaScriptCatalog.get_catalog()`, `get_plural()` and both plural-header
properties, together with six original `TranslationCatalog` mapping methods.
The executable reads UTF-8 revision-zero GNU catalogs, preserves the source
view's precedence across fallback files, and emits the catalog and plural
expression as JSON. Run it on Linux ARM64 with the primary file first:

```sh
out/linux/django-view-catalog primary.mo fallback.mo > catalog.json
```

With no arguments it reads the primary catalog from standard input. The
[15,000 numbered records](django-view-catalog-sites.md) exclude every
message eligible for the earlier singular formatting test. Complete JSON
output from all 1,211 shipped catalogs is compared byte for byte against the
installed Django view methods. Plural expressions are exported for consumers.
HTTP dispatch, language activation, and Django's JavaScript template rendering
remain separate integration steps.

The linker compiles the target standard library's `functools.update_wrapper`
and `wraps` function bodies with native partial application. The regression
suite checks module-level decorators, mutable metadata, wrapper chains, and
separate standard output and standard error.

The [source diagnostics test](../tests/django_diagnostic_sites.py) compiles the
target Python's `warnings._formatwarnmsg_impl` and `WarningMessage.__init__`,
and Django's original `ExceptionReporter._get_source` and
`_get_lines_from_file`. For each of [15,000 source locations](django-diagnostic-sites.md)
it compares the complete formatted warning, the zero-based context start, and
the lines before, at, and after the selected statement with CPython. The
manifest includes one location per source line and excludes lines already in
earlier numbered Python inventories. The executable reads tab-separated file
name, one-based line number, and message from standard input and emits one
JSON array per line. For example, from the installed Django package's parent
directory, set `binary` to the path of `out/linux/django-source-diagnostics` and run

```sh
printf 'django/__init__.py\t8\tresource warning\n' | "$binary"
```

The native allocation recorder supports `start`, `stop`, `is_tracing`,
`get_traceback_limit`, `get_object_traceback`, and `clear_traces`.
It records original Python source locations for `object()` and instances
of compiled user classes when the target Python exposes their allocations.
The Linux 3.11 target exposes allocation frames for `object()` and returns
`None` for ordinary managed-dictionary instances. Tracing starts disabled. Heap statistics, snapshots
and allocation tracking for other value types remain open. File-backed
`linecache.getline` supports UTF-8, ASCII and Latin-1 source, coding cookies,
universal newlines, and explicit cache clearing. Django's reporter also accepts
a source loader through its original loader branch. Building with
`Dockerfile.linux` replays the source diagnostics in the Python-free runtime
stage using copies of the original inputs.

To test the full installed package, run `make django-import PYTHON=/path/to/venv/bin/python`.
This uses `examples/django_import/main.py` and the installed package directly.
On success the target compiles the generated Rust and compares stdout with Django.
On a blocked translation, inspect `compilation_errors` in `out/django-import/report.json`
for the import chain. This acceptance target is separate from the version fixture.

To build a standalone executable that prints Django's release version, use the
Python environment containing the pinned Django dependency for the export:

```sh
.venv/bin/python examples/django_version/export.py out/version-src
make example EXAMPLE=out/version-src/main.py OUT=out/release-version
```

The exporter calls Django's real `get_git_changeset()` once and embeds its
result. An alpha-zero build includes a `.devYYYYMMDDHHMMSS` suffix when the
lookup returns a timestamp. Rebuild to pick up a different source revision.
This fixture includes four original version functions and the version tuple.
The Git subprocess, datetime conversion and cache decorator run in build-time Python.

The compiler now handles the pinned Django `VERSION` tuple, integer indexing,
slices with an omitted step, and lexicographic tuple comparisons. See
`examples/pure/version_tuple.py`. The bootstrap can read native `sys.version_info`
and `sys.byteorder` from the selected target's build metadata. General module
initialization and additional standard-library interfaces are still in progress.

1. Add symbol analysis for attributes and dynamic imports; distinguish active
   platform dependencies from conditional/optional branches. Scan settings and
   URL configuration as additional entrypoints.
2. Extend the scalar-value IR and explicit semantics toward Python objects,
   arbitrary integers, identity, aliasing and exceptions.
3. Extend global lookup toward writes from functions and conditional imports with
   differential tests before classes, descriptors and metaclasses. General Django
   initialization will additionally need dynamic objects and native stdlib support;
   compiling imports alone is not enough.
4. Work toward Django initialization, routing, and the HTTP response. Do not
   hardcode this fixture into a Rust web server and call that transpilation.
5. Measure correctness and performance separately. Native output alone does not
   establish faster execution.
6. Validate emitted binaries on Linux without Python, and establish a reproducible
   Linux build/test environment before treating macOS results as release evidence.

### Native closures and lazy method proxies

The [closure suite](../tests/django_proxy_closures.py) compiles the original
standard-library `types._cell_factory()` and Django 4.2.27's
`django.utils.functional.new_method_proxy()` in isolation. A nested function
executes compiled Rust and retains its free variables in shared cells.
Sibling closures see the same nonlocal writes. Separate factory calls create
independent cells. Controls cover capture through an intermediate function,
definition-time defaults, empty cells, and exception traceback lines.

The [numbered results](django-proxy-closures.tsv.gz) cover 1,000 paths
sampled from the installed Django package, the 50 most frequent directory
names used as substring queries, and both lazy and initialized receivers.
Each case calls Django's proxy twice and checks both results and the setup
count against CPython. The input to the Linux ARM64 executable is one tab-separated
path, substring and initial state per line.

```sh
printf 'core/handlers/wsgi.py\thandlers\tlazy\n' | out/linux/django-proxy-closures
# (True, True, 1)
```

Nested generators and decorated nested declarations still require compiler
support. The generated report `out/linux-django-import/report.json`
records the first outstanding linker diagnostic for the whole Django entry point.

### Weak references and Django signal receivers

The [signal cleanup test](../tests/django_signal_weakrefs.py) compiles Django
4.2.27's original `Signal._clear_dead_receivers()` in isolation. Its
`ReferenceType` binding comes from the same builtin `_weakref` that the
Python standard library re-exports. CPython runs the installed Django method.

The [300,000 numbered results](django-signal-weakrefs.tsv.gz) cover
150,000 distinct twelve-entry receiver lists, each with the cleanup flag
set and cleared. Each result records the surviving positions in order and
the final flag. The Linux ARM64 executable accepts a flag and a receiver
list separated by a tab. Use `s` for a strong reference, `w` for a live
weak reference and `d` for a dead one.

```sh
printf '1\tswds\n0\tswds\n' | out/linux/django-signal-weakrefs
# ([0, 1, 3], False)
# ([0, 1, 2, 3], False)
```

The native runtime supports weak references to ordinary compiled instances
and nested functions. Controls check reference reuse, callback ordering,
weak-set removal when the last owner goes away, and the original
`finalize._select_for_exit()` on a registry containing tied priorities.
Weak proxies and weak references to bound methods remain open.

### Collecting cycles of signal receivers

The native collector tracks ordinary instances and follows direct instance
attributes. It reclaims unreachable cycles and preserves objects reachable
from a live owner, including a retained instance namespace. References from
containers, closures and tracebacks count as external roots. Cycles passing
through those representations can remain allocated. `gc.disable()` suspends
automatic collection. Explicit generation 0, 1 and 2 collections still run.
Automatic scheduling uses allocations of tracked native instances.

The [receiver cycle test](../tests/django_receiver_cycles.py) runs Django 4.2.27's
`Signal._remove_receiver()` and `Signal._clear_dead_receivers()` against the
installed Django implementation on CPython. Each row specifies the outgoing
edges of five receivers (`-` or a zero-based receiver index), the five external
root bits, and whether to explicitly collect before checking the signal. The
[numbered results](django-receiver-cycles.tsv.gz) cover 150,000 distinct
graphs and root configurations, each exercised both ways. Each result includes
the surviving indices and the cleanup flag before and after the Django method.

```sh
printf '10---\t00000\t0\n10---\t00000\t1\n' | out/linux/django-receiver-cycles
# ([0, 1], True, False)
# ([], True, False)
```

Separate controls compile the target standard library's original finalizer
selection and exit methods, pickle union reducer, and object reconstructor.
The shutdown fixture supplies a registry of callable tasks, including one
that raises. It verifies callback order, traceback output, and the GC state
after shutdown.

### Command exits and management output

On the Debian CPython 3.11 import graph, this batch clears seven source sites.

1. `calendar.py:724` links the fallback `sys.exit(1)` after the locale/encoding parser error.
2. `calendar.py:737` binds `sys.stdout.buffer.write` for HTML output.
3. `calendar.py:744` links the fallback `sys.exit(1)` after the HTML argument-count error.
4. `calendar.py:760` binds `sys.stdout.write` for text output.
5. `calendar.py:763` binds the binary writer for explicitly encoded output.
6. `_strptime.py:21` imports the later-declared `datetime.timezone` class. The compiler reserves its name and reads the class at import execution time. An eager circular import before the class statement still raises `ImportError`.
7. `_strptime.py:22` imports `_thread.allocate_lock`. The native lock supports blocking, nonblocking and timed acquisition, release, and the unnamed `with lock:` form used by the cache. A condition variable wakes blocked acquirers on release. Lock argument conversion follows the target CPython version.

The [differential test](../tests/django_command_output.py) compiles the installed
Django 4.2.27 `OutputWrapper.write` and initializer. Each row specifies a message
drawn from Django translations or the empty string, an existing suffix, the
wrapper's default ending, a per-call override, a style and a destination. The
200 messages × 5 suffixes × 5 defaults × 5 overrides × 3 styles × 4 stream
routes give [300,000 numbered outputs](django-command-output.tsv.gz).
The routes are stdout or stderr in text or binary mode. The binary routes
encode the formatted message as UTF-8. The oracle uses the installed Django
wrapper. Each write checks the returned character or byte count, including
the terminating NUL that separates records during replay.

With the standard parser, `ArgumentParser.error()` exits with status 2 before
either fallback call runs. The [process controls](../tests/fixtures/command_exit_controls.py) compare both
streams and the exit status in 16 separate invocations. They cover Django
`CommandParser.error` in CLI and library modes, catch and re-raise behavior,
changing `SystemExit.code`, tuple arguments, integer overflow, lock release
during exception unwinding, `finally` and registered shutdown callbacks. The parser fixture uses a fixed
usage string and the target's original argparse error and exit methods.
The output matrix uses one stream mode per process. It tests UTF-8 and does
not exercise interleaving buffered text and raw bytes on the same descriptor.
Starting Python threads and returning or yielding across an unnamed lock
context remain outside this implementation.

### Django middleware, context variables, and template filters

The full Debian import reaches `asyncio.format_helpers._get_function_source`.
Four sequential diagnostics cleared on the path through `asyncio.coroutines`,
`asyncio.events` and `asyncio.format_helpers`.

1. `inspect.iscoroutinefunction` reads native function flags, including bound
   methods and partials. Calling a compiled async function creates a deferred
   coroutine. The current implementation runs native await chains that complete
   immediately. Event-loop suspension, cancellation, and async generators need
   further work. The [middleware comparison](../tests/django_coroutine_handlers.py)
   compiles Django's `MiddlewareMixin._async_check` and compares both the
   middleware marker and the handler result against the installed mixin.
2. The native `_contextvars` adapter implements context snapshots, scoped
   invocation, token reset, and mapping reads. The
   [locale comparison](../tests/django_context_locales.py) runs Django's
   `to_language` and asgiref's `_restore_context` with copied and empty contexts.
   The native fixture compiles asgiref's storage and restore functions with their
   type annotations removed and binds `threading.get_ident` to its underlying
   `_thread` function. The comparison runs on one OS thread.
3. `inspect.unwrap` follows wrapper identities, applies an optional stop
   callback, and detects cycles. Its class behavior and recursion limit come
   from the target Python.
4. `inspect.isfunction` distinguishes compiled functions from bound methods
   and partials. The [filter comparison](../tests/django_filter_wrappers.py)
   compiles the installed `Library.filter` registration code. It checks which
   filter received each flag and the output of the registered callable.

Each comparison covers 300,000 cases and supports `--save DIR` for native
Linux replay.

### Stack extraction and concurrent future completion

Two subsequent Linux import diagnostics cleared in asyncio.

1. `traceback.StackSummary.extract` now consumes a frame iterator with
   CPython's positive and negative limit behavior, captures requested locals
   as strings, and supports deferred line reads. The [stack comparison](../tests/django_stack_summaries.py)
   compiles the target asyncio `format_helpers.extract_stack` and checks
   300,000 stack summaries. It also runs Django's settings deprecation check
   with internal and external callers, a test package root, and a warning receiver.
2. An argument named `concurrent` in `_set_concurrent_future_state` now
   shadows the imported module during linking. The [future comparison](../tests/django_future_transfer.py)
   compiles asyncio's state transfer and exception conversion functions and checks
   300,000 cases against CPython. Recording objects capture cancellation,
   start, result, and exception delivery in order.

The [asyncio Future comparisons](../tests/django_asyncio_futures.py) cover
300,000 cases of callback registration, scheduling, cancellation and completion,
plus 300,000 cases of state transfer through asyncio's Python helpers. The
compiled accelerator supports awaiting a completed Future. The linker preserves
the original Python class when asyncio saves it and rebinds its public name.

The [TLS callback comparison](../tests/django_tls_messages.py) compiles the target
stdlib's four integer enums and the classification function used by
`SSLContext._msg_callback`. It checks 300,000 protocol, record and message
combinations against CPython, including unknown numeric values. The linker
initializes `ssl` inside the source `try` block and reads immutable `_ssl`
constants from the target at build time. Six further stdlib enum declarations
select members from the target OpenSSL module with `_convert_`.

The [TLS buffer suite](../tests/django_tls_buffers.py) checks 300,000 calls
through asyncio's outgoing-buffer logic. Its controls compare the six pinned
SSL context configurations, object identifiers, and random APIs with CPython.
The [TLS record suite](../tests/django_tls_records.py) checks local TLS 1.3
handshakes, certificate trust, hostname validation, session properties, and
300,000 encrypted record transfers. It generates a private test certificate
and uses memory BIOs for both ends. The Linux executables link OpenSSL 3
statically. On macOS, pass `-L native=/path/to/openssl/lib` to rustc.
File-backed certificate loading and memory BIO connections work within this
subset. Socket transport, encrypted key passwords and inline CA data remain open.

The [base64 stream suite](../tests/django_base64_streams.py) compiles the target
stdlib's stream decoder and compares permissive and strict decoding across
300,000 cases. It also checks binary concatenation and grouped hexadecimal
output. The decoder probes the build target for the strict excess-padding
rule, which differs between the pinned Debian interpreter and macOS.
It also compares signed and unsigned byte conversions beyond 64 bits.

The [raster comparison](../tests/django_raster_structs.py) compiles Django’s
PostGIS packing and unpacking functions and exercises 300,000 raster field,
header and network word cases. It uses real `struct.Struct` instances,
including bound pack and unpack methods. The full Debian traversals pass
Base85’s struct construction, OpenSSL default trust paths, and the
`os.path.isfile` check.

The [Linux import diagnostic list](django-linux-import-diagnostics.md) tracks each cleared failure since `selectors.PollSelector`.

The [SSL options suite](../tests/django_tls_options.py) compiles the installed
`SSLContext.options` getter and setter with explicit two-argument `super`
and descriptor calls. It compares 300,000 masks against CPython and checks
that saving the original read-only property preserves its behavior after
the class defines a setter.

The [certificate time suite](../tests/django_certificate_times.py) compiles the target
stdlib's `ssl.cert_time_to_seconds` and `calendar.timegm` bodies. It compares
300,000 certificate dates and nine edge cases. Native `strptime` supports the
C-locale civil date directives used here. The [template block suite](../tests/django_block_contexts.py)
compiles Django's `BlockContext` queue methods and exercises `defaultdict(list)`
across 300,000 cases. The [typing alias suite](../tests/typing_aliases.py) checks
300,000 concrete parameterized types, their origins, arguments, unpacked forms
and slotted forward labels. It also checks the native regex pattern and match
types. The [task stack suite](../tests/asyncio_task_stacks.py) compiles asyncio's
original task stack printer. It exercises source cache invalidation, repeated
frames, ordinary exception messages, and output redirected to a text stream.
The [task scheduling suite](../tests/asyncio_task_scheduling.py) compares 300,000
native task lifecycles with CPython, including suspension on a pending future,
cancellation and context isolation. The [address ordering suite](../tests/asyncio_address_order.py)
compares 300,000 inputs to asyncio’s original address interleaver. The
[event loop hook suite](../tests/asyncio_generator_hooks.py) covers 300,000 installations,
partial updates and restorations of async generator hooks. The [lazy export comparison](../tests/asyncio_lazy_executors.py) exercises the
installed executor export hook with two small provider modules. The
[regex replacement](../tests/fnmatch_replacements.py), [bzip2 stream](../tests/bzip2_streams.py)
and [buffered I/O](../tests/buffered_binary_reads.py) suites exercise the compression
dependencies reached through that hook. The [LZMA filter comparison](../tests/lzma_filter_properties.py) checks encoded properties
and integrity checks. The [stream comparison](../tests/lzma_streams.py) covers XZ,
LZMA-alone and raw streams, including partial output and trailing bytes. Both
Debian entry points pass tar header checksums and now reach multiprocessing.
The [Linux import diagnostics](django-linux-import-diagnostics.md) track
the entry points and their focused native regression suites.

### Django model order accessors

The pinned full import passes the `functools.partialmethod` check in asyncio.
Native descriptors bind inherited methods and support Django's dynamic
installation of model methods with `setattr`. The [order accessor
comparison](../tests/django_order_accessors.py) compiles the installed bodies of
`make_foreign_order_accessors`, `method_set_order`, and `method_get_order`.
It compares 300,000 parent-key and binding combinations with installed Django
using an in-memory manager. It exercises positional and keyword forwarding,
the order of primary keys passed to bulk updates, and class versus instance
access. Both Linux entry points next reach `traceback.StackSummary.extract`
in `asyncio/format_helpers.py`.

### Django header generators and the socket import

The Debian import now passes the saved iterator method in `heapq.merge` and
the `_socket` imports in `socket.py`. A saved `__next__` shares its cursor
with the original iterator. The generator compiler can resume a `while`
loop after a yield, including loops nested inside that body. The
[header comparison](../tests/django_header_iterator.py) compiles Django's
`_parseparam` and checks 300,000 MIME headers against the installed package.

The socket adapter discovers constants and public names from the build
target. Native `inet_pton` and `inet_ntop` call the target libc. The
[IP comparison](../tests/django_ip_hosts.py) checks 300,000 IPv4 and IPv6
inputs and host patterns using Django's `is_same_domain`.
Other C socket operations still require native implementations.

The linker expands the four constant conversions at the start of
`socket.py` from their predicates and the imported target integers. It
preserves aliases and orders members by value and name. The
[enum comparison](../tests/django_socket_enums.py) applies the installed
`_intenum_converter` to 75,000 integers for each of the four classes.
Integer flag declarations currently support unsigned 64-bit member values
and the default boundary behavior. Debian CPython 3.11 and macOS CPython
3.12 differ in how they name a combination containing a composite alias.
The compiler probes that behavior at build time.

The same import also replaces two names introduced by a star import,
`socket` with a subclass and `getaddrinfo` with a wrapper. Global lookups
observe the old binding until the replacement definition executes. The
[linker regression](../tests/linker_smoke.py) exercises both transitions.

### Django error subjects and traceback output

On Debian, the linker reaches both `traceback.print_exception` and
`traceback.print_stack` in `logging.Handler.handleError` (lines 1032 and
1041). Compiled code can print ordinary exception messages and file/line
frames to a supplied stream, including signed frame limits. The controls
compare output from real calls with CPython. Exception groups, chained
traceback rendering and expression-column highlights remain open.

The next logging diagnostic required a native `io.StringIO`. Its cursor counts
Unicode characters, supports overwrite and sparse writes, and applies the
selected newline convention. The [email subject suite](../tests/django_error_subjects.py)
compiles the standard library's actual `Formatter.formatException`, including
its internal `StringIO`, and Django's `AdminEmailHandler.format_subject`.
The matrix combines 200 messages, five suffixes, five prefixes, four exception
types, five newline settings, and three cursor positions. Separate controls
exercise a live traceback, stack extraction and closing a context-managed stream.

In `concurrent/futures/_base.py:258`, `f._condition` now resolves to the
loop variable bound inside the `finally` suite. Functions include cleanup
assignments in their lexical locals. The pinned import subsequently reaches
the bound iterator method in `heapq.merge`.

### Django server log formats

The full Linux import follows `asgiref.sync` through `asyncio` into
`logging` and `string`. It resolves the builtin `_string` module and
the unbound `str.capitalize` descriptor passed to `map` in `string.capwords`.
The latter uses the existing ASCII capitalization implementation.

The [server log test](../tests/django_log_fields.py) compiles the installed
`string.Formatter.parse` and Django's `ServerFormatter.uses_server_time`.
The Rust implementation of `_string.formatter_parser` and
`formatter_field_name_split` returns single-pass iterators. The suite checks
the time-field decision, literal chunks, field conversions, nested width
specifiers, attribute names and numeric or text indices. Each of the 300,000
inputs uses a distinct combination of event prefix, field name, specifier and
conversion. Malformed format and field-name controls check when the iterators
raise and what subsequent reads return.

### Lazy text and total ordering

Django’s `utils/functional.py:5` imports `functools.total_ordering`. The
compiler translates the decorator, its conversion table and its twelve helper
functions from the target standard library. Rich comparisons on instances
dispatch to the defined method, try the reflected method on `NotImplemented`,
and give a strict subclass on the right its usual precedence.

The [lazy text comparison](../tests/django_lazy_ordering.py) compiles the
original Django proxy’s equality and less-than methods. The fixture stores
a string for the cast operation. CPython uses Django's complete `lazy(str, str)`
factory. Each of 50,000 operand pairs is compared using all six operations,
including both proxy-to-proxy and mixed proxy/string operands.

At `utils/functional.py:27`, the local import of `RemovedInDjango50Warning`
now asks the linker for `django.utils.deprecation` even on first use. The
generated import statement initializes the dependency when execution reaches
that statement. The full module in turn imports `asgiref.sync`.

### Django command output through a native text wrapper

After the selector changes, five further Linux import diagnostics cleared in
Debian's `subprocess.py`.

1. Line 1010 constructs an `io.TextIOWrapper` over a native binary file.
2. Line 1654 uses integer `fcntl.fcntl` to set pipe size on supporting kernels.
3. Line 1687 reads the original standard output descriptor through `sys.__stdout__.fileno()`.
4. Line 1887 looks up the child exception by name in the `builtins` module.
5. Line 1991 calls `time.sleep` during timed waits.

The [output comparison](../tests/django_text_output.py) compiles Django's installed
`OutputWrapper.__init__` and `write`. The oracle uses the full Django class.
Each case compares the binary file position before and after a flush, and the
exact bytes written, across 200 messages, five suffixes, five endings, three
styles, five newline settings and four buffering configurations. All 300,000
cases use UTF-8 with strict error handling. The native text constructor accepts
the compiler's file-backed binary streams. Linux and macOS use their own
descriptor constants and system calls. The Linux build saves the oracle's
outputs and replays the generated executable in a Python-free image.

### Linux selectors and Django request-body reads

Six full-import diagnostics cleared in this batch on Debian Python 3.11.

1. `subprocess.py:243` resolves the installed `selectors.PollSelector` class. The linker follows the missing-`msvcrt` probe to the POSIX imports and selects conditional class definitions using the target’s `select` exports.
2. `collections/abc.py:1` imports the names in the installed `_collections_abc.__all__`.
3. `selectors.py:412` resolves `math.ceil` for the conversion from seconds to milliseconds in the poll loop.
4. `subprocess.py:294` reads `sys.flags.optimize` from the target interpreter’s startup flags. The generated record supports named and positional reads.
5. `subprocess.py:900` lies in a Windows-only branch of `Popen.__init__`. The verified platform choice also applies inside methods.
6. `subprocess.py:942` resolves `grp.getgrnam`. Native user and group lookups use the operating system’s account database and return Python-compatible record fields.

The [differential suite](../tests/django_selector_reads.py) passes a ready regular
file and an idle pipe to the native executable. It tests both `select.select`
and the installed `PollSelector.select` method with a small descriptor registry.
Django’s original `LimitedStream` reads the body when the requested events include
read readiness. The reference uses the complete installed selector and Django classes.
The [300,000 results](django-selector-reads.tsv.gz) record the returned mask,
body bytes, consumed count, and file position for both backends across 1,500 offsets,
five stream limits, five read sizes, and four event masks.

### Native deque and Django database query logs

Three successive diagnostics cleared on the full Debian Python 3.11 import.

1. `contextlib.py:6` imports `deque` from `collections`. The linker follows the installed package’s guarded `_collections.deque` re-export and keeps its successful-import branch.
2. `contextlib.py:482` reads `_cb_type.__exit__` in `_BaseExitStack.push()`.
3. `contextlib.py:500` reads `cls.__enter__` in `_BaseExitStack.enter_context()`. Compiled code can retrieve either inherited method from the class and pass the instance explicitly.

A standalone Debian script importing the complete `collections` package gets
through source linking. Rust generation still stops in `abc.py` on assignments
and class definitions. The focused executable isolates the installed deque
re-export and the source methods under test.

The generated deque uses Rust’s `VecDeque`. A bounded deque evicts from the
opposite end on insertion. A zero-capacity constructor consumes the supplied
iterator. The controls compile Debian’s original exit-stack initializer and
callback registration method, then call the queued callbacks in reverse order.

The [query log test](../tests/django_query_deques.py) compiles the getter from
Django 4.2.27’s `BaseDatabaseWrapper.queries`. Its warning recorder captures
the message passed to `warnings.warn`. The CPython reference invokes the installed
property getter and captures real warnings. All ten operations below occur in
every possible sequence of length five. Replaying those 100,000 sequences with
capacities zero, two, and unlimited gives [300,000 comparisons](django-query-deques.tsv.gz)
of popped entries, log order, and capacity warnings.

The Linux ARM64 executable reads one five-digit sequence per line.
Digits 0–3 append right, append left, extend right, and extend left.
Digits 4–5 pop right and pop left when the log contains entries.
Digits 6–9 rotate right, rotate left, reverse, and clear.

```sh
printf '01245\n' | out/linux/django-query-deques 2
```

### String interning and Django ordered sets

Four successive full Linux import diagnostics cleared in Debian’s
`collections/__init__.py`:

1. Line 377 interns the type name in `namedtuple()`. Generated Rust shares the identity of interned strings and preserves distinct equal strings created at runtime. The field-name path also supports lazy `map(sys.intern, field_names)`.
2. Line 1004 calls `self.__missing__(key)` from `ChainMap.__getitem__()`. Native method dispatch honors an override and propagates a raised `KeyError`.
3. Line 1031 calls `dict.fromkeys(iterable, *args)` in `ChainMap.fromkeys()`. The native dictionary retains the first equal key, preserves insertion order and shares the default value across entries.
4. Line 1517 assigns `str.maketrans` to a class attribute on `UserString`. The native callable accepts a dictionary or two Unicode strings and an optional deletion string. Calling through an instance preserves static method behavior.

The [differential test](../tests/django_ordered_sets.py) compiles five methods
from Django 4.2.27’s installed `OrderedSet` and compares the native output with
the installed class under CPython. Its [300,000 results](django-ordered-sets.tsv.gz)
cover 50,000 distinct key pairs across six edit sequences. Each row records key
order, membership, and identity after constructing or editing a set with equal
but separately allocated strings. The fixture reads the backing dictionary to
observe its key objects. This test exercises the selected methods in isolation.
The full Django import still stops before Rust generation.

To run one case on Linux ARM64:

```sh
printf 'app/models.py\tapp/views.py\n' | out/linux/django-ordered-sets reinsert
```

### POSIX fork callbacks and Django cache versions

The full Debian Python 3.11 import advanced past four successive missing
operations. The linker resolves `os.register_at_fork` in `threading`,
`operator.eq` and `operator.itemgetter` in `collections`, and
`_thread.get_ident` in `reprlib`. It selects the installed standard library’s
POSIX branch, binds public exports from the target builtin, and keeps the
raw environment mapping available when `os.py` wraps it.

In generated programs, a real POSIX fork runs preparation callbacks in
reverse registration order and the appropriate post-fork callbacks in
registration order. Each phase snapshots its callbacks. The process test
checks registration during a callback, callback exceptions, an audit hook
that denies a fork, collection of the child’s exit status, and the
`ChildProcessError` raised by waiting for an already reaped child. Callback
exceptions are reported on stderr. Custom `sys.unraisablehook` dispatch and
forking a multithreaded Python program remain outside the verified scope.
`operator.eq` uses the runtime’s existing equality rules. The item getter
supports one or more keys and calls user-defined `__getitem__`.

The [differential test](../tests/django_fork_cache.py) compiles the installed
Django 4.2.27 implementations of `BaseCache.incr_version()` and
`default_key_func()`. The native fixture stores entries in a dictionary.
The reference runs Django’s installed `LocMemCache` under CPython.
A pre-fork callback prepares a cache entry which each post-fork callback
overwrites with a process-specific value. The [300,000 results](django-fork-cache.tsv.gz)
record the returned version or missing-key error and the values remaining
at both versions. They cover 500 keys, 15 starting-version choices, 10
deltas, present and missing entries, and both processes. The ten input
batches each use one fork. The test includes the zero-delta case where
Django writes and deletes the same key.

The Linux ARM64 probe accepts tab-separated key, starting version (or
`default`), integer delta, and missing flag (`0` or `1`). It prints the
child’s result first, then the parent’s.

```sh
printf 'example\tdefault\t1\t0\n' | out/linux/django-fork-cache
```

### Execution hooks and Django If-Match comparisons

Three successive full-import diagnostics cleared in Debian’s Python 3.11
`threading.py`. Lines 1033 and 1035 install trace and profile callbacks in
`Thread._bootstrap_inner()`. Line 1526 imports `stack_size` from `_thread`.
The native stack-size setter validates requests with pthreads on Linux and
macOS and returns the previous size. Starting Python threads remains open.

The [differential test](../tests/django_trace_hooks.py) compiles the original
Django 4.2.27 `_if_match_passes()` with its source line numbers preserved.
CPython imports the installed helper. The [300,000 results](django-trace-hooks.tsv.gz)
cover 200 target ETags, 250 candidate lists per target and six observer modes.
Each row records the decision and the ordered callback transcript. These
include the wildcard, missing tags, weak tags and strong matches in different
positions. The Python-free Docker stage replays the same inputs.

On ARM64 Linux, the saved probe accepts one tab-separated comparison per
line. The first field is the target ETag. The second field contains the
candidate ETags separated by `|`. For example, this prints a successful
strong match and the events received by both observers.

```sh
printf '"v1"\t"old"|"v1"\n' | out/linux/django-trace-hooks both
```

Focused controls compare exception events and traceback lines, replacement
of a global tracer with a frame-local callback, generator suspension and
resumption, callback failures, audit events and native string method calls.
Profile events for native methods currently cover the lowered string search
and prefix/suffix methods. Opcode events, complete line tracing across loop
backedges and multiline expressions, and profiling every builtin are open.

### Integer enums and Django response bodies

On the full Debian CPython 3.11 import, the successive failures were the
`IntEnum` import in `signal.py:3`, the first `_convert_` call at line 7, the
temporary `_thread` binding in `threading.py:5`, the `monotonic` import at
line 8 and the `islice` import at line 10.

The signal adapter specializes the three integer enum declarations using
the target's builtin constants and the installed `signal.py` predicates.
It orders aliases by value and name and compiles the library's conversion
helpers and `valid_signals()` set comprehension. Installing and dispatching
signal handlers still requires native runtime work.

The [differential test](../tests/django_enum_responses.py) compiles Django
4.2.27’s original `conditional_content_removal()`. The native fixture supplies
a request, a response and an integer enum with the numeric HTTP status codes.
CPython runs the installed helper with `http.HTTPStatus`, `HttpRequest`,
`HttpResponse` and `StreamingHttpResponse`. Each case compares the resulting
bytes or the sequence of streaming chunks and checks that the helper returns
the same response object.

The [300,000 numbered results](django-enum-responses.tsv.gz) cover
60 status codes, five method spellings, two response modes and 500 payloads
per combination. The payloads include the empty body and 499 paths from
the installed Django package. Separate controls exercise Django’s original
`AxisOrder` declaration, signal aliases, iterator consumption and the
monotonic clock’s epoch across processes.

### Local timezone formatting and the subprocess import

Six successive Debian CPython 3.11 diagnostics cleared on the full Django import.

1. `_strptime.py:323` reads the standard and daylight names in `time.tzname`.
2. `_strptime.py:324` checks the integer `time.daylight` flag when validating its cache.
3. `_strptime.py:563` uses `time._STRUCT_TM_ITEMS` to retain the two optional fields of a nine-element `struct_time` sequence.
4. `subprocess.py:44` imports `errno`. The target supplies the numeric constants, aliases and ordered `errorcode` dictionary.
5. `signal.py:1` imports the builtin `_signal`. Integer constants and the membership of `valid_signals()` come from the build target. Each call creates a fresh set.
6. `signal.py:2` imports the builtin’s public names with `*`. Signal handler installation and delivery still require runtime support.

The 64-bit Linux and macOS time adapter samples the two seasons when importing
`time` and when calling `tzset()`. Module attributes then reflect the process
timezone. A previous `from time import tzname` retains its tuple. The
[controls](../tests/fixtures/local_timezone_controls.py) change the timezone in
one process, examine optional struct fields, and compare errno and signal
exports with the selected build interpreter.

The [formatting test](../tests/django_local_timezone.py) compiles Django 4.2.27’s
original `TimeFormat.T`, `O`, and `Z` method bodies. The fixture supplies a
fixed-offset datetime for the instant using the process timezone. The oracle
converts the UTC instant using CPython’s `astimezone()` and constructs the
installed Django formatter. The [numbered results](django-local-timezone.tsv.gz)
span 12 POSIX timezone rules and 25,000 distinct timestamps per rule. They
include seconds on either side of DST transitions and half-hour DST changes.

```sh
printf '1700000000\n' | TZ=EST5EDT,M3.2.0,M11.1.0 out/linux/django-local-timezone
# ('2023-11-14T17:13:20-05:00', 'EST', '-0500', -18000)
```

### Protocol 0 and 1 object reduction

The [reduction test](../tests/django_reduction_state.py) compiles the target
standard library's `copyreg._reduce_ex` and `_reconstructor` with the original
`SimpleTemplateResponse.__getstate__` and `RemoteTestResult.__getstate__`
method bodies. The CPython reference uses the installed Django classes.
For each of 75,000 attribute configurations, it exercises both classes and
both protocols. It checks the returned state, the exception on an unrendered
response, preservation of the input namespace, and allocation through the
returned reconstruction callable. The 300,000 rows include 37,476 expected
unrendered-response errors and 42 empty test-result states.

The [numbered results](django-reduction-state.tsv.gz) record ten field
digits in the order given by `KEYS` in the [fixture](../tests/fixtures/django_reduction_state.py).
Digits 0, 1, 2 and 3 select an absent field, `None`, an empty string and
`"value"`. R selects the template response and T the remote test result.
For example, a test result with no fields yields a two-element reduction with
no state payload.

```sh
printf '0000000000\tT\t1\n' | out/linux/django-reduction-state
# None
```

The full Debian CPython 3.11 import passed eight source locations in this batch.

1. Read `base.__flags__` and test the heap-type bit (`copyreg.py:65`).
2. Bind `self.__getstate__` (`copyreg.py:80`).
3. Register `list.copy` (`copy.py:118`).
4. Register `dict.copy` (`copy.py:119`).
5. Register `set.copy` (`copy.py:120`).
6. Register `bytearray.copy` (`copy.py:121`).
7. Follow the missing optional `org.python.core` import to the `PyStringMap = None` fallback (`copy.py:124`).
8. Call `y.__setstate__(state)` (`copy.py:273`).

Type flags are captured from the compilation target. Ordinary compiled classes
use the target's representative heap-class flags. The tested contract is the
heap-type mask used by `copyreg`. CPython's changing type-cache bits and native
slot layouts are outside this coverage. The reducer accepts the explicit
`raise ... from None` form. Exception chaining metadata is outside the test. The bytearray tests cover construction
from a byte count or iterable, indexed mutation and independent shallow copies.

### WSGI request-body reads

The [descriptor suite](../tests/django_wsgi_reads.py) compiles the target standard
library's `os.fdopen()` and Django 4.2.27's complete `LimitedStream` class
in isolation. The native executable reads from an inherited POSIX descriptor.
The [numbered results](django-wsgi-reads.tsv.gz) record 100,000 requests.
They use 100 source excerpts, ten starting positions per excerpt, ten content
length limits, and ten pairs of `read()` and `readline()` calls. Each row
records both byte strings, the number of bytes Django consumed, and the
underlying stream position. CPython with the pinned Django package provides
the reference results. Separate cases cover physical EOF and descriptor
ownership, closing, seeking, writes, UTF-8 characters and universal newlines.

This Linux ARM64 example uses file descriptor 3 for the body and standard
input for the test instructions.

```sh
printf 'hello\nworld' > /tmp/django-request-body
printf '0\t8\treadline\tdefault\tread\tNone\n' |
    out/linux/django-wsgi-reads 3 3</tmp/django-request-body
# (b'hello\n', b'wo', 8, 8)
```

The native `io` adapter implements `open`, `text_encoding`, and the part
of `IOBase` used by this class. Text streams currently support strict UTF-8,
with universal newlines or an explicit newline of `"\n"`. General codecs,
custom openers, and the wider CPython stream class hierarchy remain open.
The suite's `--save DIR` option retains both executables, the body and the
reference output for Python-free replay with `sh DIR/replay.sh`.

### POSIX path resolution

The [safe path test](../tests/django_safe_paths.py) compiles the original Django
4.2.27 `safe_join()` function and its two exception class declarations in
isolation. The native POSIX path adapter supplies its `os.path` imports. The
[numbered TSV, gzip compressed](django-safe-paths.tsv.gz) contains 100,000
distinct inputs and their exact return values or exception messages. Inputs
combine 200 directory names and 100 filenames from the installed distribution
with five ways to join them under a hypothetical deployment root. Ten more
cases cover root paths, double slashes, empty components and Unicode. The
executable accepts a base and zero or more components separated by tabs.

```sh
printf '/srv/site\tassets\tlogo.svg\n' | out/linux/django-safe-join
```

Compiled programs expose their linked imports in `sys.modules`. They support
explicit audit events and hooks. Coverage of implicit CPython runtime audit
events remains incomplete. The filesystem codec accessors report the
configuration of the Python installation selected at compile time.

### Exception reporter frames

The [frame suite](../tests/django_frame_cases.py) compiles Django 4.2.27’s
`SafeExceptionReporterFilter.get_traceback_frame_variables()` and its helper
methods. It uses the first eight parameter names from each of 50 installed
Django declarations in probe functions, then compares the reporter with Django
on CPython for 250 sensitive-variable selections per probe. The
[numbered results](django-frame-decisions.tsv) record all 100,000 decisions.
The native harness supplies integer locals, a settings object, and the synchronous
Django decorator wrapper with its captured names passed explicitly. The suite
also compares warning attribution at different call depths and checks ignoring,
repeating, and raising warnings against CPython. Linked frame namespaces expose
the supported module bindings. The runtime uses reference counting and does
not collect general cycles involving frames or Python containers.

On Linux ARM64, this command runs the first probe with just its `inline`
argument marked sensitive. The empty third field selects Django’s all-locals
form of the decorator.

```sh
printf '0\tactive\tinline\n' | out/linux/django-frame-filter
```

### Warning filters and language negotiation

The [warning-filter suite](../tests/django_warning_filter_sites.py) compiles the target
Python's `warnings.filterwarnings`, `_add_filter`, and the filter-selection loop
from `warn_explicit`. It compares each decision with an actual call to CPython's
public `warn_explicit`. The [numbered list](django-warning-filter-sites.md)
records 15,000 distinct Django source lines, warning categories, and outcomes.
The harness supplies the warnings and starts each decision with an empty registry.

The [language suite](../tests/django_language_header_cases.py) compiles Django
4.2.27's `parse_accept_lang_header`, its cached helper, its regex declaration,
and its length limit in isolation. It binds Django's lazy regex constructor to
eager native compilation. The [15,000 header cases](django-language-header-cases.md)
cover case normalization, stable ordering at equal quality, wildcards, invalid
qualities, and the 500-character limit. The executable reads one UTF-8 header per line.

```sh
printf 'en;q=0.2, fr;q=0.8\n' | out/linux/django-language-headers
```

Generated programs that import the supported `re` adapter require PCRE2-8
at link time. On Debian the development package is `libpcre2-dev`; on macOS
Homebrew provides `pcre2`. For a nonstandard installation, pass
`-L native=/path/to/lib` to rustc. Linux executables link PCRE2 statically.
The compiler reads the target Python's Unicode case and character-class tables
at build time. Supported operations include string patterns with numeric
flags, captures, alternation and quantifiers, plus match, fullmatch, search,
finditer and split. Inline flag groups, named groups, and general bytes
patterns remain outside this implementation.

Both suites accept `--baseline /path/to/old-transpiler` to verify the earlier
failure and `--save DIR` to retain executables, inputs and reference output.
Run `sh DIR/replay.sh` on the target architecture for a Python-free comparison.
