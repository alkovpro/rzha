"""Format a source warning and its Django debugger context for each input line."""

import json
import sys
from diagnostic_warnings import WarningMessage, _formatwarnmsg_impl
from django.views.debug import ExceptionReporter


def diagnose(reporter, filename, lineno, message):
    warning = WarningMessage(
        message, ResourceWarning, filename, lineno, source=object()
    )
    context = reporter._get_lines_from_file(filename, lineno - 1, 3)
    return _formatwarnmsg_impl(warning), context


def run(rows):
    reporter = ExceptionReporter()
    for row in rows.splitlines():
        path, line, message = row.split("\t")
        print(json.dumps(diagnose(reporter, path, int(line), message)))


run(sys.stdin.read())
