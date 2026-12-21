//! Checked lowering for non-empty literal alternatives with optional lazy delimiters.
//! No Python regex engine is needed by the generated executable.
use serde::Serialize;

#[derive(Serialize)]
pub struct Pattern {
    capture: bool,
    source: String,
    alternatives: Vec<(String, Option<String>)>,
}

impl Pattern {
    pub fn parse(source: &str) -> Result<Self, &'static str> {
        let (body, capture) = if let Some(group) = source.strip_prefix('(') {
            (group.strip_suffix(')').ok_or("unclosed regex group")?, true)
        } else {
            (source, false)
        };
        let mut alternatives = Vec::new();
        let mut rest = body;
        loop {
            let mut before = None;
            let mut literal = String::new();
            while !rest.is_empty() && !rest.starts_with('|') {
                if let Some(tail) = rest.strip_prefix(".*?") {
                    if before.is_some() || literal.is_empty() {
                        return Err(
                            "lazy wildcard requires one literal prefix and suffix per alternative",
                        );
                    }
                    before = Some(std::mem::take(&mut literal));
                    rest = tail;
                    continue;
                }
                let ch = rest.chars().next().unwrap();
                rest = &rest[ch.len_utf8()..];
                match ch {
                    '\\' => {
                        let escaped = rest.chars().next().ok_or("incomplete regex escape")?;
                        if !escaped.is_ascii_punctuation() {
                            return Err(
                                "only escaped punctuation is supported in delimiter patterns",
                            );
                        }
                        literal.push(escaped);
                        rest = &rest[escaped.len_utf8()..];
                    }
                    '(' | ')' | '[' | '.' | '*' | '+' | '?' | '^' | '$' => {
                        return Err("unsupported regex operator")
                    }
                    '{' if rest.starts_with(|c: char| c.is_ascii_digit() || c == ',') => {
                        return Err("counted regex repetition is unsupported")
                    }
                    c => literal.push(c),
                }
            }
            if literal.is_empty() {
                return Err("empty alternative or delimiter is unsupported");
            }
            if let Some(prefix) = before {
                if prefix.contains('\n') || literal.contains('\n') {
                    return Err("multiline delimiters are unsupported");
                }
                alternatives.push((prefix, Some(literal)));
            } else {
                alternatives.push((literal, None));
            }
            match rest.strip_prefix('|') {
                Some(tail) => rest = tail,
                None => break,
            }
        }
        Ok(Self {
            source: source.into(),
            capture,
            alternatives,
        })
    }

    pub fn emit(&self) -> String {
        let pairs = self
            .alternatives
            .iter()
            .map(|(p, s)| format!("({p:?},{s:?})"))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "Value::Pattern(&DelimiterPattern{{source:{:?},capture:{},alternatives:&[{pairs}]}})",
            self.source, self.capture
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Pattern;

    #[test]
    fn rejects_patterns_outside_the_delimiter_subset() {
        for pattern in [
            "", "x|", "()", "a.*z", "a{1,3}", "a.+?b", r"\d", "[abc]", "a(b)", "(x)|(y)", "x.*?",
        ] {
            assert!(Pattern::parse(pattern).is_err(), "{pattern}");
        }
    }
}
