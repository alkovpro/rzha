// Default json.dumps output for the native scalar and collection subset.
fn json_string(text: &str, out: &mut String, ascii: bool) {
    use std::fmt::Write;
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str(r#"\""#),
            '\\' => out.push_str(r"\\"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            '\t' => out.push_str(r"\t"),
            '\x08' => out.push_str(r"\b"),
            '\x0c' => out.push_str(r"\f"),
            ' '..='~' => out.push(c),
            c if !ascii && c >= ' ' => out.push(c),
            c => {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    write!(out, "\\u{unit:04x}").unwrap();
                }
            }
        }
    }
    out.push('"');
}
struct JsonEncoder<'a> {
    state: &'a State,
    default: Option<Value>,
    ascii: bool,
    sort: bool,
    allow_nan: bool,
    skipkeys: bool,
    item_sep: String,
    key_sep: String,
    indent: Option<String>,
    active: std::collections::HashSet<usize>,
}

fn json_float(value: f64, allow_nan: bool) -> Result<String, String> {
    if !value.is_finite() {
        if !allow_nan {
            return Err("ValueError: out of range float values are not JSON compliant".into());
        }
        return Ok(if value.is_nan() {
            "NaN"
        } else if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .into());
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let n = value.abs();
    if n == 0.0 {
        return Ok(format!("{sign}0.0"));
    }
    // Select the shortest decimal that rounds back to this binary64. Check both
    // neighbours as the interval around a power of two can be asymmetric.
    for digits in 1..=17 {
        let rounded = format!("{:.*e}", digits - 1, n);
        let (mantissa, exp) = rounded.split_once('e').unwrap();
        let exponent = exp.parse::<i32>().unwrap() - digits as i32 + 1;
        let nearest = mantissa.replace('.', "").parse::<u64>().unwrap();
        for coeff in [nearest, nearest - 1, nearest + 1] {
            if coeff == 0 || format!("{coeff}e{exponent}").parse::<f64>().ok() != Some(n) {
                continue;
            }
            let coeff = coeff.to_string();
            let decimal = exponent + coeff.len() as i32;
            let s = coeff.trim_end_matches('0');
            let mut out = String::from(sign);
            if decimal <= -4 || decimal > 16 {
                out.push_str(&s[..1]);
                if s.len() > 1 {
                    out.push('.');
                    out.push_str(&s[1..]);
                }
                out.push_str(&format!("e{:+03}", decimal - 1));
            } else if decimal <= 0 {
                out.push_str("0.");
                out.push_str(&"0".repeat((-decimal) as usize));
                out.push_str(s);
            } else if decimal as usize >= s.len() {
                out.push_str(s);
                out.push_str(&"0".repeat(decimal as usize - s.len()));
                out.push_str(".0");
            } else {
                out.push_str(&s[..decimal as usize]);
                out.push('.');
                out.push_str(&s[decimal as usize..]);
            }
            return Ok(out);
        }
    }
    Err("ValueError: cannot format binary64".into())
}

impl JsonEncoder<'_> {
    fn line(&self, out: &mut String, depth: usize) {
        if let Some(indent) = &self.indent {
            out.push('\n');
            for _ in 0..depth {
                out.push_str(indent)
            }
        }
    }

    fn encode(&mut self, value: &Value, out: &mut String, depth: usize) -> Result<(), PyError> {
        let identity = match value {
            Value::List(items, _) => Some(std::rc::Rc::as_ptr(items) as usize),
            Value::Mapping("dict", items) => Some(std::rc::Rc::as_ptr(items) as usize),
            _ => None,
        };
        if let Some(id) = identity {
            if !self.active.insert(id) {
                return Err("ValueError: Circular reference detected".into());
            }
        }
        match value {
            Value::Str(s) => json_string(s, out, self.ascii),
            Value::None => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Int(n) => out.push_str(n),
            Value::Float(n) => out.push_str(&json_float(*n, self.allow_nan)?),
            Value::Tuple(_) | Value::List(_, _) => {
                out.push('[');
                let mut any = false;
                for item in value.clone().checked_iter()? {
                    if any {
                        out.push_str(&self.item_sep)
                    }
                    self.line(out, depth + 1);
                    self.encode(&item?, out, depth + 1)?;
                    any = true;
                }
                if any {
                    self.line(out, depth)
                }
                out.push(']');
            }
            Value::Mapping("dict", rows) => {
                let rows = rows.borrow();
                let mut entries: Vec<_> = rows.iter().collect();
                if self.sort {
                    let mut error = None;
                    entries.sort_by(|a, b| {
                        use std::cmp::Ordering;
                        match compare(a.0.clone(), "<", b.0.clone()) {
                            Ok(true) => Ordering::Less,
                            Ok(false) => match compare(b.0.clone(), "<", a.0.clone()) {
                                Ok(true) => Ordering::Greater,
                                Ok(false) => Ordering::Equal,
                                Err(e) => {
                                    error = Some(e);
                                    Ordering::Equal
                                }
                            },
                            Err(e) => {
                                error = Some(e);
                                Ordering::Equal
                            }
                        }
                    });
                    if let Some(e) = error {
                        return Err(e.into());
                    }
                }
                out.push('{');
                let mut any = false;
                for (k, v) in entries {
                    let number;
                    let key = match k {
                        Value::Str(s) => s.as_ref(),
                        Value::Int(n) => n,
                        Value::None => "null",
                        Value::Bool(b) => {
                            if *b {
                                "true"
                            } else {
                                "false"
                            }
                        }
                        Value::Float(n) => {
                            number = json_float(*n, self.allow_nan)?;
                            &number
                        }
                        _ if self.skipkeys => continue,
                        _ => return Err("TypeError: invalid JSON object key".into()),
                    };
                    if any {
                        out.push_str(&self.item_sep)
                    }
                    self.line(out, depth + 1);
                    json_string(key, out, self.ascii);
                    out.push_str(&self.key_sep);
                    self.encode(v, out, depth + 1)?;
                    any = true;
                }
                if any {
                    self.line(out, depth)
                }
                out.push('}');
            }
            _ => {
                let callback = self
                    .default
                    .as_ref()
                    .ok_or_else(|| {
                        format!("TypeError: {} is not JSON serializable", value.type_name())
                    })?
                    .clone();
                if depth >= INSPECT_RECURSION_LIMIT {
                    return Err(
                        "RecursionError: JSON encoder callback exceeded recursion limit".into(),
                    );
                }
                let replacement = callback.user_call(self.state, vec![value.clone()])?;
                self.encode(&replacement, out, depth + 1)?;
            }
        }
        if let Some(id) = identity {
            self.active.remove(&id);
        }
        Ok(())
    }
}

fn json_dumps(
    state: &State,
    value: &Value,
    options: Vec<(&str, Value)>,
) -> Result<String, PyError> {
    let mut enc = JsonEncoder {
        state,
        default: None,
        ascii: true,
        sort: false,
        allow_nan: true,
        skipkeys: false,
        indent: None,
        item_sep: ", ".into(),
        key_sep: ": ".into(),
        active: Default::default(),
    };
    let mut separators = false;
    for (k, v) in options {
        match k {
            "ensure_ascii" => enc.ascii = v.truth(),
            "default" => {
                enc.default = if matches!(v, Value::None) {
                    None
                } else {
                    Some(v)
                }
            }
            "sort_keys" => enc.sort = v.truth(),
            "allow_nan" => enc.allow_nan = v.truth(),
            "skipkeys" => enc.skipkeys = v.truth(),
            "indent" => {
                enc.indent = match v {
                    Value::Int(n) => Some(
                        " ".repeat(
                            n.parse::<isize>()
                                .map_err(|_| "OverflowError: JSON indentation too large")?
                                .max(0) as usize,
                        ),
                    ),
                    Value::Bool(b) => Some(if b { " " } else { "" }.into()),
                    Value::Str(s) => Some(s.to_string()),
                    Value::None => None,
                    _ => return Err("TypeError: invalid JSON indentation".into()),
                }
            }
            "separators" if !matches!(v, Value::None) => {
                let parts = v.checked_iter()?.collect::<Result<Vec<_>, _>>()?;
                let [Value::Str(item), Value::Str(key)] = parts.as_slice() else {
                    return Err("TypeError: expected two JSON separators".into());
                };
                enc.item_sep = item.to_string();
                enc.key_sep = key.to_string();
                separators = true;
            }
            _ => {}
        }
    }
    if enc.indent.is_some() && !separators {
        enc.item_sep = ",".into()
    }
    let mut out = String::new();
    enc.encode(value, &mut out, 0)?;
    Ok(out)
}
