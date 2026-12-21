// Linux CPython 3.11's TokenizerIter returns UTF-8 byte columns and strips
// physical newlines. Explicit continuations retain preceding lines as context.
struct Scanner {
    text: String,
    lines: Vec<usize>,
    line: usize,
    pos: usize,
    display_start: usize,
    at_indent: bool,
    has_code: bool,
    indents: Vec<(usize, usize)>,
    pending_dedents: usize,
    brackets: Vec<(u8, usize)>,
    number: Pcre,
    finished: bool,
}

pub(super) fn create(args: CallArgs) -> Result<Value, PyError> {
    let mut args = args.bind(&["source"], 1, 0, vec![None], false, false)?;
    let value = args.pop().unwrap();
    let Value::Str(s) = value else {
        return Err(format!(
            "TypeError: tokenizeriter() argument 'source' must be str, not {}",
            if matches!(value, Value::None) {
                "None"
            } else {
                value.type_name()
            }
        )
        .into());
    };
    if s.contains('\0') {
        return Err("ValueError: embedded null character".into());
    }
    let mut text = s.replace("\r\n", "\n").replace('\r', "\n");
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    let mut lines = vec![0];
    lines.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    let scanner = Scanner {
        text,
        lines,
        number: Pcre::new(NUMBER_PATTERN, 0)?,
        line: 0,
        pos: 0,
        display_start: 0,
        at_indent: true,
        has_code: false,
        indents: vec![(0, 0)],
        pending_dedents: 0,
        brackets: vec![],
        finished: false,
    };
    Ok(Value::lazy_iterator("TokenizerIter", Box::new(scanner)))
}

fn in_ranges(c: char, ranges: &[(u32, u32)]) -> bool {
    let cp = c as u32;
    ranges
        .get(ranges.partition_point(|&(_, end)| end < cp))
        .is_some_and(|&(begin, _)| begin <= cp)
}
fn id_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic() || !c.is_ascii() && in_ranges(c, ID_START)
}
fn id_continue(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric() || !c.is_ascii() && in_ranges(c, ID_CONTINUE)
}

impl Scanner {
    fn token(&self, kind: u8, start: usize, start_line: usize, end: usize, layout: bool) -> Value {
        let line = self.line.min(self.lines.len() - 2);
        let (first, last) = if layout {
            (-1, -1)
        } else {
            (
                (start - self.lines[start_line]) as i64,
                (end - self.lines[line]) as i64,
            )
        };
        let n = |v: usize| Value::Int((v + 1).to_string());
        Value::Tuple(vec![
            Value::text(self.text[start..end].into()),
            Value::Int(kind.to_string()),
            n(start_line),
            n(line),
            Value::Int(first.to_string()),
            Value::Int(last.to_string()),
            Value::text(self.text[self.display_start..self.lines[line + 1]].into()),
        ])
    }
    fn layout(&self, kind: u8) -> Value {
        self.token(
            kind,
            self.pos,
            self.line.min(self.lines.len() - 2),
            self.pos,
            true,
        )
    }
    fn syntax(&self, msg: &str) -> String {
        format!("SyntaxError: {msg} (<string>, line {})", self.line + 1)
    }
    fn newline(&mut self, preserve: bool) {
        self.line += 1;
        self.pos = self.lines[self.line];
        if !preserve && self.pos < self.text.len() {
            self.display_start = self.pos;
        }
        self.at_indent = !preserve && self.brackets.is_empty();
    }
    fn indentation(&mut self) -> Option<Value> {
        self.at_indent = false;
        let mut col = 0;
        let mut alt = 0;
        while let Some(&byte) = self.text.as_bytes().get(self.pos) {
            match byte {
                b' ' => {
                    col += 1;
                    alt += 1;
                }
                b'\t' => {
                    col = (col / 8 + 1) * 8;
                    alt += 1;
                }
                12 => {
                    col = 0;
                    alt = 0;
                }
                _ => break,
            }
            self.pos += 1;
        }
        if matches!(self.text.as_bytes()[self.pos], b'\n' | b'#' | b'\\') {
            return None;
        }
        let (top, alt_top) = *self.indents.last().unwrap();
        if col > top && alt > alt_top {
            self.indents.push((col, alt));
            return Some(self.layout(5));
        }
        if col <= top {
            if let Some(i) = self.indents.iter().rposition(|&c| c == (col, alt)) {
                self.pending_dedents = self.indents.len() - 1 - i;
                self.indents.truncate(i + 1);
                return None;
            }
        }
        // The C iterator ends on inconsistent tab/space indentation.
        self.finished = true;
        None
    }
    fn string_end(&mut self, quote_at: usize, start_line: usize) -> Result<usize, String> {
        let bytes = self.text.as_bytes();
        let q = bytes[quote_at];
        let triple = bytes[quote_at..].starts_with(&[q, q, q]);
        let width = if triple { 3 } else { 1 };
        let mut i = quote_at + width;
        while i < bytes.len() {
            if bytes[i] == q && (!triple || bytes[i..].starts_with(&[q, q, q])) {
                return Ok(i + width);
            }
            if bytes[i] == b'\\' {
                i += 1;
                if i == bytes.len() {
                    break;
                }
            } else if bytes[i] == b'\n' && !triple {
                break;
            }
            if bytes[i] == b'\n' && i + 1 < bytes.len() {
                self.line += 1;
            }
            i += 1;
        }
        let kind = if triple {
            "triple-quoted string"
        } else {
            "string"
        };
        Err(format!(
            "SyntaxError: unterminated {kind} literal (detected at line {}) (<string>, line {})",
            self.line + 1,
            start_line + 1
        ))
    }
    fn advance(&mut self) -> Result<Option<Value>, String> {
        while !self.finished {
            if self.pending_dedents > 0 {
                self.pending_dedents -= 1;
                return Ok(Some(self.layout(6)));
            }
            if self.pos == self.text.len() {
                if self.brackets.is_empty() && self.indents.len() > 1 {
                    self.indents.pop();
                    return Ok(Some(self.layout(6)));
                }
                return Ok(None);
            }
            if self.at_indent {
                if let Some(t) = self.indentation() {
                    return Ok(Some(t));
                }
                if self.pending_dedents > 0 || self.finished {
                    continue;
                }
            }
            let start = self.pos;
            let start_line = self.line;
            let line_end = self.lines[self.line + 1];
            let rest = &self.text[start..line_end];
            let bytes = rest.as_bytes();
            let c = rest.chars().next().unwrap();
            if matches!(c, ' ' | '\t' | '\x0c') {
                self.pos += 1;
                continue;
            }
            if matches!(c, '#' | '\n') {
                let token = if self.has_code && self.brackets.is_empty() {
                    Some(self.token(4, start, start_line, line_end - 1, false))
                } else {
                    None
                };
                self.has_code = false;
                self.newline(false);
                if token.is_some() {
                    return Ok(token);
                }
                continue;
            }
            if c == '\\' {
                if bytes.get(1) != Some(&b'\n') {
                    return Ok(None);
                }
                self.newline(self.has_code);
                continue;
            }
            let prefix = bytes
                .iter()
                .take(2)
                .take_while(|b| b.is_ascii_alphabetic())
                .count();
            let quoted = matches!(c, '\'' | '"')
                || (matches!(bytes.get(prefix), Some(b'\'' | b'"'))
                    && matches!(
                        rest[..prefix].to_ascii_lowercase().as_str(),
                        "r" | "b" | "f" | "u" | "fr" | "rf" | "br" | "rb"
                    ));
            let kind = if quoted {
                self.pos = self.string_end(start + prefix, start_line)?;
                3
            } else if c.is_ascii_digit() || c == '.' && bytes.get(1).is_some_and(u8::is_ascii_digit)
            {
                let groups = self
                    .number
                    .search(rest, 0, ANCHORED)?
                    .ok_or_else(|| self.syntax("invalid decimal literal"))?;
                let end = groups[0].unwrap().1;
                if rest[end..].chars().next().is_some_and(id_continue) {
                    let msg = if c == '0' && bytes.get(1).is_some_and(u8::is_ascii_digit) {
                        "leading zeros in decimal integer literals are not permitted; use an 0o prefix for octal integers"
                    } else {
                        "invalid decimal literal"
                    };
                    return Err(self.syntax(msg));
                }
                self.pos += end;
                2
            } else if id_start(c) {
                let len = rest
                    .char_indices()
                    .find(|(_, ch)| !id_continue(*ch))
                    .map_or(rest.len(), |(i, _)| i);
                self.pos += len;
                match &rest[..len] {
                    "await" => 55,
                    "async" => 56,
                    _ => 1,
                }
            } else {
                if !c.is_ascii() {
                    return Err(
                        self.syntax(&format!("invalid character '{c}' (U+{:04X})", c as u32))
                    );
                }
                let byte = bytes[0];
                if matches!(byte, b'(' | b'[' | b'{') {
                    self.brackets.push((byte, self.line));
                }
                if matches!(byte, b')' | b']' | b'}') {
                    let Some((opening, line)) = self.brackets.pop() else {
                        return Err(self.syntax(&format!("unmatched '{c}'")));
                    };
                    if !matches!((opening, byte), (b'(', b')') | (b'[', b']') | (b'{', b'}')) {
                        let hint = if line == self.line {
                            String::new()
                        } else {
                            format!(" on line {}", line + 1)
                        };
                        return Err(self.syntax(&format!("closing parenthesis '{c}' does not match opening parenthesis '{}'{hint}",opening as char)));
                    }
                }
                let (len, kind) = OPERATORS
                    .iter()
                    .find(|(op, _)| rest.starts_with(*op))
                    .map_or((1, 54), |(op, kind)| (op.len(), *kind));
                self.pos += len;
                kind
            };
            self.has_code = true;
            return Ok(Some(self.token(kind, start, start_line, self.pos, false)));
        }
        Ok(None)
    }
}
impl Iterator for Scanner {
    type Item = Result<Value, String>;
    fn next(&mut self) -> Option<Self::Item> {
        match self.advance() {
            Ok(Some(v)) => Some(Ok(v)),
            Ok(None) => {
                self.finished = true;
                None
            }
            Err(e) => {
                self.finished = true;
                Some(Err(e))
            }
        }
    }
}
