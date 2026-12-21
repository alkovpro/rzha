// Old-style Unicode string interpolation. Keep keyed and positional argument
// consumption distinct so a missing key never falls through to a positional slot.
impl Value {
    fn remainder(self, rhs: Self, state: &State) -> Result<Self, PyError> {
        let Self::Str(pattern) = self else {
            return Ok(self.integer_op("%", &rhs)?);
        };
        let mapping = matches!(&rhs, Self::Mapping("dict" | "mappingproxy", _));
        let ignore_unused = mapping || matches!(&rhs, Self::List(_, _) | Self::Bytes(_));
        let mut position = 0;
        let positional = rhs.sequence().unwrap_or(std::slice::from_ref(&rhs));
        let mut chars = pattern.chars().peekable();
        let mut output = String::new();
        while let Some(ch) = chars.next() {
            if ch != '%' {
                output.push(ch);
                continue;
            }
            if chars.next_if_eq(&'%').is_some() {
                output.push('%');
                continue;
            }
            let keyed = if chars.next_if_eq(&'(').is_some() {
                if !mapping {
                    return Err("TypeError: format requires a mapping".into());
                }
                let mut key = String::new();
                let mut depth = 1;
                loop {
                    let c = chars.next().ok_or("ValueError: incomplete format key")?;
                    if c == '(' {
                        depth += 1;
                    }
                    if c == ')' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    key.push(c);
                }
                position = positional.len();
                Some(rhs.clone().load_item(Self::text(key), state)?)
            } else {
                None
            };
            // Decimal zero-padding, as used by datetime's %02d etc.
            let zero = chars.next_if_eq(&'0').is_some();
            let mut width = 0usize;
            if zero {
                while let Some(digit) = chars.next_if(char::is_ascii_digit) {
                    width = width
                        .checked_mul(10)
                        .and_then(|n| n.checked_add(digit.to_digit(10).unwrap() as usize))
                        .ok_or("ValueError: width too big")?;
                }
                if width > 1024 {
                    return Err("UnsupportedOperation: percent field wider than 1024".into());
                }
            }
            let conversion = chars.next().ok_or("ValueError: incomplete format")?;
            let arg = match keyed {
                Some(v) => v,
                None => {
                    let v = positional
                        .get(position)
                        .ok_or("TypeError: not enough arguments for format string")?;
                    position += 1;
                    v.clone()
                }
            };
            match conversion {
                's' | 'r' if !zero => {
                    output.push_str(&if conversion == 's' {
                        arg.python_str(state)?
                    } else {
                        arg.python_repr(state)?
                    });
                }
                'd' | 'i' | 'u' => {
                    let digits = match &arg {
                        Self::Float(x) if x.is_finite() => {
                            let n = x.trunc();
                            if n == 0.0 {
                                "0".to_owned()
                            } else {
                                format!("{n:.0}")
                            }
                        }
                        Self::Float(x) if x.is_nan() => {
                            return Err("ValueError: cannot convert float NaN to integer".into())
                        }
                        Self::Float(_) => {
                            return Err(
                                "OverflowError: cannot convert float infinity to integer".into()
                            )
                        }
                        v => v
                            .number()
                            .ok_or("TypeError: decimal format requires a real number")?
                            .to_owned(),
                    };
                    if digits.starts_with('-') {
                        output.push('-');
                    }
                    output.push_str(&"0".repeat(width.saturating_sub(digits.len())));
                    output.push_str(digits.trim_start_matches('-'));
                }
                'c' if !zero => {
                    let c = match &arg {
                        Self::Str(s) if s.chars().count() == 1 => s.chars().next().unwrap(),
                        _ => arg
                            .number()
                            .ok_or("TypeError: expected character")?
                            .parse::<u32>()
                            .ok()
                            .and_then(char::from_u32)
                            .ok_or("OverflowError: invalid codepoint")?,
                    };
                    output.push(c);
                }
                c if "sracdiuoxXeEfFgG#- +.*hlL0123456789".contains(c) => {
                    return Err(format!(
                        "UnsupportedOperation: percent format conversion or flag {c}"
                    )
                    .into());
                }
                c => return Err(format!("ValueError: unsupported format character {c}").into()),
            }
        }
        if position < positional.len() && !ignore_unused {
            return Err("TypeError: not all arguments converted during string formatting".into());
        }
        Ok(Self::text(output))
    }
}
