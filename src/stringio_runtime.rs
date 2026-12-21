// StringIO positions count Unicode characters, including characters added by
// newline translation, regardless of the UTF-8 length of the original input.
#[derive(Clone)]
struct StringStream(std::rc::Rc<std::cell::RefCell<StringBuffer>>);
impl PartialEq for StringStream {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}
struct StringBuffer {
    data: Vec<char>,
    pos: usize,
    newline: Option<String>,
    seen: u8,
    closed: bool,
}
impl StringBuffer {
    fn construct(args: CallArgs) -> Result<Value, PyError> {
        let a = args.bind(
            &["initial_value", "newline"],
            2,
            0,
            vec![Some(Value::None), Some(Value::text("\n".into()))],
            false,
            false,
        )?;
        let newline = match &a[1] {
            Value::None => None,
            v => {
                let n = string_value(v)?;
                if !matches!(n, "" | "\r" | "\n" | "\r\n") {
                    return Err("ValueError: illegal newline value".into());
                }
                Some(n.to_owned())
            }
        };
        let mut buffer = Self {
            data: Vec::new(),
            pos: 0,
            newline,
            seen: 0,
            closed: false,
        };
        if !matches!(a[0], Value::None) {
            buffer.write(string_value(&a[0])?)?;
            buffer.pos = 0;
        }
        Ok(Value::StringIO(StringStream(std::rc::Rc::new(
            std::cell::RefCell::new(buffer),
        ))))
    }
    fn write(&mut self, text: &str) -> Result<Value, String> {
        let count = text.chars().count();
        if count == 0 {
            return Ok(Value::Int("0".into()));
        }
        let mut chars = text.chars().peekable();
        let mut out = Vec::with_capacity(count);
        while let Some(c) = chars.next() {
            match (self.newline.as_deref(), c) {
                (None | Some(""), '\r') => {
                    let crlf = chars.peek() == Some(&'\n');
                    self.seen |= if crlf { 4 } else { 1 };
                    if crlf {
                        chars.next();
                    }
                    if self.newline.is_none() {
                        out.push('\n');
                    } else {
                        out.push('\r');
                        if crlf {
                            out.push('\n');
                        }
                    }
                }
                (None | Some(""), '\n') => {
                    self.seen |= 2;
                    out.push('\n');
                }
                (Some(n), '\n') => out.extend(n.chars()),
                _ => out.push(c),
            }
        }
        let end = self
            .pos
            .checked_add(out.len())
            .ok_or("OverflowError: stream position overflow")?;
        if end > self.data.len() {
            self.data
                .try_reserve(end - self.data.len())
                .map_err(|_| "MemoryError: StringIO too large")?;
            self.data.resize(end, '\0');
        }
        self.data[self.pos..end].copy_from_slice(&out);
        self.pos = end;
        Ok(Value::Int(count.to_string()))
    }
    fn newlines(&self) -> Value {
        let mut items: Vec<_> = [(1, "\r"), (2, "\n"), (4, "\r\n")]
            .iter()
            .filter(|(bit, _)| self.seen & bit != 0)
            .map(|(_, s)| Value::text((*s).into()))
            .collect();
        match items.len() {
            0 => Value::None,
            1 => items.pop().unwrap(),
            _ => Value::Tuple(items),
        }
    }
    fn method(&mut self, name: &str, args: &[Value]) -> Result<Value, String> {
        if name == "close" && args.is_empty() {
            self.closed = true;
            self.data = Vec::new();
            return Ok(Value::None);
        }
        if self.closed {
            return Err("ValueError: I/O operation on closed file".into());
        }
        let as_int = |n: usize| Value::Int(n.to_string());
        match (name, args) {
            ("write", [v]) => self.write(string_value(v)?),
            ("getvalue", []) => Ok(Value::text(self.data.iter().collect())),
            ("tell", []) => Ok(as_int(self.pos)),
            ("flush", []) => Ok(Value::None),
            ("readable" | "writable" | "seekable", []) => Ok(Value::Bool(true)),
            ("isatty", []) => Ok(Value::Bool(false)),
            ("fileno", []) => Err("UnsupportedOperation: fileno".into()),
            ("seek", [v]) | ("seek", [v, _]) => {
                let offset = io_integer(v)?;
                let whence = args.get(1).map(io_integer).transpose()?.unwrap_or(0);
                self.pos = match (whence, offset) {
                    (0, n) if n >= 0 => n as usize,
                    (0, _) => return Err("ValueError: Negative seek position".into()),
                    (1, 0) => self.pos,
                    (2, 0) => self.data.len(),
                    (1 | 2, _) => return Err("OSError: Can't do nonzero cur-relative seeks".into()),
                    _ => return Err("ValueError: Invalid whence".into()),
                };
                Ok(as_int(self.pos))
            }
            ("truncate", []) | ("truncate", [_]) => {
                let n = match args.first() {
                    None | Some(Value::None) => self.pos,
                    Some(v) => io_integer(v)?
                        .try_into()
                        .map_err(|_| "ValueError: Negative size value")?,
                };
                self.data.truncate(n);
                Ok(as_int(n))
            }
            ("read" | "readline", []) | ("read" | "readline", [_]) => {
                let size = match args.first() {
                    None | Some(Value::None) => -1,
                    Some(v) => io_integer(v)?,
                };
                let start = self.pos.min(self.data.len());
                let mut end = self.data.len();
                if size >= 0 {
                    end = end.min(start.saturating_add(size as usize));
                }
                if name == "readline" {
                    let data = &self.data[start..end];
                    let len = match self.newline.as_deref() {
                        Some("\r\n") => data
                            .windows(2)
                            .position(|w| w == ['\r', '\n'])
                            .map(|i| i + 2),
                        Some("") => data.iter().position(|c| matches!(c, '\r' | '\n')).map(|i| {
                            i + 1 + usize::from(data[i] == '\r' && data.get(i + 1) == Some(&'\n'))
                        }),
                        other => data
                            .iter()
                            .position(|&c| c == if other == Some("\r") { '\r' } else { '\n' })
                            .map(|i| i + 1),
                    };
                    if let Some(n) = len {
                        end = start + n;
                    }
                }
                self.pos = self.pos.max(end);
                Ok(Value::text(self.data[start..end].iter().collect()))
            }
            _ => Err(format!("TypeError: invalid arguments for StringIO.{name}")),
        }
    }
}
