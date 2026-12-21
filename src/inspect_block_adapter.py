def getblock(lines):
    import _tokenize
    indent = 0
    last = 1
    started = False
    decorator = False
    skip_line = False
    is_lambda = False
    body_column = None
    for text, kind, row, end_row, col, end_col, line in _tokenize.TokenizerIter("".join(lines)):
        if not started and not decorator:
            if text == "@":
                decorator = True
            elif text in ("def", "class", "lambda"):
                started = True
                is_lambda = text == "lambda"
            skip_line = True
        elif kind == 4:
            last = row
            skip_line = False
            decorator = False
            if is_lambda:
                break
        elif not skip_line:
            if kind == 5:
                if body_column is None and started:
                    body_column = len(line) - len(line.lstrip(" \t\f"))
                indent += 1
                skip_line = True
            elif kind == 6:
                indent -= 1
                if indent <= 0:
                    break
            elif indent == 0:
                break
    # The C tokenizer omits comment-only lines. BlockFinder retains trailing
    # comments that are at least as deeply indented as the body.
    if body_column is not None:
        for i in range(last, len(lines)):
            line = lines[i]
            stripped = line.lstrip(" \t\f")
            if not stripped.strip():
                continue
            if not stripped.startswith("#"):
                break
            if len(line) - len(stripped) >= body_column:
                last = i + 1
    return lines[:last]
