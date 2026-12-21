// Civil-date subset of the C locale TimeRE grammar. Alternative field widths
// are tried in Python's regex order, including when directives are adjacent.
#[derive(Clone, Copy)]
enum StampToken {
    Literal(char),
    Space,
    Field(char),
}
const STAMP_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const STAMP_DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
fn stamp_tokens(format: &Value, text: &str) -> Result<Vec<StampToken>, PyError> {
    let mut tokens = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '%' {
            let ch = chars.next().ok_or_else(|| {
                format!(
                    "ValueError: stray % in format {}",
                    format.format_field(true)
                )
            })?;
            if ch == '%' {
                tokens.push(StampToken::Literal('%'));
                continue;
            }
            if !"YymdHMSaAbB".contains(ch) {
                return Err(format!("UnsupportedOperation: strptime directive %{ch}").into());
            }
            if !seen.insert(ch) {
                return Err(
                    format!("UnsupportedOperation: duplicate strptime %{ch} directive").into(),
                );
            }
            tokens.push(StampToken::Field(ch))
        } else if c.is_whitespace() {
            if !matches!(tokens.last(), Some(StampToken::Space)) {
                tokens.push(StampToken::Space)
            }
        } else {
            tokens.push(StampToken::Literal(c))
        }
    }
    Ok(tokens)
}
#[derive(Clone, Copy)]
struct StampState {
    token: usize,
    offset: usize,
    // year, month, day, hour, minute, second, weekday
    fields: [i64; 7],
}
fn native_strptime(text: &Value, format: &Value) -> Result<Value, PyError> {
    let (Value::Str(input), Value::Str(fmt)) = (text, format) else {
        return Err("TypeError: strptime requires two strings".into());
    };
    let tokens = stamp_tokens(format, fmt)?;
    let chars = input.chars().collect::<Vec<_>>();
    let mut alternatives = vec![StampState {
        token: 0,
        offset: 0,
        fields: [-1, 1, 1, 0, 0, 0, -1],
    }];
    let mut visited = std::collections::HashSet::new();
    while let Some(mut current) = alternatives.pop() {
        let pos = current.offset;
        if !visited.insert((current.token, pos)) {
            continue;
        }
        let Some(token) = tokens.get(current.token) else {
            if pos < chars.len() {
                return Err(format!(
                    "ValueError: unconverted data remains: {}",
                    chars[pos..].iter().collect::<String>()
                )
                .into());
            }
            let [year, m, d, h, min, s, wd] = current.fields;
            let y = if year < 0 {
                if m == 2 && d == 29 {
                    1904
                } else {
                    1900
                }
            } else {
                year
            };
            if y == 0 {
                return Err("ValueError: year 0 is out of range".into());
            }
            if d > month_days(y, m) {
                return Err("ValueError: day is out of range for month".into());
            }
            let date = Calendar {
                kind: "datetime",
                y,
                m,
                d,
                h,
                min,
                s,
                us: 0,
                fold: 0,
                zone: None,
            };
            let Value::Record(kind, mut values) = date.tuple() else {
                unreachable!()
            };
            if year < 0 {
                values[0] = vint(1900)
            }
            if wd >= 0 {
                values[6] = vint(wd)
            }
            values.extend([Value::None, Value::None]);
            return Ok(Value::Record(kind, values));
        };
        current.token += 1;
        match *token {
            StampToken::Literal(c) => {
                if chars.get(pos).is_some_and(|v| v.eq_ignore_ascii_case(&c)) {
                    current.offset += 1;
                    alternatives.push(current)
                }
            }
            StampToken::Space => {
                // Each shorter whitespace match remains available to a following directive.
                for end in pos..chars.len() {
                    if !chars[end].is_whitespace() {
                        break;
                    }
                    current.offset = end + 1;
                    alternatives.push(current)
                }
            }
            StampToken::Field(code @ ('a' | 'A' | 'b' | 'B')) => {
                let weekday = matches!(code, 'a' | 'A');
                let names: &[&str] = if weekday { &STAMP_DAYS } else { &STAMP_MONTHS };
                for (i, &name) in names.iter().enumerate() {
                    let name = if code.is_ascii_lowercase() {
                        &name[..3]
                    } else {
                        name
                    };
                    if let Some(part) = chars.get(pos..pos + name.len()) {
                        if part
                            .iter()
                            .zip(name.chars())
                            .all(|(a, b)| a.eq_ignore_ascii_case(&b))
                        {
                            current.offset = pos + name.len();
                            current.fields[if weekday { 6 } else { 1 }] =
                                i as i64 + i64::from(!weekday);
                            alternatives.push(current);
                            break;
                        }
                    }
                }
            }
            StampToken::Field(code) => {
                let (slot, min, max, shortest, longest) = match code {
                    'Y' => (0, 0, 9999, 4, 4),
                    'y' => (0, 0, 99, 2, 2),
                    'm' => (1, 1, 12, 1, 2),
                    'd' => (2, 1, 31, 1, 2),
                    'H' => (3, 0, 23, 1, 2),
                    'M' => (4, 0, 59, 1, 2),
                    'S' => (5, 0, 61, 1, 2),
                    _ => unreachable!(),
                };
                if code == 'd' && chars.get(pos) == Some(&' ') {
                    if let Some(d) = chars.get(pos + 1).filter(|c| matches!(c, '1'..='9')) {
                        current.fields[slot] = i64::from(*d as u8 - b'0');
                        current.offset = pos + 2;
                        alternatives.push(current)
                    }
                    continue;
                }
                let mut n = 0;
                for width in 1..=longest {
                    let Some(&c) = chars.get(pos + width - 1) else {
                        break;
                    };
                    let Some(digit) = target_digit(c) else { break };
                    n = n * 10 + i64::from(digit);
                    // TimeRE mixes ASCII ranges with Unicode decimal digits.
                    let first = chars[pos];
                    let valid_digits = match (code, width) {
                        ('Y' | 'y', _) | ('H' | 'M' | 'S', 1) => true,
                        ('d', 2) if matches!(first, '1' | '2') => true,
                        ('H', 2) if matches!(first, '0' | '1') => true,
                        ('M' | 'S', 2) if matches!(first, '0'..='5') => true,
                        _ => first.is_ascii_digit() && c.is_ascii_digit(),
                    };
                    if valid_digits && width >= shortest && (min..=max).contains(&n) {
                        current.fields[slot] = if code == 'y' {
                            n + if n <= 68 { 2000 } else { 1900 }
                        } else {
                            n
                        };
                        current.offset = pos + width;
                        alternatives.push(current)
                    }
                }
            }
        }
    }
    Err(format!(
        "ValueError: time data {} does not match format {}",
        text.format_field(true),
        format.format_field(true)
    )
    .into())
}
