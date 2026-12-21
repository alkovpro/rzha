#[cfg(app_files)]
mod upload_name {
    include!(env!("DJANGO_APP_UPLOAD_TABLES"));

    fn unescape(text: &str) -> String {
        let mut rest = text;
        let mut out = String::new();
        while let Some((before, after)) = rest.split_once('&') {
            out.push_str(before);
            if let Some(number) = after.strip_prefix('#') {
                let (digits, radix) = match number
                    .strip_prefix('x')
                    .or_else(|| number.strip_prefix('X'))
                {
                    Some(s) => (s, 16),
                    None => (number, 10),
                };
                let n = digits
                    .bytes()
                    .take_while(|b| {
                        if radix == 16 {
                            b.is_ascii_hexdigit()
                        } else {
                            b.is_ascii_digit()
                        }
                    })
                    .count();
                if n > 0 {
                    let trimmed = digits[..n].trim_start_matches('0');
                    let cp = if trimmed.is_empty() {
                        0
                    } else {
                        u32::from_str_radix(trimmed, radix).unwrap_or(u32::MAX)
                    };
                    out.push_str(&numeric_entity(cp));
                    rest = digits[n..].strip_prefix(';').unwrap_or(&digits[n..]);
                    continue;
                }
            }
            let n = after
                .bytes()
                .take(32)
                .take_while(u8::is_ascii_alphanumeric)
                .count();
            let n = n + usize::from(after[n..].starts_with(';'));
            if let Some((len, decoded)) = (1..=n)
                .rev()
                .find_map(|i| named_entity(&after[..i]).map(|s| (i, s)))
            {
                out.push_str(decoded);
                rest = &after[len..];
            } else {
                out.push('&');
                rest = after;
            }
        }
        out.push_str(rest);
        out
    }

    pub(super) fn sanitize(raw: &str) -> Option<String> {
        let decoded = unescape(raw);
        let mut name: String = decoded
            .rsplit(['/', '\\'])
            .next()?
            .chars()
            .filter(|c| PRINT_BOUNDARIES.partition_point(|&cp| cp <= *c as u32) % 2 == 0)
            .collect();
        if matches!(name.as_str(), "" | "." | "..") {
            return None;
        }
        if name.chars().count() > 255 {
            let dot = name
                .rfind('.')
                .filter(|&i| name[..i].chars().any(|c| c != '.'))
                .unwrap_or(name.len());
            let extension: String = name[dot..].chars().take(255).collect();
            name = name[..dot]
                .chars()
                .take(255 - extension.chars().count())
                .collect::<String>()
                + &extension;
        }
        Some(name)
    }
}
