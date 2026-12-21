// RFC 4648 conversion with CPython's strict and permissive padding rules.
const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn base64_encode(input: &[u8], newline: bool) -> Vec<u8> {
    let mut output = Vec::with_capacity(input.len().div_ceil(3) * 4 + usize::from(newline));
    for chunk in input.chunks(3) {
        let word = u32::from(chunk[0]) << 16
            | u32::from(*chunk.get(1).unwrap_or(&0)) << 8
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (i, shift) in [18, 12, 6, 0].iter().enumerate() {
            output.push(if i > chunk.len() {
                b'='
            } else {
                BASE64_ALPHABET[((word >> shift) & 63) as usize]
            });
        }
    }
    if newline {
        output.push(b'\n');
    }
    output
}
fn uu_decode(input: &[u8]) -> Result<Vec<u8>, String> {
    let (&length, mut digits) = input.split_first().unwrap_or((&0, &[]));
    let size = usize::from(length.wrapping_sub(b' ') & 63);
    let mut output = Vec::with_capacity(size);
    let mut bits = 0u32;
    let mut pending = 0;
    while output.len() < size {
        let digit = if let Some((&c, rest)) = digits.split_first() {
            digits = rest;
            match c {
                b' '..=b'`' => (c - b' ') & 63,
                b'\r' | b'\n' => 0,
                _ => return Err("Illegal char".into()),
            }
        } else {
            0
        };
        bits = (bits << 6) | u32::from(digit);
        pending += 6;
        if pending >= 8 {
            pending -= 8;
            output.push((bits >> pending) as u8);
        }
    }
    if digits
        .iter()
        .any(|c| !matches!(c, b' ' | b'`' | b'\n' | b'\r'))
    {
        return Err("Trailing garbage".into());
    }
    Ok(output)
}
fn qp_escape(out: &mut Vec<u8>, byte: u8) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    out.extend_from_slice(&[b'=', HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]]);
}

fn qp_encode(input: &[u8], tabs: bool, text: bool, header: bool) -> Vec<u8> {
    let crlf = input
        .iter()
        .position(|&b| b == b'\n')
        .is_some_and(|i| i > 0 && input[i - 1] == b'\r');
    let newline: &[u8] = if crlf { b"\r\n" } else { b"\n" };
    let mut out = Vec::with_capacity(input.len());
    let mut col = 0;
    let mut bytes = input.iter().copied().peekable();
    while let Some(byte) = bytes.next() {
        let next = bytes.peek().copied();
        if text && (byte == b'\n' || byte == b'\r' && next == Some(b'\n')) {
            if byte == b'\r' {
                bytes.next();
            }
            if let Some(last @ (b' ' | b'\t')) = out.last().copied() {
                out.pop();
                qp_escape(&mut out, last);
            }
            out.extend_from_slice(newline);
            col = 0;
            continue;
        }
        let escape = match byte {
            b'=' | 127..=255 => true,
            b'_' => header,
            b'.' => col == 0 && matches!(next, None | Some(0 | b'\r' | b'\n')),
            b'\r' | b'\n' => !text,
            b'\t' | b' ' => tabs || next.is_none(),
            0..=31 => true,
            _ => false,
        };
        let wrap = if escape {
            col + 3 >= 76
        } else {
            col + 1 >= 76 && !matches!(next, None | Some(b'\n'))
        };
        if wrap {
            out.push(b'=');
            out.extend_from_slice(newline);
            col = 0;
        }
        if escape {
            qp_escape(&mut out, byte);
            col += 3;
        } else {
            out.push(if header && byte == b' ' { b'_' } else { byte });
            col += 1;
        }
    }
    out
}

fn qp_decode(input: &[u8], header: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut bytes = input.iter();
    while let Some(&byte) = bytes.next() {
        if byte != b'=' {
            out.push(if header && byte == b'_' { b' ' } else { byte });
            continue;
        }
        match bytes.as_slice() {
            [] => break,
            [b'\r' | b'\n', ..] => {
                bytes.by_ref().find(|&&c| c == b'\n');
            }
            [b'=', ..] => {
                bytes.next();
                out.push(b'=');
            }
            [hi, lo, ..] if hi.is_ascii_hexdigit() && lo.is_ascii_hexdigit() => {
                let hex = |c: u8| (c as char).to_digit(16).unwrap() as u8;
                out.push(hex(*hi) << 4 | hex(*lo));
                bytes.nth(1);
            }
            _ => out.push(b'='),
        }
    }
    out
}

fn binascii_convert(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [Value::Str(op), value, options @ ..] = args.pos.as_slice() else {
        return Err("TypeError: invalid binary conversion arguments".into());
    };
    let decode = op.ends_with("_decode");
    let flag = |v: &Value| -> Result<bool, PyError> {
        Ok(i32::try_from(bytesio_index(v, state)?)
            .map_err(|_| "OverflowError: Python int too large to convert to C int")?
            != 0)
    };
    let convert = |input: &[u8]| -> Result<Value, PyError> {
        let result = match (op.as_ref(), options) {
            ("base64_encode", [newline]) => Ok(base64_encode(input, newline.truth())),
            ("base64_decode", [strict, excess]) => {
                base64_decode(input, strict.truth(), excess.truth())
            }
            ("qp_encode", [tabs, text, header]) => {
                Ok(qp_encode(input, flag(tabs)?, flag(text)?, flag(header)?))
            }
            ("qp_decode", [header]) => Ok(qp_decode(input, flag(header)?)),
            ("uu_decode", []) => uu_decode(input),
            ("hex_decode", []) => {
                if input.len() % 2 != 0 {
                    Err("Odd-length string".into())
                } else {
                    input
                        .chunks_exact(2)
                        .map(|pair| {
                            let digit = |b: u8| {
                                (b as char)
                                    .to_digit(16)
                                    .ok_or_else(|| "Non-hexadecimal digit found".to_string())
                            };
                            Ok(((digit(pair[0])? << 4) | digit(pair[1])?) as u8)
                        })
                        .collect()
                }
            }
            ("hex_encode", [sep, group, missing]) => {
                let group: i32 = group
                    .number()
                    .ok_or("TypeError: bytes_per_sep must be an integer")?
                    .parse()
                    .map_err(|_| "OverflowError: Python int too large to convert to C int")?;
                let delim = if missing.truth() {
                    None
                } else {
                    Some(match sep {
                        Value::Bytes(b) if b.len() == 1 => b[0],
                        Value::Str(s) if s.chars().count() == 1 => {
                            u8::try_from(s.chars().next().unwrap() as u32)
                                .map_err(|_| "ValueError: sep must be ASCII.")?
                        }
                        Value::Str(_) | Value::Bytes(_) => {
                            return Err("ValueError: sep must be length 1.".into())
                        }
                        Value::None => {
                            return Err("TypeError: object of type 'NoneType' has no len()".into())
                        }
                        _ => return Err("TypeError: sep must be str or bytes.".into()),
                    })
                };
                let hex = b"0123456789abcdef";
                let mut buf = Vec::with_capacity(input.len() * 2);
                for (i, b) in input.iter().enumerate() {
                    if let Some(d) = delim {
                        let offset = if group < 0 { i } else { input.len() - i };
                        if i > 0 && group != 0 && offset % (group.unsigned_abs() as usize) == 0 {
                            buf.push(d)
                        }
                    }
                    buf.push(hex[(b >> 4) as usize]);
                    buf.push(hex[(b & 15) as usize]);
                }
                Ok(buf)
            }
            _ => return Err("TypeError: invalid binary conversion".into()),
        };
        match result {
            Ok(data) => Ok(Value::Bytes(data)),
            Err(message) => {
                let cls = state
                    .get("@class:binascii.Error")
                    .ok_or("RuntimeError: binascii.Error is unavailable")?;
                Err(PyError::raised(
                    cls.new_exception(vec![Value::text(message)])?,
                ))
            }
        }
    };
    match value {
        Value::Bytes(b) => convert(b),
        Value::ByteArray(b) => convert(&b.borrow()),
        Value::Str(s) if decode && s.is_ascii() => convert(s.as_bytes()),
        Value::Str(_) if decode => {
            Err("ValueError: string argument should contain only ASCII characters".into())
        }
        _ if decode => Err(format!(
            "TypeError: argument should be bytes, buffer or ASCII string, not '{}'",
            value.type_name()
        )
        .into()),
        _ => Err(format!(
            "TypeError: a bytes-like object is required, not '{}'",
            value.type_name()
        )
        .into()),
    }
}

fn binascii_hex(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let missing = args.pos.len() < 2 && !args.keywords.iter().any(|(key, _)| key == "sep");
    let mut bound = args.bind(
        &["data", "sep", "bytes_per_sep"],
        3,
        0,
        vec![None, Some(Value::None), Some(Value::Int("1".into()))],
        false,
        false,
    )?;
    bound.insert(0, Value::text("hex_encode".into()));
    bound.push(Value::Bool(missing));
    binascii_convert(
        state,
        CallArgs {
            pos: bound,
            keywords: vec![],
        },
    )
}
