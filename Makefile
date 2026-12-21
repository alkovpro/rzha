.DEFAULT_GOAL := build

# rustup's standard install works even before the user's shell reloads PATH.
# Export it for Cargo's rustc subprocesses and the Python integration checks too.
CARGO_HOME ?= $(HOME)/.cargo
export PATH := $(CARGO_HOME)/bin:$(PATH)

CARGO ?= $(if $(wildcard $(CARGO_HOME)/bin/cargo),$(CARGO_HOME)/bin/cargo,cargo)
RUSTC ?= $(if $(wildcard $(CARGO_HOME)/bin/rustc),$(CARGO_HOME)/bin/rustc,rustc)
RUSTFMT ?= $(if $(wildcard $(CARGO_HOME)/bin/rustfmt),$(CARGO_HOME)/bin/rustfmt,rustfmt)
PYTHON ?= $(if $(wildcard .venv/bin/python),.venv/bin/python,python3)
EXAMPLE ?= examples/modules/main.py
OUT ?= out/example
CATALOG_CLI_IMAGE ?= rzha-catalog-cli:local
CATALOG_CLI_TOOLCHAIN ?= rust:1.100-bookworm
CATALOG_CLI_PLATFORM ?= linux/arm64
CATALOG_CLI_OUT ?= out/linux-catalog-cli
CATALOG_CLI_BUILD = docker build --platform "$(CATALOG_CLI_PLATFORM)" --build-arg "TOOLCHAIN=$(CATALOG_CLI_TOOLCHAIN)" -f Dockerfile.catalog-cli

.PHONY: help toolchain build build-macos debug test check fmt lint example clean

toolchain:
	@command -v "$(CARGO)" >/dev/null 2>&1 || { printf '%s\n' 'Rust/Cargo is not installed. Install Rust from https://rustup.rs, then run make build again.' >&2; exit 1; }

help:
	@printf '%s\n' \
	  'make build        Build the native release transpiler (default)' \
	  'make build-macos  Build on macOS, using the host architecture' \
	  'make debug        Build the development transpiler' \
	  'make django-application        Build the reachable Django HTTP application for this host' \
	  'make check-django-application  Compare native responses with Django' \
	  'make check-django-postgres     Build and compare the PostgreSQL catalog with Django' \
	  'make check-linux-catalog-cli   Build the Linux validator and replay CPython cases without Python' \
	  'make test         Run Rust unit tests' \
	  'make check        Run unit tests and Python integration checks' \
	  'make fmt          Format Rust source' \
	  'make lint         Check Rust formatting and run Clippy' \
	  'make example      Transpile, compile and run EXAMPLE in OUT' \
	  'make clean        Remove Cargo build output'

build: toolchain
	$(CARGO) build --release --locked

.PHONY: check-linux-catalog-cli
check-linux-catalog-cli:
	$(CATALOG_CLI_BUILD) --target catalog-cli-artifacts --output "type=local,dest=$(CATALOG_CLI_OUT)" .
	$(CATALOG_CLI_BUILD) --target catalog-cli -t "$(CATALOG_CLI_IMAGE)" .
	$(PYTHON) tests/catalog_cli_runtime.py "$(CATALOG_CLI_IMAGE)" "$(CATALOG_CLI_OUT)/cases"

build-macos:
	@test "$$(uname -s)" = Darwin || { printf '%s\n' 'build-macos requires macOS; use make build on other hosts.' >&2; exit 1; }
	$(MAKE) build

debug: toolchain
	$(CARGO) build --locked

test: toolchain
	$(CARGO) test --locked

CHECK_GROUPS := check-core check-views check-catalog check-async check-io check-runtime check-http check-collections
.PHONY: $(CHECK_GROUPS)
check: debug test $(CHECK_GROUPS)

check-core: debug
	$(PYTHON) tests/transpiler_smoke.py
	$(PYTHON) tests/resolver_smoke.py
	$(PYTHON) tests/native_time.py
	$(PYTHON) tests/datetime_calendar.py
	$(PYTHON) tests/datetime_text.py
	$(PYTHON) tests/datetime_zone.py
	$(PYTHON) tests/linker_smoke.py
	$(PYTHON) tests/django_smoke.py

check-views: debug
	$(PYTHON) tests/django_version.py
	$(PYTHON) tests/django_exceptions.py
	$(PYTHON) tests/django_type_sites.py
	$(PYTHON) tests/django_collection_sites.py
	$(PYTHON) tests/django_mapping_sites.py
	$(PYTHON) tests/django_constructor_sites.py
	$(PYTHON) tests/django_method_sites.py
	$(PYTHON) tests/django_super_sites.py

check-catalog: debug
	$(PYTHON) tests/django_call_sites.py
	$(PYTHON) tests/django_definition_sites.py
	$(PYTHON) tests/django_parameter_sites.py
	$(PYTHON) tests/django_template_sites.py
	$(PYTHON) tests/django_catalog_sites.py
	$(PYTHON) tests/django_view_catalog_sites.py
	$(PYTHON) tests/django_diagnostic_sites.py
	$(PYTHON) tests/django_language_header_cases.py
	$(PYTHON) tests/django_warning_filter_sites.py
	$(PYTHON) tests/django_frame_cases.py
	$(PYTHON) tests/django_safe_paths.py

check-async: debug
	$(PYTHON) tests/django_coroutine_handlers.py
	$(PYTHON) tests/django_context_locales.py
	$(PYTHON) tests/django_stack_summaries.py
	$(PYTHON) tests/django_asyncio_futures.py
	$(PYTHON) tests/django_tls_messages.py
	$(PYTHON) tests/django_tls_buffers.py
	$(PYTHON) tests/django_tls_records.py
	$(PYTHON) tests/django_tls_options.py
	$(PYTHON) tests/django_certificate_times.py
	$(PYTHON) tests/django_block_contexts.py
	$(PYTHON) tests/typing_aliases.py
	$(PYTHON) tests/asyncio_task_stacks.py
	$(PYTHON) tests/asyncio_task_scheduling.py
	$(PYTHON) tests/asyncio_address_order.py
	$(PYTHON) tests/asyncio_generator_hooks.py

check-io: debug
	$(PYTHON) tests/bzip2_streams.py
	$(PYTHON) tests/buffered_binary_reads.py
	$(PYTHON) tests/lzma_streams.py
	$(PYTHON) tests/shutil_file_identity.py
	$(PYTHON) tests/tarfile_headers.py
	$(PYTHON) tests/linked_imports.py
	$(PYTHON) tests/django_lazy_operators.py
	$(PYTHON) tests/csv_records.py
	$(PYTHON) tests/email_codecs.py
	$(PYTHON) tests/url_components.py
	$(PYTHON) tests/path_selectors.py
	$(PYTHON) tests/random_primitives.py

check-runtime: debug
	$(PYTHON) tests/multiprocessing_extension.py
	$(PYTHON) tests/hash_backend.py
	$(PYTHON) tests/readline_state.py
	$(PYTHON) tests/opcode_metadata.py
	$(PYTHON) tests/tokenizer_iter.py
	$(PYTHON) tests/inspect_sources.py
	$(PYTHON) tests/lzma_filter_properties.py
	$(PYTHON) tests/fnmatch_replacements.py
	$(PYTHON) tests/asyncio_lazy_executors.py

check-http: debug
	$(PYTHON) tests/django_base64_streams.py
	$(PYTHON) tests/django_raster_structs.py
	$(PYTHON) tests/django_future_transfer.py
	$(PYTHON) tests/django_order_accessors.py
	$(PYTHON) tests/django_filter_wrappers.py
	$(PYTHON) tests/django_header_iterator.py
	$(PYTHON) tests/django_ip_hosts.py
	$(PYTHON) tests/django_socket_enums.py
	$(PYTHON) tests/django_error_subjects.py
	$(PYTHON) tests/django_log_fields.py
	$(PYTHON) tests/django_lazy_ordering.py
	$(PYTHON) tests/django_text_output.py

check-collections: debug
	$(PYTHON) tests/django_selector_reads.py
	$(PYTHON) tests/django_query_deques.py
	$(PYTHON) tests/django_ordered_sets.py
	$(PYTHON) tests/django_fork_cache.py
	$(PYTHON) tests/django_trace_hooks.py
	$(PYTHON) tests/django_enum_responses.py
	$(PYTHON) tests/django_local_timezone.py
	$(PYTHON) tests/django_command_output.py
	$(PYTHON) tests/django_reduction_state.py
	$(PYTHON) tests/django_receiver_cycles.py
	$(PYTHON) tests/django_signal_weakrefs.py
	$(PYTHON) tests/django_proxy_closures.py
	$(PYTHON) tests/django_wsgi_reads.py

fmt: toolchain
	$(CARGO) fmt
	$(RUSTFMT) src/*_runtime.rs

lint: toolchain
	$(CARGO) fmt --check
	$(RUSTFMT) --check src/*_runtime.rs
	$(CARGO) clippy --locked --all-targets --all-features -- -D warnings

example: toolchain
	$(CARGO) run --locked -- "$(EXAMPLE)" "$(OUT)"
	$(RUSTC) "$(OUT)/main.rs" -o "$(OUT)/hello"
	"$(abspath $(OUT))/hello"

clean: toolchain
	$(CARGO) clean


# Acceptance target against the package installed for PYTHON.
.PHONY: django-import
django-import: debug
	$(CURDIR)/target/debug/rzha examples/django_import/main.py out/django-import "$$($(PYTHON) -c 'import importlib.util, pathlib; print(pathlib.Path(importlib.util.find_spec("django").origin).parents[1])')" --python "$(PYTHON)"
	$(RUSTC) out/django-import/main.rs -o out/django-import/hello
	$(PYTHON) examples/django_import/main.py > out/django-import/expected
	out/django-import/hello > out/django-import/actual
	diff -u out/django-import/expected out/django-import/actual

APP_WSGI ?= examples/django_hello/hello/wsgi.py
APP_OUT ?= out/$(if $(filter Darwin,$(shell uname -s)),macos,linux)-django-application
.PHONY: django-application
django-application: debug
	$(PYTHON) tools/django_application.py "$(APP_WSGI)" "$(APP_OUT)"

.PHONY: check-django-application
check-django-application: django-application
	$(PYTHON) tests/django_application.py "$(APP_OUT)/application"

PG_APP_OUT ?= out/$(if $(filter Darwin,$(shell uname -s)),macos,linux)-django-postgres
.PHONY: django-postgres check-django-postgres
django-postgres: debug
	DJANGO_SETTINGS_MODULE=hello.settings_postgres $(PYTHON) tools/django_application.py "$(APP_WSGI)" "$(PG_APP_OUT)"

check-django-postgres: django-postgres
	$(PYTHON) tests/django_postgres_catalog.py "$(PG_APP_OUT)/application"
