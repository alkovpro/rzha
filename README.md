# Rzha

**Let your Python rust.**

Rzha translates a subset of Python into Rust. You then compile the generated
Rust code into a native executable that runs without Python. Rzha is
experimental. It can compile small programs with local imports and a
[demo Django application](examples/django_hello).

## Quick start

On Linux or macOS, install [stable Rust](https://rustup.rs/) and a C linker.
The example uses Git and Make. It runs without a Python installation.

```sh
git clone https://github.com/alkovpro/rzha.git
cd rzha
make example
```

This translates [a Python program](examples/modules/main.py), builds it with
`rustc`, and runs it. The last line should be `[done]`. Run the resulting
executable again with `./out/example/hello`.

## Compile your own program

From the repository root, try a single file first.

```sh
cargo build --release --locked
mkdir -p out
printf 'print("Hello from Rzha!")\n' > out/hello.py
./target/release/rzha out/hello.py out/native
rustc out/native/main.rs -o out/native/hello
./out/native/hello
```

Replace `out/hello.py` with your entry file. Use a separate output directory
for each program. Rzha writes diagnostics to `report.json` in that directory.
Exit code 2 means the compiler found unsupported code. Compile the generated
Rust file only after translation succeeds.

## Django example

The Django build imports your application during compilation. Use trusted
code and a test environment. The compiler supports a limited set of views,
middleware, and database operations.

For the Linux demo, install Python 3.11 with `venv`, a C toolchain,
`pkg-config`, and the development packages for libevent, PCRE2, and SQLite.
Run these commands from the repository root.

```sh
python3.11 -m venv .venv
.venv/bin/python -m pip install -r examples/django_hello/requirements.lock.txt
make django-application PYTHON=.venv/bin/python
cd out/linux-django-application
./application migrate --run-syncdb
./application 127.0.0.1:8000
```

Open [the demo](http://127.0.0.1:8000/) in your browser. Press Ctrl+C to stop
the server. See the [technical guide](docs/guide.md) for macOS, Docker,
PostgreSQL, and details of the supported Python and Django features.

## Development

From the repository root, run `make test` for Rust unit tests and `make lint`
for formatting and Clippy. Install the tools with
`rustup component add rustfmt clippy` if needed.

## License

Rzha uses the [MIT license](LICENSE). Django source excerpts in the test
fixtures and documentation retain [Django’s BSD license](docs/DJANGO-LICENSE.txt).
