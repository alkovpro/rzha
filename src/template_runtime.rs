#[derive(Debug, PartialEq)]
struct DelimiterPattern {
    source: &'static str,
    capture: bool,
    alternatives: &'static [(&'static str, Option<&'static str>)],
}

fn next_delimited(
    text: &str,
    mut offset: usize,
    prefix: &str,
    suffix: Option<&str>,
) -> Option<(usize, usize)> {
    loop {
        let start = offset + text[offset..].find(prefix)?;
        let after = start + prefix.len();
        let Some(suffix) = suffix else {
            return Some((start, after));
        };
        // Search for the closer only up to the first newline. Scanning separately
        // for the newline from every opener would be quadratic on long tag-only lines.
        let mut search = text[after..].match_indices(|c: char| c == '\n' || suffix.starts_with(c));
        loop {
            let (i, ch) = search.next()?;
            if ch == "\n" {
                offset = after + i + 1;
                break;
            }
            if text[after + i..].starts_with(suffix) {
                return Some((start, after + i + suffix.len()));
            }
        }
    }
}
impl DelimiterPattern {
    fn matches(&'static self, text: String) -> impl Iterator<Item = RegexMatch> {
        let text: std::rc::Rc<str> = text.into();
        let mut candidates: Vec<_> = self
            .alternatives
            .iter()
            .map(|(p, s)| next_delimited(&text, 0, p, *s))
            .collect();
        let mut previous = 0;
        let mut characters = 0;
        std::iter::from_fn(move || {
            let (start, end) = candidates
                .iter()
                .flatten()
                .min_by_key(|(i, _)| i)
                .copied()?;
            for (candidate, (prefix, suffix)) in candidates.iter_mut().zip(self.alternatives) {
                if candidate.is_some_and(|(i, _)| i < end) {
                    *candidate = next_delimited(&text, end, prefix, *suffix);
                }
            }
            let first = characters + text[previous..start].chars().count();
            characters = first + text[start..end].chars().count();
            previous = end;
            Some(RegexMatch {
                text: text.clone(),
                bytes: None,
                start,
                end,
                first,
                last: characters,
                capture: self.capture,
                subgroup: None,
                groups: None,
            })
        })
    }
    fn split(&'static self, text: String, limit: isize) -> Value {
        let mut pieces = Vec::new();
        let mut from = 0;
        let count = if limit == 0 {
            usize::MAX
        } else {
            limit.max(0) as usize
        };
        for m in self.matches(text.clone()).take(count) {
            pieces.push(Value::text(text[from..m.start].into()));
            if self.capture {
                pieces.push(m.group());
            }
            from = m.end;
        }
        pieces.push(Value::text(text[from..].into()));
        Value::list(pieces)
    }
}

#[derive(PartialEq)]
struct EnumSpec {
    string: bool,
    flags: bool,
    integer: bool,
    module: &'static str,
    name: &'static str,
    members: &'static [(&'static str, &'static str)],
}
impl EnumSpec {
    fn canonical(&'static self) -> impl Iterator<Item = Value> {
        let mut seen = std::collections::BTreeSet::new();
        self.members
            .iter()
            .enumerate()
            .filter_map(move |(i, (_, n))| {
                (seen.insert(*n) && (!self.flags || n.parse::<u64>().unwrap().is_power_of_two()))
                    .then_some(Value::EnumMember(self, i))
            })
    }
    fn flag_value(&'static self, number: &str) -> Result<Value, String> {
        if let Some(named) = self.by_number(number) {
            return Ok(named);
        }
        let mut bits: i128 = number
            .parse()
            .map_err(|_| "UnsupportedOperation: IntFlag exceeds native mask width")?;
        if bits < 0 {
            let mask = self
                .members
                .iter()
                .map(|(_, n)| n.parse::<u64>().unwrap())
                .filter(|n| FLAG_COMPOSITE_ALIASES || n.is_power_of_two())
                .fold(0u64, |m, n| m | n);
            let mask_width = u64::BITS - mask.leading_zeros();
            let all_bits = (1i128 << mask_width) - 1;
            let outside = bits < !all_bits || (bits & (all_bits ^ i128::from(mask))) != 0;
            let width = if outside {
                mask_width.max(128 - bits.unsigned_abs().leading_zeros())
            } else {
                mask_width
            };
            if width >= 127 {
                return Err(
                    "UnsupportedOperation: negative IntFlag exceeds native mask width".into(),
                );
            }
            bits += 1i128 << width;
            if let Some(named) = self.by_number(&bits.to_string()) {
                return Ok(named);
            }
        }
        let mut combined = 0;
        let mut names = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for singles in [true, false] {
            for (name, n) in self.members {
                let member = n.parse::<u64>().unwrap();
                if member != 0
                    && member.is_power_of_two() == singles
                    && (bits & i128::from(member)) == i128::from(member)
                    && seen.insert(member)
                {
                    combined |= i128::from(member);
                    names.push((*name).to_owned());
                }
            }
            if bits == combined || !FLAG_COMPOSITE_ALIASES {
                break;
            }
        }
        if combined != 0 && combined != bits {
            names.push((bits ^ combined).to_string());
        }
        let name = (!names.is_empty()).then(|| names.join("|"));
        let unique = (!FLAG_COMPOSITE_ALIASES && bits != combined).then(|| std::rc::Rc::new(()));
        Ok(Value::FlagCombination(self, bits.to_string(), name, unique))
    }
    fn member(&'static self, name: &str) -> Option<Value> {
        let (_, value) = self.members.iter().find(|(key, _)| *key == name)?;
        self.by_number(value)
    }
    fn by_number(&'static self, value: &str) -> Option<Value> {
        let i = self.members.iter().position(|(_, n)| *n == value)?;
        Some(Value::EnumMember(self, i))
    }
}

#[derive(PartialEq)]
struct RegexMatch {
    bytes: Option<Vec<u8>>,
    text: std::rc::Rc<str>,
    start: usize,
    end: usize,
    first: usize,
    last: usize,
    capture: bool,
    subgroup: Option<(usize, usize)>,
    groups: Option<CaptureRanges>,
}
impl RegexMatch {
    fn group(&self) -> Value {
        self.part(self.start, self.end)
    }
    fn part(&self, start: usize, end: usize) -> Value {
        if let Some(bytes) = &self.bytes {
            Value::Bytes(bytes[start..end].into())
        } else {
            Value::text(self.text[start..end].into())
        }
    }
    fn accepts(&self, idx: &Value) -> bool {
        idx.number() == Some("0") || self.capture && idx.number() == Some("1")
    }
}

fn target_digit(c: char) -> Option<u32> {
    if c.is_ascii() {
        return c.to_digit(10);
    }
    let n = c as u32;
    let index = DECIMAL_ZEROES.partition_point(|&zero| zero <= n);
    let digit = n - *DECIMAL_ZEROES.get(index.checked_sub(1)?)?;
    (digit < 10).then_some(digit)
}
fn search_digits(prefix: &str, allow_space: bool, source: Value) -> Result<Value, String> {
    let Value::Str(text) = source else {
        return Err("TypeError: search requires a string".into());
    };
    // Reverse traversal shares each run of whitespace/digits between overlapping
    // candidate prefixes, while retaining the earliest successful match.
    let mut run = None;
    let mut best = None;
    let mut end = 0;
    let mut next_is_digit = false;
    for (i, c) in text.char_indices().rev() {
        let is_digit = target_digit(c).is_some();
        if is_digit {
            if !next_is_digit {
                end = i + c.len_utf8();
            }
            run = Some((i, end));
        } else if !allow_space || !py_space(c) {
            run = None;
        }
        next_is_digit = is_digit;
        if let Some((from, end)) = run {
            if text[..i].ends_with(prefix) {
                best = Some((i - prefix.len(), from, end));
            }
        }
    }
    let Some((start, from, end)) = best else {
        return Ok(Value::None);
    };
    let first = text[..start].chars().count();
    let last = first + text[start..end].chars().count();
    Ok(Value::Match(std::rc::Rc::new(RegexMatch {
        text: text.into(),
        bytes: None,
        start,
        end,
        first,
        last,
        capture: true,
        subgroup: Some((from, end)),
        groups: None,
    })))
}
