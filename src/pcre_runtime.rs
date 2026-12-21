type Ranges = Vec<(u32, u32)>;
fn regex_complement(mut ranges: Ranges) -> Ranges {
    ranges.sort_unstable();
    let mut out = Vec::new();
    let mut from = 0;
    for (lo, hi) in ranges {
        if lo > from {
            out.push((from, lo - 1));
        }
        from = from.max(hi + 1);
    }
    if from <= 0x10ffff {
        out.push((from, 0x10ffff));
    }
    out
}
fn regex_set(ranges: &[(u32, u32)], negative: bool, flags: u32, out: &mut String) {
    use std::fmt::Write;
    let mut all = ranges.to_vec();
    if flags & 2 != 0 {
        for group in CASE_GROUPS {
            if group.iter().any(|&c| {
                (flags & 256 == 0 || c < 128) && ranges.iter().any(|&(lo, hi)| lo <= c && c <= hi)
            }) {
                all.extend(
                    group
                        .iter()
                        .filter(|&&c| flags & 256 == 0 || c < 128)
                        .map(|&c| (c, c)),
                );
            }
        }
    }
    out.push('[');
    if negative {
        out.push('^');
    }
    for (lo, hi) in all {
        // Split around surrogates, which cannot occur in a native Rust str.
        for (a, b) in [(lo, hi.min(0xd7ff)), (lo.max(0xe000), hi)] {
            if a > b {
                continue;
            }
            write!(out, "\\x{{{a:x}}}").unwrap();
            if a != b {
                write!(out, "-\\x{{{b:x}}}").unwrap();
            }
        }
    }
    out.push(']');
}
fn regex_escape_atom(c: char, ascii: bool) -> Result<Ranges, String> {
    let short = match c.to_ascii_lowercase() {
        's' => Some(if ascii {
            &[(9, 13), (32, 32)][..]
        } else {
            SPACE
        }),
        'w' => Some(if ascii {
            &[(48, 57), (65, 90), (95, 95), (97, 122)][..]
        } else {
            WORD
        }),
        'd' => Some(if ascii { &[(48, 57)][..] } else { DIGIT }),
        _ => None,
    };
    if let Some(r) = short {
        return Ok(if c.is_ascii_uppercase() {
            regex_complement(r.to_vec())
        } else {
            r.to_vec()
        });
    }
    let literal = match c {
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'f' => '\x0c',
        'v' => '\x0b',
        'a' => '\x07',
        c if !c.is_ascii_alphanumeric() => c,
        _ => return Err(format!("UnsupportedOperation: regex escape \\{c}")),
    };
    Ok(vec![(literal as u32, literal as u32)])
}
fn regex_translate(source: &str, flags: u32) -> Result<String, String> {
    let chars: Vec<_> = source.chars().collect();
    let mut i = 0;
    let mut out = String::new();
    let take = |i: &mut usize| -> Result<char, String> {
        let c = chars
            .get(*i)
            .copied()
            .ok_or("re.error: unexpected end of pattern")?;
        *i += 1;
        Ok(c)
    };
    while i < chars.len() {
        let c = take(&mut i)?;
        if flags & 64 != 0 {
            if matches!(c, ' ' | '\t' | '\r' | '\n' | '\x0b' | '\x0c') {
                continue;
            }
            if c == '#' {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
        }
        match c {
            '[' => {
                let neg = chars.get(i) == Some(&'^');
                if neg {
                    i += 1;
                }
                let atom = |i: &mut usize| -> Result<Ranges, String> {
                    let c = take(i)?;
                    if c == '\\' {
                        regex_escape_atom(take(i)?, flags & 256 != 0)
                    } else {
                        Ok(vec![(c as u32, c as u32)])
                    }
                };
                let mut ranges = Vec::new();
                loop {
                    let mut a = atom(&mut i)?;
                    if chars.get(i) == Some(&'-') && chars.get(i + 1).is_some_and(|c| *c != ']') {
                        i += 1;
                        let b = atom(&mut i)?;
                        if a.len() != 1
                            || b.len() != 1
                            || a[0].0 != a[0].1
                            || b[0].0 != b[0].1
                            || a[0].0 > b[0].0
                        {
                            return Err("re.error: invalid character range".into());
                        }
                        a[0].1 = b[0].0;
                    }
                    ranges.extend(a);
                    if chars.get(i) == Some(&']') {
                        i += 1;
                        break;
                    }
                }
                regex_set(&ranges, neg, flags, &mut out);
            }
            '\\' => {
                let e = take(&mut i)?;
                match e {
                    'A' => out.push_str(r"\A"),
                    'Z' => out.push_str(r"\z"),
                    _ => regex_set(
                        &regex_escape_atom(e, flags & 256 != 0)?,
                        false,
                        flags,
                        &mut out,
                    ),
                }
            }
            '(' => {
                out.push('(');
                if chars.get(i) == Some(&'?') {
                    if chars.get(i + 1) == Some(&':') {
                        out.push_str("?:");
                        i += 2;
                    } else {
                        return Err("UnsupportedOperation: regex group extension".into());
                    }
                } else if chars.get(i) == Some(&'*') {
                    return Err("re.error: misplaced repetition".into());
                }
            }
            '{' => {
                let begin = i;
                while chars.get(i).is_some_and(char::is_ascii_digit) {
                    i += 1;
                }
                let first_end = i;
                if chars.get(i) == Some(&',') {
                    i += 1;
                    while chars.get(i).is_some_and(char::is_ascii_digit) {
                        i += 1;
                    }
                }
                if i > begin && chars.get(i) == Some(&'}') {
                    out.push('{');
                    if first_end == begin {
                        out.push('0');
                    }
                    out.extend(&chars[begin..=i]);
                    i += 1;
                } else {
                    i = begin;
                    out.push_str(r"\{");
                }
            }
            '.' | '^' | '$' | ')' | '|' | '*' | '+' | '?' => out.push(c),
            c => regex_set(&[(c as u32, c as u32)], false, flags, &mut out),
        }
    }
    Ok(out)
}
thread_local! {static PATTERN_CACHE:std::cell::RefCell<std::collections::VecDeque<(String,u32,std::rc::Rc<CompiledPattern>)>>=Default::default();}
fn regex_compile(pattern: Value, flags: Value) -> Result<Value, String> {
    let flags = flags
        .number()
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or("TypeError: expected regex flags")?;
    if let Value::Compiled(p) = pattern {
        return if flags == 0 {
            Ok(Value::Compiled(p))
        } else {
            Err("ValueError: flags with compiled pattern".into())
        };
    }
    let Value::Str(source) = pattern else {
        return Err("UnsupportedOperation: compiled patterns require str".into());
    };
    let source = source.to_string();
    if flags & !(2 | 8 | 16 | 32 | 64 | 256) != 0 {
        return Err("UnsupportedOperation: regex flags".into());
    }
    if flags & 256 != 0 && flags & 32 != 0 {
        return Err("ValueError: ASCII and UNICODE flags are incompatible".into());
    }
    if let Some(p) = PATTERN_CACHE.with_borrow(|cache| {
        cache
            .iter()
            .find(|(s, f, _)| *s == source && *f == flags)
            .map(|(_, _, v)| v.clone())
    }) {
        return Ok(Value::Compiled(p));
    }
    let code = Pcre::new(&regex_translate(&source, flags)?, flags)?;
    let mut count: u32 = 0;
    // PCRE2_INFO_CAPTURECOUNT writes one uint32_t.
    if unsafe { pcre2_pattern_info_8(code.0.as_ptr(), 4, (&mut count as *mut u32).cast()) } != 0 {
        return Err("RuntimeError: cannot inspect compiled pattern".into());
    }
    let compiled = std::rc::Rc::new(CompiledPattern {
        source: source.clone(),
        captures: count as usize,
        flags: if flags & 256 == 0 { flags | 32 } else { flags },
        search: Box::new(move |s, i, f| code.search(s, i, f)),
    });
    PATTERN_CACHE.with_borrow_mut(|cache| {
        if cache.len() >= 512 {
            cache.pop_front();
        }
        cache.push_back((source, flags, compiled.clone()));
    });
    Ok(Value::Compiled(compiled))
}
fn regex_search(pattern: Value, text: Value, flags: Value) -> Result<Value, String> {
    if matches!(&pattern,Value::Bytes(b) if b==br"coding[:=]\s*([-\w.]+)")
        && flags.number() == Some("0")
    {
        return bytes_coding_search(text);
    }
    let Value::Compiled(p) = regex_compile(pattern, flags)? else {
        unreachable!()
    };
    p.operation("search", &[text])
}
fn regex_escape(pattern: Value) -> Result<Value, String> {
    let s = string_value(&pattern)?;
    let mut out = String::new();
    for c in s.chars() {
        if "()[]{}?*+-|^$\\.&~# \t\n\r\x0b\x0c".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    Ok(Value::text(out))
}

enum ReplacementPart {
    Text(String),
    Group(usize),
}

fn replacement_parts(template: &str, captures: usize) -> Result<Vec<ReplacementPart>, String> {
    let mut parts = Vec::new();
    let mut literal = String::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            literal.push(c);
            continue;
        }
        let escaped = chars
            .next()
            .ok_or("re.error: trailing backslash in replacement")?;
        let group = match escaped {
            'g' => {
                if chars.next() != Some('<') {
                    return Err("re.error: missing < in replacement".into());
                }
                let mut name = String::new();
                loop {
                    match chars.next() {
                        Some('>') => break,
                        Some(c) => name.push(c),
                        None => return Err("re.error: missing > in replacement".into()),
                    }
                }
                name.parse::<usize>()
                    .map_err(|_| "IndexError: unknown group name")?
            }
            '0'..='9' => {
                let mut digits = String::from(escaped);
                if escaped == '0' {
                    for _ in 0..2 {
                        if let Some(d) = chars.next_if(|c| matches!(c, '0'..='7')) {
                            digits.push(d);
                        } else {
                            break;
                        }
                    }
                } else if let Some(next) = chars.next_if(char::is_ascii_digit) {
                    digits.push(next);
                    if escaped <= '7' && next <= '7' {
                        if let Some(last) = chars.next_if(|c| matches!(c, '0'..='7')) {
                            digits.push(last);
                        }
                    }
                }
                if escaped == '0' || digits.len() == 3 {
                    let octet = u8::from_str_radix(&digits, 8)
                        .map_err(|_| "re.error: octal escape out of range")?;
                    literal.push(char::from(octet));
                    continue;
                }
                digits.parse::<usize>().unwrap()
            }
            other => {
                let decoded = match other {
                    'a' => '\x07',
                    'b' => '\x08',
                    'f' => '\x0c',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'v' => '\x0b',
                    '\\' => '\\',
                    c if c.is_ascii_alphabetic() => {
                        return Err(format!("re.error: bad escape \\{c}"))
                    }
                    c => {
                        literal.push('\\');
                        c
                    }
                };
                literal.push(decoded);
                continue;
            }
        };
        if group > captures {
            return Err(format!("re.error: invalid group reference {group}"));
        }
        if !literal.is_empty() {
            parts.push(ReplacementPart::Text(std::mem::take(&mut literal)));
        }
        parts.push(ReplacementPart::Group(group));
    }
    if !literal.is_empty() {
        parts.push(ReplacementPart::Text(literal));
    }
    Ok(parts)
}

fn regex_sub(
    state: &State,
    pattern: Value,
    repl: Value,
    subject: Value,
    count: Value,
    flags: Value,
) -> Result<Value, PyError> {
    let Value::Compiled(pattern) = regex_compile(pattern, flags)? else {
        unreachable!()
    };
    let limit = ssize(&count)?;
    let parts = if let Value::Str(template) = &repl {
        Some(replacement_parts(template, pattern.captures)?)
    } else if repl.callable() {
        None
    } else {
        return Err("TypeError: replacement must be a string or callable".into());
    };
    let Value::Str(text) = &subject else {
        return Err("TypeError: expected string subject".into());
    };
    let matches = pattern.operation("finditer", std::slice::from_ref(&subject))?;
    let mut from = 0;
    let mut result = String::new();
    for found in matches.checked_iter()?.take(if limit == 0 {
        usize::MAX
    } else {
        limit.max(0) as usize
    }) {
        let Value::Match(m) = found? else {
            unreachable!()
        };
        result.push_str(&text[from..m.start]);
        from = m.end;
        if let Some(parts) = &parts {
            for part in parts {
                match part {
                    ReplacementPart::Text(s) => result.push_str(s),
                    ReplacementPart::Group(i) => {
                        if let Some((a, b)) = m.bounds(*i)? {
                            result.push_str(&text[a..b]);
                        }
                    }
                }
            }
        } else {
            match repl.clone().user_call(state, vec![Value::Match(m)])? {
                Value::Str(s) => result.push_str(&s),
                Value::None => (),
                _ => return Err("TypeError: replacement callback must return a string".into()),
            }
        }
    }
    result.push_str(&text[from..]);
    Ok(Value::text(result))
}
