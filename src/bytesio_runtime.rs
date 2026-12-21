#[derive(Default)]
struct BytesBuffer {
    data: Vec<u8>,
    pos: usize,
    closed: bool,
}
fn bytesio_index(value: &Value, state: &State) -> Result<isize, PyError> {
    let converted;
    let digits = if let Some(n) = value.number() {
        n
    } else {
        converted = value
            .integer_method("__index__", state)?
            .ok_or("TypeError: integer argument expected")?;
        converted.number().unwrap()
    };
    digits
        .parse()
        .map_err(|_| "OverflowError: Python int too large to convert to C ssize_t".into())
}
fn bytesio_operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [Value::Instance(obj), Value::Str(op), rest @ ..] = args.pos.as_slice() else {
        return Err("TypeError: expected a BytesIO instance".into());
    };
    if let ("init", [initial]) = (op.as_ref(), rest) {
        let data = match initial {
            Value::None => Vec::new(),
            Value::Bytes(b) => b.clone(),
            Value::ByteArray(b) => b.borrow().clone(),
            _ => return Err("TypeError: a bytes-like object is required".into()),
        };
        *obj.5.borrow_mut() = Some(Box::new(BytesBuffer {
            data,
            ..Default::default()
        }));
        return Ok(Value::None);
    }
    // __index__ may execute Python and reenter or close this stream.
    let offset = match (op.as_ref(), rest) {
        ("seek", [v, _]) => Some(bytesio_index(v, state)?),
        ("truncate" | "read" | "line", [v]) if !matches!(v, Value::None) => {
            Some(bytesio_index(v, state)?)
        }
        _ => None,
    };
    let whence = if let ("seek", [_, v]) = (op.as_ref(), rest) {
        bytesio_index(v, state)?
    } else {
        0
    };
    let mut slot = obj.5.borrow_mut();
    let b = slot
        .as_deref_mut()
        .and_then(|v| v.downcast_mut::<BytesBuffer>())
        .ok_or("ValueError: uninitialized BytesIO")?;
    let integer = |n: usize| Value::Int(n.to_string());
    match op.as_ref() {
        "close" => {
            b.closed = true;
            b.data = Vec::new();
            return Ok(Value::None);
        }
        "closed" => return Ok(Value::Bool(b.closed)),
        _ if b.closed => return Err("ValueError: I/O operation on closed file.".into()),
        _ => (),
    }
    match (op.as_ref(), rest) {
        ("check", []) => Ok(Value::None),
        ("value", []) => Ok(Value::Bytes(b.data.clone())),
        ("tell", []) => Ok(integer(b.pos)),
        ("seek", [_, _]) => {
            let n = offset.unwrap();
            let base = match whence {
                0 if n < 0 => return Err(format!("ValueError: negative seek value {n}").into()),
                0 => 0,
                1 => b.pos,
                2 => b.data.len(),
                _ => {
                    return Err(format!(
                        "ValueError: invalid whence ({whence}, should be 0, 1 or 2)"
                    )
                    .into())
                }
            };
            b.pos = (base as isize)
                .checked_add(n)
                .ok_or("OverflowError: new position too large")?
                .max(0) as usize;
            Ok(integer(b.pos))
        }
        ("truncate", [_]) => {
            let limit = offset.unwrap_or(b.pos as isize);
            if limit < 0 {
                return Err(format!("ValueError: negative size value {limit}").into());
            }
            b.data.truncate(limit as usize);
            Ok(integer(limit as usize))
        }
        ("read" | "line", [_]) => {
            let start = b.pos.min(b.data.len());
            let count = usize::try_from(offset.unwrap_or(-1)).unwrap_or(usize::MAX);
            let mut end = start.saturating_add(count).min(b.data.len());
            if op.as_ref() == "line" {
                if let Some(i) = b.data[start..end].iter().position(|c| *c == b'\n') {
                    end = start + i + 1;
                }
            }
            b.pos += end - start;
            Ok(Value::Bytes(b.data[start..end].to_vec()))
        }
        ("readinto", [Value::ByteArray(dst)]) => {
            let mut dst = dst.borrow_mut();
            let n = dst.len().min(b.data.len().saturating_sub(b.pos));
            if n > 0 {
                dst[..n].copy_from_slice(&b.data[b.pos..b.pos + n]);
                b.pos += n;
            }
            Ok(integer(n))
        }
        ("write", [src]) => {
            let data = src.clone().into_buffer()?;
            let n = data.len();
            if n != 0 {
                let end = b
                    .pos
                    .checked_add(n)
                    .filter(|n| *n <= isize::MAX as usize)
                    .ok_or("OverflowError: new position too large")?;
                if end > b.data.len() {
                    b.data
                        .try_reserve(end - b.data.len())
                        .map_err(|_| "MemoryError: BytesIO too large")?;
                    b.data.resize(end, 0);
                }
                b.data[b.pos..end].copy_from_slice(&data);
                b.pos = end;
            }
            Ok(integer(n))
        }
        _ => Err("TypeError: invalid BytesIO operation or buffer".into()),
    }
}
