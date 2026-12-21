fn array_operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [Value::Instance(obj), Value::Str(op), rest @ ..] = args.pos.as_slice() else {
        return Err("TypeError: expected array instance".into());
    };
    if let ("init", [value]) = (op.as_ref(), rest) {
        let Value::Str(code) = value else {
            return Err("TypeError: typecode must be a unicode character".into());
        };
        let mut chars = code.chars();
        let code = chars
            .next()
            .filter(|_| chars.next().is_none())
            .ok_or("TypeError: typecode must be a unicode character")?;
        if !"bBuhHiIlLqQfd".contains(code) {
            return Err("ValueError: bad typecode".into());
        }
        let width = StructLayout::parse(&Value::text(
            (if code == 'u' { 'I' } else { code }).to_string(),
        ))?
        .size;
        *obj.5.borrow_mut() = Some(Box::new(NativeArray {
            code,
            width,
            bytes: Vec::new(),
        }));
        return Ok(Value::None);
    }
    let (code, width) = {
        let slot = obj.5.borrow();
        let array = slot
            .as_deref()
            .and_then(|v| v.downcast_ref::<NativeArray>())
            .ok_or("TypeError: uninitialized array")?;
        (array.code, array.width)
    };
    // User-defined __index__ and buffer copies must finish before borrowing the destination.
    let index = match (op.as_ref(), rest) {
        ("get" | "set", [key, ..]) if key.number().is_none() => Some(
            key.integer_method("__index__", state)?
                .ok_or("TypeError: array indices must be integers")?,
        ),
        ("get" | "set", [key, ..]) => Some(key.clone()),
        _ => None,
    };
    let packed = match (op.as_ref(), rest) {
        ("frombytes", [buffer]) => {
            let bytes = buffer.clone().into_buffer()?;
            if bytes.len() % width != 0 {
                return Err("ValueError: bytes length not a multiple of item size".into());
            }
            bytes
        }
        ("append", [value]) | ("set", [_, value]) if code == 'u' => {
            let Value::Str(s) = value else {
                return Err("TypeError: array item must be unicode character".into());
            };
            let mut chars = s.chars();
            let ch = chars
                .next()
                .filter(|_| chars.next().is_none())
                .ok_or("TypeError: array item must be unicode character")?;
            u32::from(ch).to_ne_bytes().to_vec()
        }
        ("append", [value]) | ("set", [_, value]) => {
            let layout = StructLayout::parse(&Value::text(code.to_string()))?;
            match layout.pack(state, std::slice::from_ref(value)) {
                Ok(Value::Bytes(bytes)) => bytes,
                Err(PyError::Native(message, _)) if message.contains("format requires") => {
                    return Err("OverflowError: array item out of range".into())
                }
                Err(PyError::Native(message, _))
                    if message.contains("required argument is not an integer") =>
                {
                    return Err("TypeError: integer required".into())
                }
                Err(err) => return Err(err),
                _ => unreachable!(),
            }
        }
        _ => Vec::new(),
    };
    let mut slot = obj.5.borrow_mut();
    let a = slot
        .as_deref_mut()
        .and_then(|v| v.downcast_mut::<NativeArray>())
        .ok_or("TypeError: uninitialized array")?;
    let len = a.bytes.len() / width;
    let integer = |n: usize| Value::Int(n.to_string());
    match op.as_ref() {
        "code" => Ok(Value::text(code.to_string())),
        "width" => Ok(integer(width)),
        "len" => Ok(integer(len)),
        "tobytes" => Ok(Value::Bytes(a.bytes.clone())),
        "frombytes" | "append" => {
            a.bytes.extend(packed);
            Ok(Value::None)
        }
        "get" | "set" => {
            let i = usize::try_from(index.unwrap().offset(len)?)
                .ok()
                .filter(|i| *i < len)
                .ok_or("IndexError: array index out of range")?;
            let field = &mut a.bytes[i * width..(i + 1) * width];
            if op.as_ref() == "set" {
                field.copy_from_slice(&packed);
                return Ok(Value::None);
            }
            if code == 'u' {
                let ch = char::from_u32(u32::from_ne_bytes((&*field).try_into().unwrap()))
                    .ok_or("ValueError: invalid Unicode code point")?;
                return Ok(Value::text(ch.to_string()));
            }
            let layout = StructLayout::parse(&Value::text(code.to_string()))?;
            let Value::Tuple(mut values) = layout.unpack(field)? else {
                unreachable!()
            };
            Ok(values.remove(0))
        }
        _ => Err("TypeError: invalid array operation".into()),
    }
}
