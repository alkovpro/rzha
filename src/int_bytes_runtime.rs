// Decimal magnitudes are unbounded. Process one base-256 digit at a time and
// handle the sign using two's complement in the requested byte order.
fn integer_from_octets(bytes: &[u8], little: bool, signed: bool) -> String {
    let negative =
        signed && (if little { bytes.last() } else { bytes.first() }).is_some_and(|b| b & 128 != 0);
    let mut digits = vec![0u8]; // least significant decimal digit first
    for i in 0..bytes.len() {
        let byte = bytes[if little { bytes.len() - 1 - i } else { i }];
        let mut carry = u16::from(if negative { !byte } else { byte });
        for digit in &mut digits {
            let next = u16::from(*digit) * 256 + carry;
            *digit = (next % 10) as u8;
            carry = next / 10;
        }
        while carry != 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }
    let n: String = digits.iter().rev().map(|d| char::from(b'0' + d)).collect();
    if negative {
        integer_negate(&integer_add(&n, "1"))
    } else {
        n
    }
}
fn integer_to_octets(
    number: &str,
    n: usize,
    little: bool,
    signed: bool,
) -> Result<Vec<u8>, String> {
    let negative = number.starts_with('-');
    if negative && !signed {
        return Err("OverflowError: can't convert negative int to unsigned".into());
    }
    let magnitude = if negative {
        integer_add(&number[1..], "-1")
    } else {
        number.to_owned()
    };
    let mut decimal: Vec<u8> = magnitude.bytes().map(|b| b - b'0').collect();
    let mut start = 0;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(n)
        .map_err(|_| "MemoryError: cannot allocate integer bytes")?;
    for _ in 0..n {
        let mut rem = 0u16;
        for d in &mut decimal[start..] {
            let value = rem * 10 + u16::from(*d);
            *d = (value / 256) as u8;
            rem = value % 256;
        }
        while start < decimal.len() && decimal[start] == 0 {
            start += 1;
        }
        bytes.push(if negative { !(rem as u8) } else { rem as u8 });
        if start == decimal.len() {
            bytes.resize(n, if negative { 255 } else { 0 });
            break;
        }
    }
    if decimal[start..].iter().any(|d| *d != 0)
        || signed && bytes.last().is_some_and(|b| (b & 128 != 0) != negative)
    {
        return Err("OverflowError: int too big to convert".into());
    }
    if !little {
        bytes.reverse()
    }
    Ok(bytes)
}
fn integer_byteorder(value: &Value) -> Result<bool, PyError> {
    match value {
        Value::Str(s) if s.as_ref() == "little" => Ok(true),
        Value::Str(s) if s.as_ref() == "big" => Ok(false),
        Value::Str(_) => Err("ValueError: byteorder must be either 'little' or 'big'".into()),
        _ => Err("TypeError: byteorder must be a string".into()),
    }
}
fn integer_bytes_call(slot: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
    if slot == "@int.bit_length" {
        let values = args.bind(&["self"], 1, 1, vec![None], false, false)?;
        let magnitude = values[0]
            .number()
            .ok_or("TypeError: bit_length requires an integer")?
            .trim_start_matches('-');
        let bits = if let Ok(n) = magnitude.parse::<u128>() {
            (u128::BITS - n.leading_zeros()) as usize
        } else {
            // Two decimal digits fit in one byte. The last nonzero octet
            // gives the exact bit count even for integers beyond a machine word.
            let bytes = integer_to_octets(magnitude, magnitude.len().div_ceil(2), true, false)?;
            let i = bytes.iter().rposition(|b| *b != 0).unwrap();
            i * 8 + (8 - bytes[i].leading_zeros()) as usize
        };
        return Ok(Value::Int(bits.to_string()));
    }
    let order = Some(Value::text("big".into()));
    let flag = Some(Value::Bool(false));
    if slot == "@int.to_bytes" {
        let a = args.bind(
            &["self", "length", "byteorder", "signed"],
            3,
            1,
            vec![None, Some(Value::Int("1".into())), order, flag],
            false,
            false,
        )?;
        let num = a[0]
            .number()
            .ok_or("TypeError: to_bytes requires an integer")?;
        let len = if a[1].number().is_some() {
            a[1].clone()
        } else {
            a[1].integer_method("__index__", state)?
                .ok_or("TypeError: length must be an integer")?
        };
        let n: isize = len
            .number()
            .unwrap()
            .parse()
            .map_err(|_| "OverflowError: Python int too large to convert to C ssize_t")?;
        if n < 0 {
            return Err("ValueError: length argument must be non-negative".into());
        }
        return Ok(Value::Bytes(integer_to_octets(
            num,
            n as usize,
            integer_byteorder(&a[2])?,
            a[3].truth(),
        )?));
    }
    let a = args.bind(
        &["cls", "bytes", "byteorder", "signed"],
        3,
        1,
        vec![None, None, order, flag],
        false,
        false,
    )?;
    let little = integer_byteorder(&a[2])?;
    let number = match &a[1] {
        Value::Bytes(bytes) => integer_from_octets(bytes, little, a[3].truth()),
        Value::ByteArray(bytes) => integer_from_octets(&bytes.borrow(), little, a[3].truth()),
        v => {
            let mut bytes = Vec::new();
            let it = v.clone().iter_in(state)?;
            loop {
                let item = match it.clone().next_in(state, None) {
                    Ok(v) => v,
                    Err(e) if e.matches_kind("StopIteration") => break,
                    Err(e) => return Err(e),
                };
                let value = if item.number().is_some() {
                    item
                } else {
                    item.integer_method("__index__", state)?
                        .ok_or("TypeError: integer required")?
                };
                bytes.push(
                    value
                        .number()
                        .unwrap()
                        .parse()
                        .map_err(|_| "ValueError: bytes must be in range(0, 256)")?,
                );
            }
            integer_from_octets(&bytes, little, a[3].truth())
        }
    };
    Ok(if matches!(a[0], Value::BuiltinType("bool")) {
        Value::Bool(number != "0")
    } else {
        Value::Int(number)
    })
}

fn bytes_from_hex(args: CallArgs) -> Result<Value, PyError> {
    let [Value::BuiltinType(kind), input] = args.pos.as_slice() else {
        return Err("TypeError: fromhex() takes exactly one argument".into());
    };
    if !args.keywords.is_empty() {
        return Err("TypeError: fromhex() takes no keyword arguments".into());
    }
    let Value::Str(text) = input else {
        return Err(format!(
            "TypeError: fromhex() argument must be str, not {}",
            input.type_name()
        )
        .into());
    };
    let invalid = |offset| {
        format!("ValueError: non-hexadecimal number found in fromhex() arg at position {offset}")
    };
    if let Some(offset) = text.bytes().position(|c| !c.is_ascii()) {
        return Err(invalid(offset).into());
    }
    let raw = text.as_bytes();
    let mut offset = 0;
    let mut bytes = Vec::with_capacity(raw.len() / 2);
    while offset < raw.len() {
        if matches!(raw[offset], b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c) {
            offset += 1;
            continue;
        }
        let digit = |i: usize| {
            raw.get(i)
                .and_then(|b| (*b as char).to_digit(16))
                .ok_or_else(|| invalid(i))
        };
        bytes.push(((digit(offset)? << 4) | digit(offset + 1)?) as u8);
        offset += 2;
    }
    Ok(if *kind == "bytearray" {
        Value::ByteArray(std::rc::Rc::new(bytes.into()))
    } else {
        Value::Bytes(bytes)
    })
}

fn ratio_float(n: &str, d: &str) -> Result<f64, String> {
    use std::cmp::Ordering;
    if d == "0" {
        return Err("ZeroDivisionError: division by zero".into());
    }
    let negative = n.starts_with('-') != d.starts_with('-');
    let (n, d) = (n.trim_start_matches('-'), d.trim_start_matches('-'));
    let sign = if negative { -1.0 } else { 1.0 };
    if n == "0" {
        return Ok(sign * 0.0);
    }
    fn bits(mag: &str) -> Result<i64, String> {
        let octets = integer_to_octets(mag, mag.len().div_ceil(2), true, false)?;
        let i = octets.iter().rposition(|b| *b != 0).unwrap();
        Ok((i * 8 + 8 - octets[i].leading_zeros() as usize) as i64)
    }
    fn scaled(mag: &str, shift: i64) -> String {
        let mut result = mag.to_owned();
        for _ in 0..shift {
            result = integer_add(&result, &result);
        }
        result
    }
    let mut exp = bits(n)? - bits(d)?;
    let overflow = "OverflowError: integer division result too large for a float";
    if exp > 1024 {
        return Err(overflow.into());
    }
    if exp < -1075 {
        return Ok(sign * 0.0);
    }
    if integer_order(&scaled(n, (-exp).max(0)), &scaled(d, exp.max(0))) == Ordering::Less {
        exp -= 1;
    }
    if exp > 1023 {
        return Err(overflow.into());
    }
    let shift = (52 - exp).min(1074);
    let den = scaled(d, (-shift).max(0));
    let (q, r) = integer_divmod(&scaled(n, shift.max(0)), &den)?;
    let mut q = q.parse::<u64>().map_err(|_| overflow)?;
    let half = integer_order(&integer_add(&r, &r), &den);
    if half == Ordering::Greater || (half == Ordering::Equal && q % 2 != 0) {
        q += 1;
    }
    let power = if shift <= 1022 {
        f64::from_bits(((1023 - shift) as u64) << 52)
    } else {
        f64::from_bits(1u64 << (1074 - shift))
    };
    let result = sign * (q as f64) * power;
    if result.is_infinite() {
        return Err(overflow.into());
    }
    Ok(result)
}

fn true_divide(state: &State, left: Value, right: Value) -> Result<Value, PyError> {
    if let Some(value) = binary_special(state, &left, &right, "__truediv__", "__rtruediv__")? {
        return Ok(value);
    }
    if let (Some(n), Some(d)) = (left.number(), right.number()) {
        return Ok(Value::Float(ratio_float(n, d)?));
    }
    if (left.number().is_some() || matches!(left, Value::Float(_)))
        && (right.number().is_some() || matches!(right, Value::Float(_)))
    {
        let a = left.as_float()?;
        let b = right.as_float()?;
        if (left.number().is_some() && !a.is_finite())
            || (right.number().is_some() && !b.is_finite())
        {
            return Err("OverflowError: int too large to convert to float".into());
        }
        if b == 0.0 {
            return Err("ZeroDivisionError: float division by zero".into());
        }
        return Ok(Value::Float(a / b));
    }
    Err(format!(
        "TypeError: unsupported operand type(s) for /: '{}' and '{}'",
        left.type_name(),
        right.type_name()
    )
    .into())
}
