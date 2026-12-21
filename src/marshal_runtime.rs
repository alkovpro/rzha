// CPython marshal data records for the Linux 3.11 target. Module execution uses Rust.
mod native_marshal {
    use super::*;
    use std::collections::HashMap;
    use std::rc::Rc;

    // Back-references to tuples and byte strings require copies in this runtime.
    // Bound their expansion before cloning values from a compact input stream.
    fn copy_units(v: &Value) -> usize {
        std::mem::size_of::<Value>().saturating_add(match v {
            Value::Tuple(items) => items
                .iter()
                .fold(0usize, |n, v| n.saturating_add(copy_units(v))),
            Value::Int(n) => n.len(),
            Value::Bytes(b) => b.len(),
            _ => 0,
        })
    }
    enum Input<'a> {
        Bytes(&'a [u8]),
        File {
            file: Value,
            state: &'a State,
            buffer: Vec<u8>,
        },
    }
    struct Reader<'a> {
        input: Input<'a>,
        refs: Vec<Option<Value>>,
        copy_budget: usize,
    }
    impl Reader<'_> {
        fn take(&mut self, n: usize) -> Result<&[u8], PyError> {
            match &mut self.input {
                Input::Bytes(bytes) => {
                    let (head, rest) = bytes
                        .split_at_checked(n)
                        .ok_or("EOFError: marshal data too short")?;
                    *bytes = rest;
                    Ok(head)
                }
                Input::File {
                    file,
                    state,
                    buffer,
                } => {
                    buffer.clear();
                    while buffer.len() < n {
                        let size = (n - buffer.len()).min(65536);
                        let chunk = Rc::new(std::cell::RefCell::new(vec![0; size]));
                        let read = file
                            .clone()
                            .load_attr("readinto", state)?
                            .user_call(state, vec![Value::ByteArray(chunk.clone())])?;
                        let count = bytesio_index(&read, state)?;
                        if count < 0 || count as usize > size {
                            return Err("ValueError: readinto() returned an invalid length".into());
                        }
                        if count as usize != size || chunk.borrow().len() < size {
                            return Err("EOFError: marshal data too short".into());
                        }
                        buffer.extend_from_slice(&chunk.borrow()[..size]);
                    }
                    Ok(buffer)
                }
            }
        }
        fn byte(&mut self) -> Result<u8, PyError> {
            Ok(self.take(1)?[0])
        }
        fn int(&mut self) -> Result<i32, PyError> {
            Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
        }
        fn size(&mut self) -> Result<usize, PyError> {
            usize::try_from(self.int()?)
                .map_err(|_| "ValueError: bad marshal data (size out of range)".into())
        }
        fn long(&mut self) -> Result<Value, PyError> {
            let count = self.int()?;
            let data = self.take(count.unsigned_abs() as usize * 2)?;
            let mut bytes = Vec::new();
            let (mut bits, mut pending) = (0u32, 0u32);
            for (i, chunk) in data.chunks_exact(2).enumerate() {
                let digit = u16::from_le_bytes(chunk.try_into().unwrap());
                if digit >= 32768 || (digit == 0 && i + 1 == data.len() / 2) {
                    return Err("ValueError: bad marshal data (invalid long digit)".into());
                }
                pending |= u32::from(digit) << bits;
                bits += 15;
                while bits >= 8 {
                    bytes.push(pending as u8);
                    pending >>= 8;
                    bits -= 8;
                }
            }
            if bits != 0 {
                bytes.push(pending as u8);
            }
            let value = integer_from_octets(&bytes, true, false);
            Ok(Value::Int(if count < 0 {
                integer_negate(&value)
            } else {
                value
            }))
        }
        fn read(&mut self, depth: usize) -> Result<Value, PyError> {
            let tag = self.byte()?;
            self.record(tag, depth)
        }
        fn record(&mut self, tag: u8, depth: usize) -> Result<Value, PyError> {
            if depth > 256 {
                return Err("ValueError: object too deeply nested to unmarshal".into());
            }
            let kind = tag & 127;
            if kind == b'r' {
                let i = self.size()?;
                let value = self
                    .refs
                    .get(i)
                    .and_then(Option::as_ref)
                    .ok_or("ValueError: bad marshal data (invalid reference)")?;
                self.copy_budget = self.copy_budget.checked_sub(copy_units(value)).ok_or(
                    "MemoryError: marshal reference expansion exceeds the native copy budget",
                )?;
                return Ok(value.clone());
            }
            let slot = if tag & 128 != 0 {
                self.refs.push(None);
                Some(self.refs.len() - 1)
            } else {
                None
            };
            let v = match kind {
                b'N' => Value::None,
                b'F' => Value::Bool(false),
                b'T' => Value::Bool(true),
                b'i' => Value::Int(self.int()?.to_string()),
                b'I' => Value::Int(i64::from_le_bytes(self.take(8)?.try_into().unwrap()).to_string()),
                b'l' => self.long()?,
                b'g' => Value::Float(f64::from_le_bytes(self.take(8)?.try_into().unwrap())),
                b'f' => {
                    let length = self.byte()? as usize;
                    let text = std::str::from_utf8(self.take(length)?).map_err(|_| "ValueError: bad float")?;
                    Value::Float(text.parse().map_err(|_| "ValueError: bad float")?)
                }
                b's' | b'u' | b't' | b'z' | b'Z' | b'a' | b'A' => {
                    let length = if matches!(kind, b'z' | b'Z') { self.byte()? as usize } else { self.size()? };
                    let data = self.take(length)?;
                    if kind == b's' {
                        Value::Bytes(data.to_vec())
                    } else {
                        let text = std::str::from_utf8(data).map_err(|_| "UnicodeDecodeError: invalid UTF-8 in marshal string")?;
                        Value::text(text.into())
                    }
                }
                b'(' | b')' | b'[' | b'<' | b'>' => {
                    let length = if kind == b')' { self.byte()? as usize } else { self.size()? };
                    if matches!(&self.input, Input::Bytes(bytes) if length > bytes.len()) {
                        return Err("EOFError: marshal data too short".into());
                    }
                    if kind == b'[' {
                        let value = Value::list(vec![]);
                        if let Some(i) = slot { self.refs[i] = Some(value.clone()); }
                        for _ in 0..length {
                            value.append(self.read(depth + 1)?)?;
                        }
                        value
                    } else if matches!(kind, b'<' | b'>') {
                        let set = Value::empty_set(kind == b'>');
                        for _ in 0..length { set.set_insert(self.read(depth + 1)?)?; }
                        set
                    } else {
                        let mut values = Vec::new();
                        for _ in 0..length { values.push(self.read(depth + 1)?); }
                        Value::Tuple(values)
                    }
                }
                b'{' => {
                    let value = Value::dictionary(vec![]);
                    if let Some(i) = slot { self.refs[i] = Some(value.clone()); }
                    loop {
                        let key_tag = self.byte()?;
                        if key_tag == b'0' { break; }
                        let key = self.record(key_tag, depth + 1)?;
                        let item = self.read(depth + 1)?;
                        value.clone().store_item(key, item)?;
                    }
                    value
                }
                b'c' => return Err("NotImplementedError: loading marshalled Python code objects requires a linked source module".into()),
                _ => return Err("ValueError: bad marshal data (unknown type code)".into()),
            };
            if let Some(i) = slot {
                self.copy_budget = self.copy_budget.checked_sub(copy_units(&v)).ok_or(
                    "MemoryError: marshal reference expansion exceeds the native copy budget",
                )?;
                self.refs[i] = Some(v.clone());
            }
            Ok(v)
        }
    }

    #[derive(Default)]
    struct Writer {
        out: Vec<u8>,
        refs: HashMap<(u8, usize), i32>,
        version: i32,
    }
    impl Writer {
        fn size(&mut self, n: usize) -> Result<(), String> {
            let n = i32::try_from(n).map_err(|_| "ValueError: object too large to marshal")?;
            self.out.extend(n.to_le_bytes());
            Ok(())
        }
        fn write(&mut self, v: &Value, depth: usize) -> Result<(), String> {
            if depth > 256 {
                return Err("ValueError: object too deeply nested to marshal".into());
            }
            let identity = match v {
                Value::List(items, None) => Some((b'[', Rc::as_ptr(items) as usize)),
                Value::Mapping("dict", items) => Some((b'{', Rc::as_ptr(items) as usize)),
                Value::Set(frozen, items) => Some((
                    if *frozen { b'>' } else { b'<' },
                    Rc::as_ptr(items) as usize,
                )),
                Value::Str(s) => Some((b'u', s.as_ptr() as usize)),
                _ => None,
            };
            let mut flag = 0;
            if let Some(id) = identity.filter(|_| self.version >= 3) {
                if let Some(index) = self.refs.get(&id) {
                    self.out.push(b'r');
                    self.out.extend(index.to_le_bytes());
                    return Ok(());
                }
                let index = i32::try_from(self.refs.len())
                    .map_err(|_| "ValueError: too many marshal references")?;
                self.refs.insert(id, index);
                flag = 128;
            }
            match v {
                Value::None => self.out.push(b'N'),
                Value::Bool(b) => self.out.push(if *b { b'T' } else { b'F' }),
                Value::Int(n) => {
                    if let Ok(i) = n.parse::<i32>() {
                        self.out.push(b'i');
                        self.out.extend(i.to_le_bytes());
                    } else {
                        let magnitude = n.trim_start_matches('-');
                        let bytes =
                            integer_to_octets(magnitude, magnitude.len().div_ceil(2), true, false)?;
                        let mut digits = vec![];
                        let (mut pending, mut bits) = (0u32, 0u32);
                        for b in bytes {
                            pending |= u32::from(b) << bits;
                            bits += 8;
                            if bits >= 15 {
                                digits.push((pending & 32767) as u16);
                                pending >>= 15;
                                bits -= 15;
                            }
                        }
                        if bits > 0 {
                            digits.push(pending as u16);
                        }
                        while digits.last() == Some(&0) {
                            digits.pop();
                        }
                        let count = i32::try_from(digits.len())
                            .map_err(|_| "ValueError: integer too large to marshal")?;
                        self.out.push(b'l');
                        self.out.extend(
                            (if n.starts_with('-') { -count } else { count }).to_le_bytes(),
                        );
                        for d in digits {
                            self.out.extend(d.to_le_bytes());
                        }
                    }
                }
                Value::Float(x) => {
                    self.out.push(b'g');
                    self.out.extend(x.to_le_bytes());
                }
                Value::Str(s) => {
                    self.out.push(b'u' | flag);
                    self.size(s.len())?;
                    self.out.extend(s.as_bytes());
                }
                Value::Bytes(_) | Value::ByteArray(_) => {
                    let b = v.clone().into_buffer()?;
                    self.out.push(b's');
                    self.size(b.len())?;
                    self.out.extend(b);
                }
                Value::Tuple(items) => {
                    self.out.push(b'(');
                    self.size(items.len())?;
                    for x in items {
                        self.write(x, depth + 1)?;
                    }
                }
                Value::List(items, None) => {
                    let items = items.borrow();
                    self.out.push(b'[' | flag);
                    self.size(items.len())?;
                    for x in items.iter() {
                        self.write(x, depth + 1)?;
                    }
                }
                Value::Set(frozen, items) => {
                    let items = items.borrow();
                    self.out.push((if *frozen { b'>' } else { b'<' }) | flag);
                    self.size(items.len())?;
                    for x in items.iter() {
                        self.write(x, depth + 1)?;
                    }
                }
                Value::Mapping("dict", items) => {
                    self.out.push(b'{' | flag);
                    for (k, x) in items.borrow().iter() {
                        self.write(k, depth + 1)?;
                        self.write(x, depth + 1)?;
                    }
                    self.out.push(b'0');
                }
                _ => return Err("ValueError: unmarshallable object".into()),
            }
            Ok(())
        }
    }
    pub(super) fn call(slot: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
        if slot == "@marshal.load" {
            let mut args = args.bind(&["file"], 1, 1, vec![None], false, false)?;
            let file = args.remove(0);
            let sample = file
                .clone()
                .load_attr("read", state)?
                .user_call(state, vec![Value::Int("0".into())])?;
            if !matches!(sample, Value::Bytes(_)) {
                return Err(format!(
                    "TypeError: file.read() returned not bytes but {}",
                    sample.type_name()
                )
                .into());
            }
            state.audit_event("marshal.load", vec![])?;
            return Reader {
                input: Input::File {
                    file,
                    state,
                    buffer: Vec::new(),
                },
                copy_budget: 64 << 20,
                refs: vec![],
            }
            .read(0);
        }
        if slot == "@marshal.loads" {
            let args = args.bind(&["bytes"], 1, 1, vec![None], false, false)?;
            let bytes = args[0].clone().into_buffer()?;
            state.audit_event("marshal.loads", vec![Value::Bytes(bytes.clone())])?;
            return Ok(Reader {
                input: Input::Bytes(&bytes),
                copy_budget: (64usize << 20).saturating_add(bytes.len().saturating_mul(8)),
                refs: vec![],
            }
            .read(0)?);
        }
        let args = args.bind(
            &["value", "version"],
            2,
            2,
            vec![None, Some(Value::Int("4".into()))],
            false,
            false,
        )?;
        let version = args[1]
            .clone()
            .index_int()?
            .number()
            .unwrap()
            .parse::<i32>()
            .map_err(|_| "OverflowError: marshal version out of range")?;
        if !(2..=4).contains(&version) {
            return Err(
                "NotImplementedError: supported marshal write versions are 2 through 4".into(),
            );
        }
        state.audit_event("marshal.dumps", args.clone())?;
        let mut writer = Writer {
            version,
            ..Default::default()
        };
        writer.write(&args[0], 0)?;
        Ok(Value::Bytes(writer.out))
    }
}
