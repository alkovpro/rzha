"""Compile 50 unchanged Django exception class declarations and compare against Python."""
import argparse
import ast
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import django

# Exact class names keep the acceptance set stable across package changes.
modules = {
    "core.exceptions": "FieldDoesNotExist AppRegistryNotReady ObjectDoesNotExist MultipleObjectsReturned SuspiciousOperation RequestAborted BadRequest PermissionDenied ViewDoesNotExist MiddlewareNotUsed ImproperlyConfigured FieldError EmptyResultSet FullResultSet SynchronousOnlyOperation",
    "core.files.uploadhandler": "UploadFileException",
    "core.paginator": "InvalidPage",
    "core.serializers.base": "SerializationError",
    "core.signing": "BadSignature",
    "db.migrations.exceptions": "AmbiguityError BadMigrationError CircularDependencyError InconsistentMigrationHistory",
    "db.utils": "Error",
    "http.multipartparser": "MultiPartParserError InputStreamExhausted",
    "http.request": "RawPostDataException",
    "http.response": "Http404",
    "template.context": "ContextPopException",
    "template.exceptions": "TemplateSyntaxError",
    "template.library": "InvalidTemplateLibrary",
    "template.response": "ContentNotRenderedError",
    "urls.exceptions": "NoReverseMatch",
    "utils.archive": "ArchiveException",
    "utils.connection": "ConnectionDoesNotExist",
    "views.generic.__init__": "GenericViewError",
    "contrib.admin.options": "IncorrectLookupParameters",
    "contrib.admin.exceptions": "AlreadyRegistered NotRegistered",
    "contrib.admin.utils": "FieldIsAForeignKeyColumnName NotRelationField",
    "contrib.auth.management.commands.createsuperuser": "NotRunningInTTYException",
    "contrib.gis.gdal.error": "GDALException SRSException",
    "contrib.gis.geos.error": "GEOSException",
    "contrib.messages.api": "MessageFailure",
    "contrib.sessions.backends.base": "CreateError UpdateError",
    "contrib.gis.geoip2": "GeoIP2Exception",
    "test.html": "HTMLParseError",
}
parser = argparse.ArgumentParser()
parser.add_argument("--baseline", type=Path)
parser.add_argument("--save", type=Path)
options = parser.parse_args()
root = Path(django.__file__).parent
compiler = Path(__file__).resolve().parents[1] / "target/debug/rzha"
with tempfile.TemporaryDirectory() as temp:
    work = Path(temp)
    entry, out, binary = work / "entry.py", work / "out", work / "native"
    program = []
    count = 0
    for module, names in modules.items():
        path = root.joinpath(*module.split(".")).with_suffix(".py")
        source = path.read_text()
        definitions = {node.name: ast.get_source_segment(source, node)
                       for node in ast.parse(source).body if isinstance(node, ast.ClassDef)}
        for name in names.split():
            definition = definitions[name]
            if options.baseline:
                entry.write_text(definition + "\n")
                prior = subprocess.run([options.baseline, entry, out], capture_output=True)
                assert prior.returncode == 2, (module, name, prior)
                assert json.loads((out / "report.json").read_text())["compilation_errors"]
            program.extend([definition, f"err = {name}('detail', 42)",
                            "print(type(err).__name__)", "print(err.args)", "print(str(err))", "print((err,))",
                            f"print(str({name}()))", f"print(str({name}('message')))"])
            count += 1
    assert count == 50
    program.extend(["print(ObjectDoesNotExist.silent_variable_failure)",
                    "def once():\n    print('once')\n    return 'missing'",
                    "label = Http404.label = once()", "print(label)", "print(Http404.label)"])
    def compile_program():
        subprocess.run([compiler, entry, out, "--python", sys.executable], check=True)
        subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)

    entry.write_text("\n".join(program) + "\n")
    compile_program()
    expected = subprocess.check_output([sys.executable, entry])
    assert subprocess.check_output([binary]) == expected
    if options.save:
        shutil.copy2(binary, options.save)
        Path(str(options.save) + ".expected").write_bytes(expected)
    for source, message in [
        ("class Http404(Exception):\n    pass\nraise Http404('missing')", "Http404: missing"),
        ("def fail(x,y):\n    raise TypeError(\"can't compare '%s' to '%s'\" % "
         "(type(x).__name__,type(y).__name__))\nfail(None,True)", "TypeError: can't compare 'NoneType' to 'bool'"),
    ]:
        entry.write_text(source + "\n")
        compile_program()
        for command in [[binary], [sys.executable, entry]]:
            result = subprocess.run(command, capture_output=True, text=True)
            assert result.returncode == 1 and result.stderr.splitlines()[-1] == message, result
    print(f"{count} Django exception declarations matched CPython")
