"""Build the single required Path argument profile from a Python command declaration."""
import argparse
import contextlib
import io
import importlib.metadata
import inspect
from pathlib import Path
import runpy
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def build(entry, out, packages, static):
    out.mkdir(parents=True, exist_ok=True)
    sys.path[:0] = [str(entry.parent), str(packages)]
    for requirement in entry.with_name("requirements.txt").read_text().splitlines():
        name, version = requirement.split("==")
        if importlib.metadata.version(name) != version:
            raise ValueError(f"expected {requirement}")
    declaration = runpy.run_path(str(entry))
    parser, command = declaration["parser"], declaration["command"]
    help_action, path = parser._actions
    if not (type(parser) is argparse.ArgumentParser and parser.prefix_chars == "-" and not parser.allow_abbrev
            and type(help_action) is argparse._HelpAction and help_action.option_strings == ["-h", "--help"]
            and type(path) is argparse._StoreAction and path.required and not path.option_strings
            and path.type is Path and path.nargs is None and path.choices is None
            and inspect.isfunction(command) and command.__qualname__.isidentifier()):
        raise ValueError("expected standard help and one required positional Path")
    inspect.signature(command).bind(**{path.dest: Path("example")})
    # CPython patch releases differ on clustered short help options.
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
        try:
            parser.parse_args(["-hx"])
        except SystemExit as exit_status:
            clustered_help = exit_status.code == 0
    constants = dict(CLUSTERED_HELP=clustered_help, PROGRAM=parser.prog, HELP=parser.format_help(), USAGE=parser.format_usage(), DEST=path.dest)
    launcher = out / "launcher.py"
    launcher.write_text(
        f"from {command.__module__} import {command.__name__} as command\n"
        + "".join(f"{key} = {value!r}\n" for key, value in constants.items())
        + Path(__file__).with_name("positional_cli_runtime.py").read_text()
        + f"\nsys.exit(command({path.dest}=argument_path()))\n"
    )
    subprocess.run([ROOT / "target/debug/rzha", launcher, out, entry.parent, packages,
                    "--python", sys.executable], check=True)
    link = ["-C", "target-feature=+crt-static"] if static else []
    subprocess.run(["rustc", *link, "--edition=2021", "-C", "strip=symbols", out / "main.rs",
                    "-o", out / "catalog-validate"], check=True)


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    for name in ("entry", "output", "packages"):
        args.add_argument(name, type=Path)
    args.add_argument("--static", action="store_true", help="link the Linux C runtime statically")
    parsed = args.parse_args()
    build(parsed.entry.resolve(), parsed.output.resolve(), parsed.packages.resolve(), parsed.static)
