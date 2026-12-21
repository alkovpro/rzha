"""Export the pinned version helpers and capture the source revision at build time."""
import ast
import inspect
import sys
from pathlib import Path

import django
from django.utils import version


def export(destination, changeset):
    package = destination / "django"
    package.mkdir(parents=True, exist_ok=True)
    source = Path(django.__file__).read_text()
    # Keep Django's actual top-level imports and assignments in source order.
    setup = next(node for node in ast.parse(source).body if isinstance(node, ast.FunctionDef))
    (package / "__init__.py").write_text("".join(source.splitlines(True)[:setup.lineno - 1]))
    utils = package / "utils"
    utils.mkdir(exist_ok=True)
    (utils / "__init__.py").write_text("")
    helpers = (version.get_version, version.get_main_version,
               version.get_complete_version, version.get_docs_version)
    # Django caches this lookup. A distributable binary carries the build revision.
    revision = f"def get_git_changeset():\n    return {changeset!r}\n"
    (utils / "version.py").write_text("\n".join(map(inspect.getsource, helpers)) + "\n" + revision)
    (destination / "main.py").write_text("import django\nprint(django.__version__)\n")


if __name__ == "__main__":
    export(Path(sys.argv[1]), version.get_git_changeset())
