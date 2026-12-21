// The explicit container stack keeps nesting independent of the native call stack.
mod json_decode {
    use super::Value;
    use std::collections::HashMap;

    enum Container {
        Array(Vec<Value>),
        Object(Vec<(String, Value)>, HashMap<String, usize>, String),
    }

    fn decode(bytes: &[u8]) -> Result<String, String> {
        let (units, little, data) = if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe, 0, 0]) {
            (4, true, rest)
        } else if let Some(rest) = bytes.strip_prefix(&[0, 0, 0xfe, 0xff]) {
            (4, false, rest)
        } else if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
            (2, true, rest)
        } else if let Some(rest) = bytes.strip_prefix(&[0xfe, 0xff]) {
            (2, false, rest)
        } else if bytes.len() >= 4 && bytes[..3] == [0, 0, 0] {
            (4, false, bytes)
        } else if bytes.len() >= 4 && bytes[1..4] == [0, 0, 0] {
            (4, true, bytes)
        } else if bytes.len() >= 2 && bytes[0] == 0 {
            (2, false, bytes)
        } else if bytes.len() >= 2 && bytes[1] == 0 {
            (2, true, bytes)
        } else {
            return std::str::from_utf8(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))
                .map(str::to_owned)
                .map_err(|_| "UnicodeDecodeError: invalid UTF-8 JSON".into());
        };
        if data.len() % units != 0 {
            return Err("UnicodeDecodeError: truncated JSON text".into());
        }
        if units == 2 {
            let words = data.chunks_exact(2).map(|s| {
                let b = [s[0], s[1]];
                if little {
                    u16::from_le_bytes(b)
                } else {
                    u16::from_be_bytes(b)
                }
            });
            return char::decode_utf16(words)
                .collect::<Result<String, _>>()
                .map_err(|_| "UnicodeDecodeError: unpaired surrogate".into());
        }
        data.chunks_exact(4)
            .map(|s| {
                let b = [s[0], s[1], s[2], s[3]];
                char::from_u32(if little {
                    u32::from_le_bytes(b)
                } else {
                    u32::from_be_bytes(b)
                })
                .ok_or_else(|| "UnicodeDecodeError: invalid UTF-32 JSON".into())
            })
            .collect()
    }

    struct Parser<'a> {
        text: &'a str,
        i: usize,
        digit_limit: usize,
    }
    impl Parser<'_> {
        fn error(&self, message: &str) -> String {
            let before = &self.text[..self.i];
            let line = before.bytes().filter(|&c| c == b'\n').count() + 1;
            let col = before.rsplit('\n').next().unwrap().chars().count() + 1;
            format!(
                "ValueError: {message}: line {line} column {col} (char {})",
                before.chars().count()
            )
        }
        fn peek(&self) -> Option<u8> {
            self.text.as_bytes().get(self.i).copied()
        }
        fn spaces(&mut self) {
            while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
                self.i += 1
            }
        }
        fn take(&mut self, word: &str) -> bool {
            if self.text[self.i..].starts_with(word) {
                self.i += word.len();
                true
            } else {
                false
            }
        }
        fn hex(&mut self) -> Result<u16, String> {
            let bytes = self
                .text
                .as_bytes()
                .get(self.i..self.i + 4)
                .filter(|b| b.iter().all(u8::is_ascii_hexdigit))
                .ok_or_else(|| self.error("Invalid Unicode escape"))?;
            self.i += 4;
            Ok(u16::from_str_radix(std::str::from_utf8(bytes).unwrap(), 16).unwrap())
        }
        fn string(&mut self) -> Result<String, String> {
            self.i += 1;
            let mut out = String::new();
            loop {
                let start = self.i;
                while self
                    .peek()
                    .is_some_and(|b| b >= 0x20 && b != b'"' && b != b'\\')
                {
                    self.i += 1
                }
                out.push_str(&self.text[start..self.i]);
                if self.take("\"") {
                    return Ok(out);
                }
                if !self.take("\\") {
                    return Err(self.error(if self.peek().is_none() {
                        "Unterminated string"
                    } else {
                        "Invalid control character"
                    }));
                }
                let escape = self
                    .peek()
                    .ok_or_else(|| self.error("Unterminated escape"))?;
                if !escape.is_ascii() {
                    return Err(self.error("Invalid escape"));
                }
                self.i += 1;
                let c = match escape {
                    b'"' => '"',
                    b'\\' => '\\',
                    b'/' => '/',
                    b'b' => '\x08',
                    b'f' => '\x0c',
                    b'n' => '\n',
                    b'r' => '\r',
                    b't' => '\t',
                    b'u' => {
                        let hi = self.hex()? as u32;
                        let cp = if (0xd800..=0xdbff).contains(&hi) && self.take("\\u") {
                            let low = self.hex()? as u32;
                            if !(0xdc00..=0xdfff).contains(&low) {
                                return Err(self.error("Unpaired surrogate"));
                            }
                            0x10000 + ((hi - 0xd800) << 10) + low - 0xdc00
                        } else {
                            hi
                        };
                        char::from_u32(cp).ok_or_else(|| self.error("Unpaired surrogate"))?
                    }
                    _ => return Err(self.error("Invalid escape")),
                };
                out.push(c)
            }
        }
        fn number(&mut self) -> Result<Value, String> {
            let start = self.i;
            self.take("-");
            if !self.take("0") {
                let digits = self.i;
                while self.peek().is_some_and(|b| b.is_ascii_digit()) {
                    self.i += 1
                }
                if self.i == digits {
                    return Err(self.error("Expecting value"));
                }
            }
            let mut float = false;
            if self.peek() == Some(b'.')
                && self
                    .text
                    .as_bytes()
                    .get(self.i + 1)
                    .is_some_and(u8::is_ascii_digit)
            {
                float = true;
                self.i += 1;
                while self.peek().is_some_and(|b| b.is_ascii_digit()) {
                    self.i += 1
                }
            }
            if matches!(self.peek(), Some(b'e' | b'E')) {
                let marker = self.i;
                self.i += 1;
                if matches!(self.peek(), Some(b'+' | b'-')) {
                    self.i += 1
                }
                let digits = self.i;
                while self.peek().is_some_and(|b| b.is_ascii_digit()) {
                    self.i += 1
                }
                if self.i == digits {
                    self.i = marker
                } else {
                    float = true
                }
            }
            let s = &self.text[start..self.i];
            if float {
                return s
                    .parse::<f64>()
                    .map(Value::Float)
                    .map_err(|_| self.error("Invalid number"));
            }
            if self.digit_limit > 0 && s.trim_start_matches('-').len() > self.digit_limit {
                return Err("ValueError: integer digit limit exceeded".into());
            }
            Ok(Value::Int(if s == "-0" { "0" } else { s }.to_owned()))
        }
        fn key(&mut self) -> Result<String, String> {
            self.spaces();
            if self.peek() != Some(b'"') {
                return Err(self.error("Expecting property name enclosed in double quotes"));
            }
            let key = self.string()?;
            self.spaces();
            if !self.take(":") {
                return Err(self.error("Expecting ':' delimiter"));
            }
            Ok(key)
        }
        fn parse(&mut self) -> Result<Value, String> {
            let mut stack = Vec::new();
            loop {
                self.spaces();
                if stack.len() >= super::INSPECT_RECURSION_LIMIT {
                    return Err("RecursionError: JSON nesting limit exceeded".into());
                }
                let mut value = match self.peek() {
                    Some(b'[') => {
                        self.i += 1;
                        self.spaces();
                        if self.take("]") {
                            Value::list(vec![])
                        } else {
                            stack.push(Container::Array(vec![]));
                            continue;
                        }
                    }
                    Some(b'{') => {
                        self.i += 1;
                        self.spaces();
                        if self.take("}") {
                            Value::dictionary(vec![])
                        } else {
                            let key = self.key()?;
                            stack.push(Container::Object(vec![], HashMap::new(), key));
                            continue;
                        }
                    }
                    Some(b'"') => Value::text(self.string()?),
                    _ if self.take("true") => Value::Bool(true),
                    _ if self.take("false") => Value::Bool(false),
                    _ if self.take("null") => Value::None,
                    _ if self.take("NaN") => Value::Float(f64::NAN),
                    _ if self.take("Infinity") => Value::Float(f64::INFINITY),
                    _ if self.take("-Infinity") => Value::Float(f64::NEG_INFINITY),
                    Some(b'-' | b'0'..=b'9') => self.number()?,
                    _ => return Err(self.error("Expecting value")),
                };
                loop {
                    self.spaces();
                    match stack.last_mut() {
                        None => {
                            if self.i == self.text.len() {
                                return Ok(value);
                            }
                            return Err(self.error("Extra data"));
                        }
                        Some(Container::Array(items)) => {
                            items.push(value);
                            if self.take("]") {
                                value = Value::list(std::mem::take(items));
                                stack.pop();
                            } else if self.take(",") {
                                break;
                            } else {
                                return Err(self.error("Expecting ',' delimiter"));
                            }
                        }
                        Some(Container::Object(rows, indices, key)) => {
                            if let Some(index) = indices.get(key) {
                                rows[*index].1 = value
                            } else {
                                indices.insert(key.clone(), rows.len());
                                rows.push((std::mem::take(key), value))
                            }
                            if self.take("}") {
                                value = Value::from_map_rows(
                                    std::mem::take(rows)
                                        .into_iter()
                                        .map(|(k, v)| (Value::text(k), v))
                                        .collect(),
                                );
                                stack.pop();
                            } else if self.take(",") {
                                *key = self.key()?;
                                break;
                            } else {
                                return Err(self.error("Expecting ',' delimiter"));
                            }
                        }
                    }
                }
            }
        }
    }
    pub(super) fn loads(input: Value, digits: usize) -> Result<Value, String> {
        let decoded;
        let text = match &input {
            Value::Bytes(b) => {
                decoded = decode(b)?;
                &decoded
            }
            Value::Str(s) => s.as_ref(),
            _ => return Err("TypeError: JSON input must be str or bytes".into()),
        };
        Parser {
            text,
            i: 0,
            digit_limit: digits,
        }
        .parse()
    }
}
