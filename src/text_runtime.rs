fn py_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}
fn text_value(v: &Value) -> Option<&str> {
    match v {
        Value::Str(s) => Some(s),
        Value::EnumMember(spec, index) if spec.string => Some(spec.members[*index].1),
        _ => None,
    }
}
fn string_value(v: &Value) -> Result<&str, String> {
    text_value(v).ok_or_else(|| "TypeError: expected str".into())
}
fn ssize(v: &Value) -> Result<isize, String> {
    let n = v.number().ok_or("TypeError: integer argument required")?;
    Ok(n.parse().unwrap_or(if n.starts_with('-') {
        isize::MIN
    } else {
        isize::MAX
    }))
}
fn py_split(
    text: &str,
    sep: Option<&str>,
    count: isize,
    right: bool,
) -> Result<Vec<String>, String> {
    let limit = if count < 0 {
        usize::MAX
    } else {
        count as usize + 1
    };
    if let Some(sep) = sep {
        if sep.is_empty() {
            return Err("ValueError: empty separator".into());
        }
        if right {
            let mut words: Vec<_> = text.rsplitn(limit, sep).map(str::to_owned).collect();
            words.reverse();
            return Ok(words);
        }
        return Ok(text.splitn(limit, sep).map(str::to_owned).collect());
    }
    let mut rest = text;
    let mut words = Vec::new();
    while words.len() < limit {
        rest = if right {
            rest.trim_end_matches(py_space)
        } else {
            rest.trim_start_matches(py_space)
        };
        if rest.is_empty() {
            break;
        }
        if words.len() + 1 == limit {
            words.push(rest.to_owned());
            break;
        }
        if right {
            let i = rest
                .rfind(py_space)
                .map_or(0, |i| i + rest[i..].chars().next().unwrap().len_utf8());
            words.push(rest[i..].to_owned());
            rest = &rest[..i];
        } else {
            let i = rest.find(py_space).unwrap_or(rest.len());
            words.push(rest[..i].to_owned());
            rest = &rest[i..];
        }
    }
    if right {
        words.reverse();
    }
    Ok(words)
}
impl Value {
    fn capitalize_string(self) -> Result<Value, String> {
        if !matches!(self, Self::Str(_)) {
            return Err("TypeError: descriptor 'capitalize' requires a str object".into());
        }
        self.method("capitalize", Vec::new())
    }

    fn method(self, name: &str, args: Vec<Self>) -> Result<Self, String> {
        if let Self::EnumMember(spec, index) = &self {
            if spec.string {
                return Self::text(spec.members[*index].1.into()).method(name, args);
            }
        }
        if let Self::Deque(q) = &self {
            return q.call(name, args);
        }
        if let (Self::Str(text), "encode") = (&self, name) {
            if args.len() > 2 {
                return Err("TypeError: encode takes at most two arguments".into());
            }
            let encoding = args
                .first()
                .map(string_value)
                .transpose()?
                .unwrap_or("utf-8");
            if encoding.contains('\0')
                || args
                    .get(1)
                    .map(string_value)
                    .transpose()?
                    .is_some_and(|v| v.contains('\0'))
            {
                return Err("ValueError: embedded null character".into());
            }
            if matches!(encoding_key(encoding).as_str(), "utf8" | "utf_8" | "u8") {
                return Ok(Self::Bytes(text.as_bytes().to_vec()));
            }
            let single_byte = match encoding_key(encoding).as_str() {
                "latin1" | "latin_1" | "iso8859_1" | "iso_8859_1" => Some(("latin-1", 256)),
                "ascii" | "us_ascii" => Some(("ascii", 128)),
                _ => None,
            };
            if let Some((codec, limit)) = single_byte {
                let errors = args
                    .get(1)
                    .map(string_value)
                    .transpose()?
                    .unwrap_or("strict");
                let mut bytes = Vec::with_capacity(text.len());
                for (index, ch) in text.chars().enumerate() {
                    if u32::from(ch) < limit {
                        bytes.push(ch as u8);
                    } else {
                        match errors {
                            "replace" => bytes.push(b'?'),
                            "ignore" => (),
                            "strict" => return Err(format!("UnicodeEncodeError: '{codec}' codec can't encode character at position {index}: ordinal not in range({limit})")),
                            _ => return Err(format!("UnsupportedOperation: str.encode with error handler {errors}")),
                        }
                    }
                }
                return Ok(Self::Bytes(bytes));
            }
            return Err(format!(
                "UnsupportedOperation: str.encode with encoding {encoding}"
            ));
        }
        if let (Self::ByteArray(bytes), "copy", []) = (&self, name, args.as_slice()) {
            return Ok(Self::ByteArray(std::rc::Rc::new(std::cell::RefCell::new(
                bytes.borrow().clone(),
            ))));
        }
        if let (Self::Set(false, items), "copy", []) = (&self, name, args.as_slice()) {
            return Ok(Self::Set(
                false,
                std::rc::Rc::new(std::cell::RefCell::new(items.borrow().clone())),
            ));
        }
        if let Self::StringIO(buffer) = self {
            return buffer.0.borrow_mut().method(name, &args);
        }
        if let Self::File(file) = self {
            return file.method(name, &args);
        }
        if let Self::Bytes(data) = &self {
            if name == "splitlines" && args.is_empty() {
                let mut lines = Vec::new();
                let mut start = 0;
                let mut i = 0;
                while i < data.len() {
                    if matches!(data[i], b'\r' | b'\n') {
                        lines.push(Value::Bytes(data[start..i].into()));
                        if data[i] == b'\r' && data.get(i + 1) == Some(&b'\n') {
                            i += 1;
                        }
                        start = i + 1;
                    }
                    i += 1;
                }
                if start < data.len() {
                    lines.push(Value::Bytes(data[start..].into()));
                }
                return Ok(Value::list(lines));
            }
        }
        if name == "fileno" && args.is_empty() {
            match self {
                Self::InputStream(_) => return Ok(Self::Int("0".into())),
                Self::OutputStream(stderr, _) => {
                    return Ok(Self::Int(if stderr { "2" } else { "1" }.into()))
                }
                _ => (),
            }
        }
        if let Self::InputStream(binary) = self {
            if name == "isatty" && args.is_empty() {
                return Ok(Self::Bool(std::io::IsTerminal::is_terminal(
                    &std::io::stdin(),
                )));
            }
            if matches!(name, "read" | "readline") && args.len() <= 1 {
                let limit = match args.first() {
                    None | Some(Value::None) => -1,
                    Some(v) => io_integer(v)?,
                };
                if binary && name == "read" && limit < -1 {
                    return Err("ValueError: read length must be non-negative or -1".into());
                }
                let limit = if limit < 0 { u64::MAX } else { limit as u64 };
                let mut stdin = std::io::stdin().lock();
                if !binary {
                    return read_text(&mut stdin, Some("\n"), name == "readline", limit);
                }
                let mut reader = std::io::Read::take(stdin, limit);
                let mut bytes = Vec::new();
                if name == "readline" {
                    std::io::BufRead::read_until(&mut reader, b'\n', &mut bytes)
                } else {
                    std::io::Read::read_to_end(&mut reader, &mut bytes)
                }
                .map_err(file_error)?;
                return Ok(Self::Bytes(bytes));
            }
        }
        if let Self::OutputStream(stderr, binary) = self {
            use std::io::{IsTerminal, Write};
            if name == "isatty" && args.is_empty() {
                return Ok(Self::Bool(if stderr {
                    std::io::stderr().is_terminal()
                } else {
                    std::io::stdout().is_terminal()
                }));
            }
            let mut writer: Box<dyn Write> = if stderr {
                Box::new(std::io::stderr().lock())
            } else {
                Box::new(std::io::stdout().lock())
            };
            return match (name, args.as_slice()) {
                ("write", [Self::Str(text)]) if !binary => writer
                    .write_all(text.as_bytes())
                    .map(|_| Self::Int(text.chars().count().to_string()))
                    .map_err(|e| format!("OSError: {e}")),
                ("write", [Self::Bytes(bytes)]) if binary => writer
                    .write_all(bytes)
                    .map(|_| Self::Int(bytes.len().to_string()))
                    .map_err(|e| format!("OSError: {e}")),
                ("write", [Self::ByteArray(data)]) if binary => {
                    let bytes = data.borrow();
                    writer
                        .write_all(&bytes)
                        .map(|_| Self::Int(bytes.len().to_string()))
                        .map_err(|e| format!("OSError: {e}"))
                }
                ("write", _) => Err("TypeError: invalid stream write argument".into()),
                ("flush", []) => writer
                    .flush()
                    .map(|_| Self::None)
                    .map_err(|e| format!("OSError: {e}")),
                _ => Err("UnsupportedOperation: stream operation or arguments".into()),
            };
        }
        if let Self::Compiled(pattern) = self {
            return pattern.operation(name, &args);
        }
        if let Self::Match(m) = &self {
            return m.method(name, &args);
        }
        if let Self::Pattern(pattern) = self {
            if name == "finditer" && args.len() == 1 {
                let text = string_value(&args[0])?.to_owned();
                return Ok(Self::lazy_iterator(
                    "callable_iterator",
                    Box::new(
                        pattern
                            .matches(text)
                            .map(|m| Ok(Value::Match(std::rc::Rc::new(m)))),
                    ),
                ));
            }
            if name == "split" && (1..=2).contains(&args.len()) {
                return Ok(pattern.split(
                    string_value(&args[0])?.to_owned(),
                    args.get(1).map(ssize).transpose()?.unwrap_or(0),
                ));
            }
            return Err("TypeError: unsupported pattern operation or arguments".into());
        }
        if let Self::List(items, _) = &self {
            match (name, args.as_slice()) {
                ("append", [value]) => return self.append(value.clone()),
                ("reverse", []) => {
                    items.borrow_mut().reverse();
                    return Ok(Self::None);
                }
                ("remove", [v]) => {
                    let index = items
                        .borrow()
                        .iter()
                        .position(|x| equal(x, v))
                        .ok_or("ValueError: list.remove(x): x not in list")?;
                    items.borrow_mut().remove(index);
                    return Ok(Self::None);
                }
                ("insert", [i, v]) => {
                    if v.contains_list(items) {
                        return Err("UnsupportedOperation: cyclic list".into());
                    }
                    let n = ssize(i)?;
                    let len = items.borrow().len() as isize;
                    let index = if n < 0 { (len + n).max(0) } else { n.min(len) };
                    items.borrow_mut().insert(index as usize, v.clone());
                    return Ok(Self::None);
                }
                ("copy", []) => return Ok(Self::list(items.borrow().clone())),
                ("clear", []) => {
                    items.borrow_mut().clear();
                    return Ok(Self::None);
                }
                ("pop", [] | [_]) => {
                    let len = items.borrow().len();
                    let offset = match args.first() {
                        Some(v) => v.offset(len)?,
                        None => len as i128 - 1,
                    };
                    if offset < 0 || offset >= len as i128 {
                        return Err("IndexError: pop index out of range".into());
                    }
                    return Ok(items.borrow_mut().remove(offset as usize));
                }
                _ => (),
            }
        }
        if let Self::Mapping(kind, items) = &self {
            let read_only = *kind == "mappingproxy";
            if read_only || *kind == "dict" {
                match (name, args.as_slice()) {
                    ("items" | "values" | "keys", []) => {
                        return Ok(Self::Mapping(
                            match name {
                                "items" => "dict_items",
                                "keys" => "dict_keys",
                                _ => "dict_values",
                            },
                            std::rc::Rc::new((**items).clone()),
                        ))
                    }
                    ("copy", []) => {
                        return Ok(Self::map_with_options(
                            items.borrow().clone(),
                            items.default_factory.as_ref().map(|f| f.borrow().clone()),
                            items.ordered,
                        ))
                    }
                    ("move_to_end", [key] | [key, _]) if items.ordered && !read_only => {
                        let last = args.get(1).is_none_or(Value::truth);
                        let mut rows = items.borrow_mut();
                        let index = rows
                            .iter()
                            .position(|(k, _)| equal(k, key))
                            .ok_or_else(|| format!("KeyError: {}", key.format_field(true)))?;
                        let pair = rows.remove(index);
                        if last {
                            rows.push(pair);
                        } else {
                            rows.insert(0, pair);
                        }
                        return Ok(Self::None);
                    }
                    ("popitem", [] | [_]) if items.ordered && !read_only => {
                        let mut rows = items.borrow_mut();
                        if rows.is_empty() {
                            return Err("KeyError: dictionary is empty".into());
                        }
                        let index = if args.first().is_none_or(Value::truth) {
                            rows.len() - 1
                        } else {
                            0
                        };
                        let (k, v) = rows.remove(index);
                        return Ok(Self::Tuple(vec![k, v]));
                    }
                    ("clear", []) if !read_only => {
                        items.borrow_mut().clear();
                        return Ok(Self::None);
                    }
                    ("get" | "setdefault" | "pop", [key] | [key, _])
                        if name == "get" || !read_only =>
                    {
                        if !key.hashable() {
                            return Err("TypeError: unhashable key".into());
                        }
                        let position = items.borrow().iter().position(|(k, _)| equal(key, k));
                        if let Some(i) = position {
                            return Ok(if name == "pop" {
                                items.borrow_mut().remove(i).1.clone()
                            } else {
                                items.borrow()[i].1.clone()
                            });
                        }
                        if name == "pop" && args.len() == 1 {
                            return Err(format!("KeyError: {}", key.format_field(true)));
                        }
                        let default = args.get(1).cloned().unwrap_or(Self::None);
                        if name == "setdefault" {
                            self.clone().store_item(key.clone(), default.clone())?
                        }
                        return Ok(default);
                    }
                    ("update", []) if !read_only => return Ok(Self::None),
                    ("update", [source]) if !read_only => {
                        let pairs = match source {
                            Self::Mapping("dict" | "mappingproxy", d) => d
                                .borrow()
                                .iter()
                                .map(|(k, v)| Self::Tuple(vec![k.clone(), v.clone()]))
                                .collect(),
                            v => v.clone().iter_values()?.collect::<Vec<_>>(),
                        };
                        for pair in pairs {
                            let mut kv = pair.unpack(2)?.into_iter();
                            self.clone()
                                .store_item(kv.next().unwrap(), kv.next().unwrap())?
                        }
                        return Ok(Self::None);
                    }
                    _ => (),
                }
            }
        }
        if let Self::Set(false, items) = &self {
            if name == "clear" {
                if !args.is_empty() {
                    return Err("TypeError: set.clear takes no arguments".into());
                }
                items.borrow_mut().clear();
                return Ok(Self::None);
            }
        }
        if matches!(name, "add" | "discard") {
            let Self::Set(false, items) = &self else {
                return Err(format!("AttributeError: missing {name}"));
            };
            let [value]: [Self; 1] = args
                .try_into()
                .map_err(|_| "TypeError: expected one argument")?;
            if name == "add" {
                self.set_insert(value)?
            } else {
                if !value.hashable() && !matches!(value, Self::Set(false, _)) {
                    return Err("TypeError: unhashable set member".into());
                }
                let position = items.borrow().iter().position(|v| equal(v, &value));
                if let Some(i) = position {
                    items.borrow_mut().remove(i);
                }
            }
            return Ok(Self::None);
        }
        if name == "extend" {
            let Self::List(items, _) = self else {
                return Err("AttributeError: missing extend".into());
            };
            let [source]: [Self; 1] = args
                .try_into()
                .map_err(|_| "TypeError: extend requires one argument")?;
            if matches!(&source,Self::List(other,_) if std::rc::Rc::ptr_eq(other,&items)) {
                let copy = items.borrow().clone();
                items.borrow_mut().extend(copy);
            } else {
                for item in source.checked_iter()? {
                    let item = item?;
                    if item.contains_list(&items) {
                        return Err("UnsupportedOperation: cyclic list".into());
                    }
                    items.borrow_mut().push(item);
                }
            }
            return Ok(Self::None);
        }
        let args = args.as_slice();
        if let Self::Calendar(c) = &self {
            return c.method(name, args);
        }
        if let Self::Zone(z) = &self {
            return z.method(name, args);
        }
        if name == "total_seconds" {
            return match (self, args) {
                (Self::Delta(us), []) => {
                    let mag = us.abs();
                    let decimal = format!(
                        "{}{}.{:06}",
                        if us < 0 { "-" } else { "" },
                        mag / 1_000_000,
                        mag % 1_000_000
                    );
                    Ok(Self::Float(
                        decimal.parse().expect("bounded decimal duration"),
                    ))
                }
                (Self::Delta(_), _) => Err("TypeError: total_seconds takes no arguments".into()),
                _ => Err("AttributeError: missing total_seconds".into()),
            };
        }
        if name == "isascii" {
            if !args.is_empty() {
                return Err("TypeError: isascii takes no arguments".into());
            }
            return Ok(Self::Bool(match &self {
                Self::Str(s) => s.is_ascii(),
                Self::Bytes(b) => b.is_ascii(),
                Self::ByteArray(b) => b.borrow().is_ascii(),
                _ => {
                    return Err(format!(
                        "AttributeError: '{}' object has no attribute 'isascii'",
                        self.type_name()
                    ))
                }
            }));
        }
        if name == "join" && matches!(self, Self::Bytes(_) | Self::ByteArray(_)) {
            let [items] = args else {
                return Err("TypeError: join expects one iterable".into());
            };
            let mutable = matches!(self, Self::ByteArray(_));
            let separator = self.into_buffer()?;
            let mut result = Vec::new();
            for (index, item) in items.clone().checked_iter()?.enumerate() {
                if index != 0 {
                    result.extend_from_slice(&separator);
                }
                result.extend(item?.into_buffer()?);
            }
            return Ok(if mutable {
                Self::ByteArray(std::rc::Rc::new(result.into()))
            } else {
                Self::Bytes(result)
            });
        }
        let Self::Str(text) = self else {
            return Err(format!(
                "UnsupportedOperation: {name} on this receiver type"
            ));
        };
        if name == "format" {
            return Ok(Self::text(brace_format(&text, args)?));
        }
        let arity = match name {
            "capitalize" | "casefold" | "isdecimal" | "isdigit" | "isidentifier"
            | "isprintable" | "isspace" | "isupper" | "lower" | "title" | "upper" => 0..=0,
            "expandtabs" | "lstrip" | "rstrip" | "strip" | "splitlines" => 0..=1,
            "split" | "rsplit" => 0..=2,
            "join" | "partition" | "rpartition" => 1..=1,
            "center" | "ljust" | "rjust" => 1..=2,
            "replace" => 2..=3,
            _ => 1..=3,
        };
        if !arity.contains(&args.len()) {
            return Err(format!("TypeError: invalid argument count for {name}"));
        }
        let str_result = match name {
            "expandtabs" => {
                let width = match args.first() {
                    None => 8,
                    Some(v) => i32::try_from(ssize(v)?)
                        .map_err(|_| "OverflowError: tabsize does not fit in a C int")?
                        .max(0) as usize,
                };
                let mut expanded = String::new();
                let mut column = 0usize;
                for c in text.chars() {
                    if c == '\t' {
                        if width != 0 {
                            let count = width - column % width;
                            expanded
                                .try_reserve(count)
                                .map_err(|_| "MemoryError: expanded string is too large")?;
                            expanded.extend(std::iter::repeat_n(' ', count));
                            column = 0;
                        }
                    } else {
                        expanded.push(c);
                        column = if c == '\r' || c == '\n' {
                            0
                        } else {
                            column + 1
                        };
                    }
                }
                expanded
            }
            "isdecimal" => {
                return Ok(Self::Bool(
                    !text.is_empty() && text.chars().all(|c| target_digit(c).is_some()),
                ))
            }
            "upper" => text.to_uppercase(),
            "lower" => text.to_lowercase(),
            "title" | "capitalize" | "casefold" | "isdigit" | "isidentifier" | "isprintable"
            | "isupper" => {
                if !text.is_ascii() {
                    return Err(format!(
                        "UnsupportedOperation: Unicode classification for {name}"
                    ));
                }
                match name {
                    "title" | "capitalize" => {
                        let mut initial = true;
                        text.chars()
                            .map(|c| {
                                let value = if initial {
                                    c.to_ascii_uppercase()
                                } else {
                                    c.to_ascii_lowercase()
                                };
                                initial = name == "title" && !c.is_ascii_alphabetic();
                                value
                            })
                            .collect()
                    }
                    "casefold" => text.to_ascii_lowercase(),
                    "isdigit" => {
                        return Ok(Self::Bool(
                            !text.is_empty() && text.bytes().all(|c| c.is_ascii_digit()),
                        ))
                    }
                    "isidentifier" => {
                        return Ok(Self::Bool(
                            text.as_bytes()
                                .first()
                                .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
                                && text.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'),
                        ))
                    }
                    "isupper" => {
                        return Ok(Self::Bool(
                            text.bytes().any(|c| c.is_ascii_uppercase())
                                && !text.bytes().any(|c| c.is_ascii_lowercase()),
                        ))
                    }
                    _ => return Ok(Self::Bool(!text.bytes().any(|c| c.is_ascii_control()))),
                }
            }
            "isspace" => return Ok(Self::Bool(!text.is_empty() && text.chars().all(py_space))),
            "strip" | "lstrip" | "rstrip" => {
                let set = match args.first() {
                    None | Some(Self::None) => None,
                    Some(v) => Some(string_value(v)?),
                };
                let remove = |c| set.map_or_else(|| py_space(c), |s| s.contains(c));
                match name {
                    "strip" => text.trim_matches(remove),
                    "lstrip" => text.trim_start_matches(remove),
                    _ => text.trim_end_matches(remove),
                }
                .into()
            }
            "center" | "ljust" | "rjust" => {
                let width = ssize(&args[0])?.max(0) as usize;
                let fill = match args.get(1) {
                    Some(v) => string_value(v)?,
                    None => " ",
                };
                if fill.chars().count() != 1 {
                    return Err("TypeError: fill character must have length one".into());
                }
                let padding = width.saturating_sub(text.chars().count());
                let left = match name {
                    "ljust" => 0,
                    "rjust" => padding,
                    _ => padding / 2 + (padding & width & 1),
                };
                let bytes = padding
                    .checked_mul(fill.len())
                    .and_then(|p| p.checked_add(text.len()))
                    .ok_or("OverflowError: padded string too large")?;
                let mut result = String::new();
                result
                    .try_reserve_exact(bytes)
                    .map_err(|_| "MemoryError: padded string too large")?;
                for _ in 0..left {
                    result.push_str(fill);
                }
                result.push_str(&text);
                for _ in left..padding {
                    result.push_str(fill);
                }
                result
            }
            "replace" => {
                let old = string_value(&args[0])?;
                let new = string_value(&args[1])?;
                let count = args.get(2).map(ssize).transpose()?.unwrap_or(-1);
                if count < 0 {
                    text.replace(old, new)
                } else {
                    text.replacen(old, new, count as usize)
                }
            }
            "join" => {
                let mut words = args[0].clone().checked_iter()?;
                let Some(first) = words.next().transpose()? else {
                    return Ok(Self::text(String::new()));
                };
                let first_text = string_value(&first)?;
                let Some(second) = words.next().transpose()? else {
                    return Ok(first);
                };
                let mut result = first_text.to_owned();
                result.push_str(&text);
                result.push_str(string_value(&second)?);
                for word in words {
                    result.push_str(&text);
                    result.push_str(string_value(&word?)?);
                }
                result
            }
            "partition" | "rpartition" => {
                let sep = string_value(&args[0])?;
                if sep.is_empty() {
                    return Err("ValueError: empty separator".into());
                }
                let triple = if name == "partition" {
                    text.split_once(sep)
                        .map(|(l, r)| (l, sep, r))
                        .unwrap_or((&text, "", ""))
                } else {
                    text.rsplit_once(sep)
                        .map(|(l, r)| (l, sep, r))
                        .unwrap_or(("", "", &text))
                };
                return Ok(Self::Tuple(
                    [triple.0, triple.1, triple.2]
                        .iter()
                        .map(|s| Self::text(s.to_string()))
                        .collect(),
                ));
            }
            "split" | "rsplit" => {
                let sep = match args.first() {
                    None | Some(Self::None) => None,
                    Some(v) => Some(string_value(v)?),
                };
                let count = args.get(1).map(ssize).transpose()?.unwrap_or(-1);
                return Ok(Self::list(
                    py_split(&text, sep, count, name == "rsplit")?
                        .into_iter()
                        .map(Self::text)
                        .collect(),
                ));
            }
            "splitlines" => {
                let keep = match args.first() {
                    None => false,
                    Some(v) => ssize(v)? != 0,
                };
                let mut lines = Vec::new();
                let mut start = 0;
                let mut chars = text.char_indices().peekable();
                while let Some((i, c)) = chars.next() {
                    if matches!(
                        c,
                        '\n' | '\r'
                            | '\x0b'
                            | '\x0c'
                            | '\x1c'
                            | '\x1d'
                            | '\x1e'
                            | '\u{85}'
                            | '\u{2028}'
                            | '\u{2029}'
                    ) {
                        let mut end = i + c.len_utf8();
                        if c == '\r' && chars.peek().is_some_and(|(_, v)| *v == '\n') {
                            chars.next();
                            end += 1;
                        }
                        lines.push(Self::text(text[start..if keep { end } else { i }].into()));
                        start = end;
                    }
                }
                if start < text.len() {
                    lines.push(Self::text(text[start..].into()));
                }
                return Ok(Self::list(lines));
            }
            "startswith" | "endswith" | "find" | "rfind" | "index" | "rindex" | "count" => {
                let len = text.chars().count() as isize;
                let bound = |v: Option<&Self>, default| -> Result<isize, String> {
                    let i = match v {
                        None | Some(Self::None) => default,
                        Some(v) => ssize(v)?,
                    };
                    Ok(if i < 0 { (i + len).max(0) } else { i })
                };
                let start = bound(args.get(1), 0)?;
                let end = bound(args.get(2), len)?.min(len);
                let valid = start <= end;
                let part: String = if valid {
                    text.chars()
                        .skip(start as usize)
                        .take((end - start) as usize)
                        .collect()
                } else {
                    String::new()
                };
                if name == "startswith" || name == "endswith" {
                    let needles = args[0].sequence().unwrap_or(std::slice::from_ref(&args[0]));
                    for v in needles {
                        let needle = string_value(v)?;
                        if valid
                            && (if name == "startswith" {
                                part.starts_with(needle)
                            } else {
                                part.ends_with(needle)
                            })
                        {
                            return Ok(Self::Bool(true));
                        }
                    }
                    return Ok(Self::Bool(false));
                }
                let needle = string_value(&args[0])?;
                if name == "count" {
                    return Ok(Self::Int(
                        if valid {
                            part.matches(needle).count()
                        } else {
                            0
                        }
                        .to_string(),
                    ));
                }
                let pos = if !valid {
                    None
                } else if name.starts_with('r') {
                    part.rfind(needle)
                } else {
                    part.find(needle)
                };
                if pos.is_none() && name.ends_with("index") {
                    return Err("ValueError: substring not found".into());
                }
                return Ok(Self::Int(
                    pos.map_or(-1, |i| start + part[..i].chars().count() as isize)
                        .to_string(),
                ));
            }
            _ => return Err(format!("UnsupportedOperation: string method {name}")),
        };
        if matches!(
            name,
            "strip" | "lstrip" | "rstrip" | "ljust" | "rjust" | "center"
        ) && str_result == text.as_ref()
        {
            return Ok(Self::Str(text));
        }
        Ok(Self::text(str_result))
    }
}

// Automatic or numeric positional fields; explicit format specs support zero-padded decimals.
fn brace_format(pattern: &str, args: &[Value]) -> Result<String, String> {
    let mut rest = pattern;
    let mut output = String::new();
    let mut next = 0;
    let mut automatic = None;
    while let Some(i) = rest.find(['{', '}']) {
        output.push_str(&rest[..i]);
        rest = &rest[i..];
        let brace = rest.as_bytes()[0];
        if rest.as_bytes().get(1) == Some(&brace) {
            output.push(char::from(brace));
            rest = &rest[2..];
            continue;
        }
        if brace == b'}' {
            return Err("ValueError: single closing brace".into());
        }
        let end = rest
            .find('}')
            .ok_or("ValueError: unmatched opening brace")?;
        let field = &rest[1..end];
        let (key, spec) = field.split_once(':').unwrap_or((field, ""));
        let (key, conversion) = key.split_once('!').unwrap_or((key, ""));
        let auto = key.is_empty();
        if automatic.is_some_and(|v| v != auto) {
            return Err("ValueError: mixed positional field numbering".into());
        }
        automatic = Some(auto);
        let idx = if auto {
            next += 1;
            next - 1
        } else {
            key.parse()
                .map_err(|_| "UnsupportedOperation: named or nested format field")?
        };
        let value = args.get(idx).ok_or("IndexError: format argument missing")?;
        if spec.is_empty() {
            match conversion {
                "" | "s" => output.push_str(&value.to_string()),
                "r" => output.push_str(&value.format_field(true)),
                _ => return Err("ValueError: unknown conversion specifier".into()),
            }
        } else {
            if !conversion.is_empty() {
                return Err("UnsupportedOperation: formatting a converted string".into());
            }
            let digits = spec
                .strip_suffix('d')
                .ok_or("UnsupportedOperation: format specifier")?;
            let width = if digits.is_empty() {
                0
            } else {
                digits
                    .strip_prefix('0')
                    .and_then(|d| d.parse::<usize>().ok())
                    .filter(|n| *n <= 1024)
                    .ok_or("UnsupportedOperation: format width")?
            };
            let n = value
                .number()
                .ok_or("ValueError: decimal format requires integer")?;
            if n.starts_with('-') {
                output.push('-');
            }
            output.push_str(&"0".repeat(width.saturating_sub(n.len())));
            output.push_str(n.trim_start_matches('-'));
        }
        rest = &rest[end + 1..];
    }
    output.push_str(rest);
    Ok(output)
}

fn make_translation(args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() {
        return Err("TypeError: maketrans takes no keywords".into());
    }
    let mut rows = Vec::new();
    let ordinal = |c: char| Value::Int(u32::from(c).to_string());
    match args.pos.as_slice() {
        [Value::Mapping("dict", mapping)] => {
            for (key, value) in mapping.borrow().iter() {
                let key = match key {
                    Value::Str(s) => {
                        let mut chars = s.chars();
                        match (chars.next(), chars.next()) {
                            (Some(c), None) => ordinal(c),
                            _ => return Err(
                                "ValueError: string keys in translate table must be of length 1"
                                    .into(),
                            ),
                        }
                    }
                    integer if integer.number().is_some() => integer.clone(),
                    _ => {
                        return Err(
                            "TypeError: keys in translate table must be strings or integers".into(),
                        )
                    }
                };
                Value::map_put(&mut rows, key, value.clone());
            }
        }
        [Value::Str(from), Value::Str(to), rest @ ..] if rest.len() <= 1 => {
            if from.chars().count() != to.chars().count() {
                return Err(
                    "ValueError: the first two maketrans arguments must have equal length".into(),
                );
            }
            for (a, b) in from.chars().zip(to.chars()) {
                Value::map_put(&mut rows, ordinal(a), ordinal(b));
            }
            if let [extra] = rest {
                let Value::Str(delete) = extra else {
                    return Err("TypeError: maketrans argument 3 must be str".into());
                };
                for c in delete.chars() {
                    Value::map_put(&mut rows, ordinal(c), Value::None);
                }
            }
        }
        _ => return Err("TypeError: expected a dict or two or three strings for maketrans".into()),
    }
    Ok(Value::from_map_rows(rows))
}
