// _string returns shared, single-pass iterators. A malformed later field must
// raise only after the caller has consumed all preceding pieces.
struct FormatCursor {
    source: std::rc::Rc<str>,
    at: usize,
}
impl FormatCursor {
    fn take_char(&mut self) -> Option<char> {
        let c = self.source[self.at..].chars().next()?;
        self.at += c.len_utf8();
        Some(c)
    }
    fn field_key(s: &str) -> Result<Value, String> {
        let mut value = 0isize;
        if !s.is_empty() {
            for ch in s.chars() {
                let Some(d) = target_digit(ch) else {
                    return Ok(Value::text(s.into()));
                };
                value = value
                    .checked_mul(10)
                    .and_then(|n| n.checked_add(d as isize))
                    .ok_or("ValueError: Too many decimal digits in format string")?;
            }
            return Ok(Value::Int(value.to_string()));
        }
        Ok(Value::text(String::new()))
    }
    fn next_part(&mut self) -> Result<Value, String> {
        let marker = self.take_char().unwrap();
        let start = self.at;
        let (attribute, end) = match marker {
            '.' => {
                self.at += self.source[start..]
                    .find(['.', '['])
                    .unwrap_or(self.source.len() - start);
                (true, self.at)
            }
            '[' => {
                let end = self.source[start..].find(']').map(|n| start + n);
                self.at = end.map_or(self.source.len(), |n| n + 1);
                (
                    false,
                    end.ok_or("ValueError: Missing ']' in format string")?,
                )
            }
            _ => {
                return Err(
                    "ValueError: Only '.' or '[' may follow ']' in format field specifier".into(),
                )
            }
        };
        if end == start {
            return Err("ValueError: Empty attribute in format string".into());
        }
        let key = &self.source[start..end];
        Ok(Value::Tuple(vec![
            Value::Bool(attribute),
            if attribute {
                Value::text(key.into())
            } else {
                Self::field_key(key)?
            },
        ]))
    }
    fn next_markup(&mut self) -> Result<Value, String> {
        let start = self.at;
        let rest = &self.source[start..];
        let literal = |s: &str| {
            Value::Tuple(vec![
                Value::text(s.into()),
                Value::None,
                Value::None,
                Value::None,
            ])
        };
        let Some(offset) = rest.find(['{', '}']) else {
            self.at = self.source.len();
            return Ok(literal(rest));
        };
        let brace = start + offset;
        let marker = self.source.as_bytes()[brace];
        self.at = brace + 1;
        if self.source.as_bytes().get(self.at) == Some(&marker) {
            self.at += 1;
            return Ok(literal(&self.source[start..brace + 1]));
        }
        if marker == b'}' || self.at == self.source.len() {
            return Err(format!(
                "ValueError: Single '{}' encountered in format string",
                char::from(marker)
            ));
        }
        let field = self.at;
        let stop = loop {
            match self.take_char() {
                Some(c @ ('!' | ':' | '}')) => break c,
                Some('{') => return Err("ValueError: unexpected '{' in field name".into()),
                Some('[') => {
                    self.at += self.source[self.at..]
                        .find(']')
                        .map_or(self.source.len() - self.at, |n| n + 1);
                }
                None => return Err("ValueError: expected '}' before end of string".into()),
                _ => (),
            }
        };
        let field_end = self.at - 1;
        let mut conversion = Value::None;
        let stop = if stop == '!' {
            let c = self
                .take_char()
                .ok_or("ValueError: end of string while looking for conversion specifier")?;
            conversion = Value::text(c.to_string());
            match self.take_char() {
                Some(c @ (':' | '}')) => c,
                Some(_) => return Err("ValueError: expected ':' after conversion specifier".into()),
                None => return Err("ValueError: unmatched '{' in format spec".into()),
            }
        } else {
            stop
        };
        let spec = self.at;
        let mut end = spec;
        if stop == ':' {
            let mut depth = 0usize;
            loop {
                match self.take_char() {
                    Some('{') => depth += 1,
                    Some('}') if depth == 0 => {
                        end = self.at - 1;
                        break;
                    }
                    Some('}') => depth -= 1,
                    None => return Err("ValueError: unmatched '{' in format spec".into()),
                    _ => (),
                }
            }
        }
        Ok(Value::Tuple(vec![
            Value::text(self.source[start..brace].into()),
            Value::text(self.source[field..field_end].into()),
            Value::text(self.source[spec..end].into()),
            conversion,
        ]))
    }
}

fn formatter_call(name: &str, args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() || args.pos.len() != 1 {
        return Err("TypeError: expected one positional argument".into());
    }
    let Some(Value::Str(source)) = args.pos.into_iter().next() else {
        return Err("TypeError: expected str".into());
    };
    let mut cursor = FormatCursor { source, at: 0 };
    if name == "formatter_parser" {
        return Ok(Value::lazy_iterator(
            "formatteriterator",
            Box::new(std::iter::from_fn(move || {
                (cursor.at < cursor.source.len()).then(|| cursor.next_markup())
            })),
        ));
    }
    cursor.at = cursor
        .source
        .find(['.', '['])
        .unwrap_or(cursor.source.len());
    let key = FormatCursor::field_key(&cursor.source[..cursor.at])?;
    let parts = Value::lazy_iterator(
        "fieldnameiterator",
        Box::new(std::iter::from_fn(move || {
            (cursor.at < cursor.source.len()).then(|| cursor.next_part())
        })),
    );
    Ok(Value::Tuple(vec![key, parts]))
}
