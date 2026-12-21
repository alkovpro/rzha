// Precompute field offsets, repeats and native alignment at Struct construction.
struct StructField {
    code: u8,
    offset: usize,
    count: usize,
    width: usize,
}
struct StructLayout {
    format: String,
    little: bool,
    size: usize,
    items: usize,
    fields: Vec<StructField>,
}
impl StructLayout {
    fn parse(format: &Value) -> Result<Self, String> {
        let bytes = match format {
            Value::Bytes(b) => b.as_slice(),
            Value::Str(s) => s.as_bytes(),
            _ => return Err("TypeError: Struct() argument 1 must be a str or bytes object".into()),
        };
        if bytes.contains(&0) {
            return Err("struct.error: embedded null character".into());
        }
        let mut pos = 0;
        let (native, little) = match bytes.first() {
            Some(b'<' | b'>' | b'!' | b'=' | b'@') => {
                pos = 1;
                (
                    bytes[0] == b'@',
                    match bytes[0] {
                        b'<' => true,
                        b'>' | b'!' => false,
                        _ => cfg!(target_endian = "little"),
                    },
                )
            }
            _ => (true, cfg!(target_endian = "little")),
        };
        let mut size = 0usize;
        let mut items = 0usize;
        let mut fields = Vec::new();
        let overflow = "struct.error: total struct size too long";
        while pos < bytes.len() {
            if bytes[pos].is_ascii_whitespace() {
                pos += 1;
                continue;
            }
            let mut count = None;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                count = Some(
                    count
                        .unwrap_or(0usize)
                        .checked_mul(10)
                        .and_then(|n| n.checked_add(usize::from(bytes[pos] - b'0')))
                        .filter(|n| *n <= isize::MAX as usize)
                        .ok_or(overflow)?,
                );
                pos += 1;
            }
            let code = *bytes
                .get(pos)
                .ok_or("struct.error: repeat count given without format specifier")?;
            pos += 1;
            let n = count.unwrap_or(1);
            let (width, align) = match code {
                b'x' | b'c' | b'b' | b'B' | b'?' | b's' | b'p' => (1, 1),
                b'h' | b'H' => (2, std::mem::align_of::<i16>()),
                b'i' | b'I' | b'f' => (4, std::mem::align_of::<i32>()),
                b'l' | b'L' if native => (
                    std::mem::size_of::<std::ffi::c_long>(),
                    std::mem::align_of::<std::ffi::c_long>(),
                ),
                b'l' | b'L' => (4, 1),
                b'q' | b'Q' | b'd' => (8, std::mem::align_of::<i64>()),
                b'n' | b'N' | b'P' if native => {
                    (std::mem::size_of::<usize>(), std::mem::align_of::<usize>())
                }
                b'e' => return Err("UnsupportedOperation: half-precision struct fields".into()),
                _ => return Err("struct.error: bad char in struct format".into()),
            };
            let aligned = if native {
                size.checked_next_multiple_of(align).ok_or(overflow)?
            } else {
                size
            };
            size = n
                .checked_mul(width)
                .and_then(|sz| aligned.checked_add(sz))
                .filter(|s| *s <= isize::MAX as usize)
                .ok_or(overflow)?;
            items = items
                .checked_add(match code {
                    b'x' => 0,
                    b's' | b'p' => 1,
                    _ => n,
                })
                .ok_or(overflow)?;
            fields.push(StructField {
                code,
                offset: aligned,
                count: n,
                width,
            });
        }
        Ok(Self {
            format: String::from_utf8(bytes.to_vec())
                .map_err(|_| "struct.error: bad char in struct format")?,
            little,
            size,
            items,
            fields,
        })
    }
    fn pack(&self, state: &State, args: &[Value]) -> Result<Value, PyError> {
        if args.len() != self.items {
            return Err(format!(
                "struct.error: pack expected {} items for packing (got {})",
                self.items,
                args.len()
            )
            .into());
        }
        let mut out = Vec::new();
        out.try_reserve_exact(self.size)
            .map_err(|_| "MemoryError: unable to allocate struct buffer")?;
        out.resize(self.size, 0);
        let mut args = args.iter();
        for field in &self.fields {
            let StructField {
                code,
                offset,
                count,
                width,
            } = *field;
            let dst = &mut out[offset..offset + count * width];
            match code {
                b'x' => continue,
                b's' | b'p' => {
                    let value = args.next().unwrap();
                    let copy = |b: &[u8], dst: &mut [u8]| {
                        let start = usize::from(code == b'p');
                        if dst.len() < start {
                            return;
                        }
                        let n = b.len().min(dst.len() - start);
                        if start == 1 {
                            dst[0] = n.min(255) as u8
                        }
                        dst[start..start + n].copy_from_slice(&b[..n])
                    };
                    match value {
                        Value::Bytes(b) => copy(b, dst),
                        Value::ByteArray(b) => copy(&b.borrow(), dst),
                        _ => {
                            return Err(format!(
                                "struct.error: argument for '{}' must be a bytes object",
                                char::from(code)
                            )
                            .into())
                        }
                    };
                }
                _ => {
                    for chunk in dst.chunks_exact_mut(width) {
                        let arg = args.next().unwrap();
                        let bits = match code {
                            b'c' => {
                                let Value::Bytes(b) = arg else {
                                    return Err("struct.error: char format requires a bytes object of length 1".into());
                                };
                                if b.len() != 1 {
                                    return Err("struct.error: char format requires a bytes object of length 1".into());
                                }
                                u64::from(b[0])
                            }
                            b'?' => u64::from(arg.truth()),
                            b'f' => (arg.as_float()? as f32).to_bits().into(),
                            b'd' => arg.as_float()?.to_bits(),
                            _ => {
                                let integer = if arg.number().is_some() {
                                    arg.clone()
                                } else {
                                    arg.integer_method("__index__", state)?.ok_or(
                                        "struct.error: required argument is not an integer",
                                    )?
                                };
                                let signed = code.is_ascii_lowercase();
                                let min = if signed || code == b'P' {
                                    -(1i128 << (width * 8 - 1))
                                } else {
                                    0
                                };
                                let max = (1i128 << (width * 8 - usize::from(signed))) - 1;
                                let n=integer.number().unwrap().parse::<i128>().ok().filter(|n|*n>=min && *n<=max).ok_or_else(||format!("struct.error: '{}' format requires {min} <= number <= {max}",char::from(code)))?;
                                n as u64
                            }
                        };
                        if self.little {
                            chunk.copy_from_slice(&bits.to_le_bytes()[..width])
                        } else {
                            chunk.copy_from_slice(&bits.to_be_bytes()[8 - width..])
                        }
                    }
                }
            }
        }
        Ok(Value::Bytes(out))
    }
    fn unpack_from(&self, data: &[u8], offset: isize) -> Result<Value, PyError> {
        let start = if offset < 0 {
            data.len()
                .checked_sub(offset.unsigned_abs())
                .ok_or_else(|| {
                    format!(
                        "struct.error: offset {offset} out of range for {}-byte buffer",
                        data.len()
                    )
                })?
        } else {
            offset as usize
        };
        let stop = start + self.size;
        let slice=data.get(start..stop).ok_or_else(|| if offset < 0 {
            format!("struct.error: not enough data to unpack {} bytes at offset {offset}",self.size)
        } else {
            format!("struct.error: unpack_from requires a buffer of at least {stop} bytes for unpacking {} bytes at offset {offset} (actual buffer size is {})",self.size,data.len())
        })?;
        self.unpack(slice)
    }
    fn unpack(&self, data: &[u8]) -> Result<Value, PyError> {
        if self.size != data.len() {
            return Err(format!(
                "struct.error: unpack requires a buffer of {} bytes",
                self.size
            )
            .into());
        }
        let mut values = Vec::with_capacity(self.items);
        for field in &self.fields {
            let StructField {
                code,
                offset,
                count,
                width,
            } = *field;
            let src = &data[offset..offset + count * width];
            match code {
                b'x' => continue,
                b's' => values.push(Value::Bytes(src.to_vec())),
                b'p' => values.push(Value::Bytes(if src.is_empty() {
                    vec![]
                } else {
                    src[1..1 + usize::from(src[0]).min(src.len() - 1)].to_vec()
                })),
                _ => {
                    for chunk in src.chunks_exact(width) {
                        let mut bits = [0u8; 8];
                        let number = if self.little {
                            bits[..width].copy_from_slice(chunk);
                            u64::from_le_bytes(bits)
                        } else {
                            bits[8 - width..].copy_from_slice(chunk);
                            u64::from_be_bytes(bits)
                        };
                        values.push(match code {
                            b'c' => Value::Bytes(chunk.to_vec()),
                            b'?' => Value::Bool(number != 0),
                            b'f' => Value::Float(f64::from(f32::from_bits(number as u32))),
                            b'd' => Value::Float(f64::from_bits(number)),
                            _ if code.is_ascii_lowercase() => {
                                let shift = 64 - width * 8;
                                Value::Int((((number << shift) as i64) >> shift).to_string())
                            }
                            _ => Value::Int(number.to_string()),
                        })
                    }
                }
            }
        }
        Ok(Value::Tuple(values))
    }
}
fn struct_operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [Value::Instance(obj), Value::Str(op), params @ ..] = args.pos.as_slice() else {
        return Err("TypeError: expected Struct instance".into());
    };
    let execute = || -> Result<Value, PyError> {
        if let ("init", [format]) = (op.as_ref(), params) {
            *obj.5.borrow_mut() = Some(Box::new(std::rc::Rc::new(StructLayout::parse(format)?)));
            return Ok(Value::None);
        }
        let layout = obj
            .5
            .borrow()
            .as_deref()
            .and_then(|v| v.downcast_ref::<std::rc::Rc<StructLayout>>())
            .cloned()
            .ok_or("TypeError: uninitialized Struct")?;
        match (op.as_ref(), params) {
            ("format", []) => Ok(Value::text(layout.format.clone())),
            ("size", []) => Ok(Value::Int(layout.size.to_string())),
            ("pack", [Value::Tuple(items)]) => layout.pack(state, items),
            ("unpack_from", [buffer, offset]) => {
                let converted;
                let index = if let Some(n) = offset.number() {
                    n
                } else {
                    converted = offset
                        .integer_method("__index__", state)?
                        .ok_or("TypeError: offset must be an integer")?;
                    converted
                        .number()
                        .ok_or("TypeError: __index__ must return an integer")?
                }
                .parse::<isize>()
                .map_err(|_| "OverflowError: Python int too large to convert to C ssize_t")?;
                match buffer {
                    Value::Bytes(b) => layout.unpack_from(b, index),
                    Value::ByteArray(b) => layout.unpack_from(&b.borrow(), index),
                    Value::Instance(_) => layout.unpack_from(&buffer.clone().into_buffer()?, index),
                    _ => Err("TypeError: a bytes-like object is required".into()),
                }
            }
            ("unpack", [Value::Bytes(b)]) => layout.unpack(b),
            ("unpack", [Value::ByteArray(b)]) => layout.unpack(&b.borrow()),
            ("unpack", [buffer @ Value::Instance(_)]) => {
                layout.unpack(&buffer.clone().into_buffer()?)
            }
            ("unpack", [_]) => Err("TypeError: a bytes-like object is required".into()),
            _ => Err("TypeError: invalid Struct operation".into()),
        }
    };
    match execute() {
        Err(PyError::Native(message, _)) if message.starts_with("struct.error: ") => {
            let cls = state
                .get("@class:_struct.error")
                .ok_or("RuntimeError: missing struct.error")?;
            Err(PyError::raised(
                cls.new_exception(vec![Value::text(message[14..].into())])?,
            ))
        }
        other => other,
    }
}
