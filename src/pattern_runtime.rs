// Compiled patterns own their native code. Match offsets are byte offsets
// internally; Python's public span API counts Unicode characters.
type CaptureRanges = Vec<Option<(usize, usize)>>;
type PatternSearch = dyn Fn(&str, usize, u32) -> Result<Option<CaptureRanges>, String>;
struct CompiledPattern {
    source: String,
    flags: u32,
    captures: usize,
    search: Box<PatternSearch>,
}
impl PartialEq for CompiledPattern {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source && self.flags == other.flags
    }
}
const ANCHORED: u32 = 0x80000000;
const END_ANCHORED: u32 = 0x20000000;
const NOT_EMPTY_AT_START: u32 = 8;
impl CompiledPattern {
    fn found(text: &std::rc::Rc<str>, ranges: CaptureRanges) -> Value {
        let (start, end) = ranges[0].unwrap();
        let first = text[..start].chars().count();
        let last = first + text[start..end].chars().count();
        Value::Match(std::rc::Rc::new(RegexMatch {
            text: text.clone(),
            bytes: None,
            start,
            end,
            first,
            last,
            capture: ranges.len() > 1,
            subgroup: None,
            groups: Some(ranges),
        }))
    }
    fn operation(self: std::rc::Rc<Self>, name: &str, args: &[Value]) -> Result<Value, String> {
        let Some(Value::Str(source)) = args.first() else {
            return Err("TypeError: a string subject is required".into());
        };
        let text = source.clone();
        if matches!(name, "match" | "search" | "fullmatch") && args.len() == 1 {
            let flags = match name {
                "match" => ANCHORED,
                "fullmatch" => ANCHORED | END_ANCHORED,
                _ => 0,
            };
            return Ok(
                (self.search)(&text, 0, flags)?.map_or(Value::None, |r| Self::found(&text, r))
            );
        }
        if !(matches!(name, "finditer" | "findall") && args.len() == 1
            || name == "split" && args.len() <= 2)
        {
            return Err("UnsupportedOperation: compiled regex method or arguments".into());
        }
        let mut offset = 0;
        let mut retry_empty = false;
        let mut exhausted = false;
        let source = text.clone();
        let matches = std::iter::from_fn(move || {
            while !exhausted {
                let opts = if retry_empty {
                    ANCHORED | NOT_EMPTY_AT_START
                } else {
                    0
                };
                match (self.search)(&source, offset, opts) {
                    Ok(Some(groups)) => {
                        let (a, b) = groups[0].unwrap();
                        retry_empty = a == b;
                        offset = b;
                        return Some(Ok(groups));
                    }
                    Ok(None) if retry_empty && offset < source.len() => {
                        offset += source[offset..].chars().next().unwrap().len_utf8();
                        retry_empty = false;
                    }
                    Ok(None) => exhausted = true,
                    Err(e) => {
                        exhausted = true;
                        return Some(Err(e));
                    }
                }
            }
            None
        });
        if name == "finditer" {
            return Ok(Value::lazy_iterator(
                "callable_iterator",
                Box::new(matches.map(move |m| m.map(|r| Self::found(&text, r)))),
            ));
        }
        if name == "findall" {
            let mut result = Vec::new();
            for captures in matches {
                let captures = captures?;
                let group = |span: &Option<(usize, usize)>| {
                    Value::text(span.map_or("", |(a, b)| &text[a..b]).into())
                };
                result.push(match captures.as_slice() {
                    [whole] => group(whole),
                    [_, only] => group(only),
                    [_, rest @ ..] => Value::Tuple(rest.iter().map(group).collect()),
                    [] => unreachable!(),
                });
            }
            return Ok(Value::list(result));
        }
        let limit = args.get(1).map(ssize).transpose()?.unwrap_or(0);
        let mut pieces = Vec::new();
        let mut from = 0;
        for caps in matches.take(if limit == 0 {
            usize::MAX
        } else {
            limit.max(0) as usize
        }) {
            let caps = caps?;
            let (a, b) = caps[0].unwrap();
            pieces.push(Value::text(text[from..a].into()));
            for group in &caps[1..] {
                pieces.push(group.map_or(Value::None, |(s, e)| Value::text(text[s..e].into())))
            }
            from = b;
        }
        pieces.push(Value::text(text[from..].into()));
        Ok(Value::list(pieces))
    }
}
impl RegexMatch {
    fn bounds(&self, index: usize) -> Result<Option<(usize, usize)>, String> {
        if let Some(caps) = &self.groups {
            return caps
                .get(index)
                .cloned()
                .ok_or("IndexError: no such group".into());
        }
        match index {
            0 => Ok(Some((self.start, self.end))),
            1 if self.capture => Ok(self.subgroup.or(Some((self.start, self.end)))),
            _ => Err("IndexError: no such group".into()),
        }
    }
    fn group_at(&self, index: usize) -> Result<Value, String> {
        Ok(self
            .bounds(index)?
            .map_or(Value::None, |(a, b)| self.part(a, b)))
    }
    fn group_index(index: &Value) -> Result<usize, String> {
        index
            .number()
            .and_then(|n| n.parse().ok())
            .ok_or("IndexError: no such group".into())
    }
    fn method(&self, name: &str, args: &[Value]) -> Result<Value, String> {
        if name == "groups" && args.len() <= 1 {
            let n = self
                .groups
                .as_ref()
                .map_or(usize::from(self.capture) + 1, Vec::len);
            return Ok(Value::Tuple(
                (1..n)
                    .map(|i| {
                        self.bounds(i).unwrap().map_or_else(
                            || args.first().cloned().unwrap_or(Value::None),
                            |(a, b)| self.part(a, b),
                        )
                    })
                    .collect(),
            ));
        }
        let group = |v: &Value| self.group_at(Self::group_index(v)?);
        if name == "group" {
            return match args {
                [] => Ok(self.group()),
                [v] => group(v),
                vs => Ok(Value::Tuple(
                    vs.iter().map(group).collect::<Result<_, _>>()?,
                )),
            };
        }
        if matches!(name, "span" | "start" | "end") && args.len() <= 1 {
            let index = args
                .first()
                .map(Self::group_index)
                .transpose()?
                .unwrap_or(0);
            let char_index = |idx: usize| {
                Value::Int(
                    if self.bytes.is_some() {
                        idx
                    } else {
                        self.text[..idx].chars().count()
                    }
                    .to_string(),
                )
            };
            let (a, b) = self.bounds(index)?.map_or_else(
                || (Value::Int("-1".into()), Value::Int("-1".into())),
                |(a, b)| (char_index(a), char_index(b)),
            );
            return Ok(match name {
                "start" => a,
                "end" => b,
                _ => Value::Tuple(vec![a, b]),
            });
        }
        Err("UnsupportedOperation: match method or arguments".into())
    }
}
