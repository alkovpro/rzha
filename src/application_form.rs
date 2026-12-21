// QueryDict decodes the original byte string first, then percent-decodes
// ASCII runs in each field using the selected charset.
#[derive(Copy, Clone)]
pub(super) enum FormEncoding {
    Utf8,
    Single(&'static [u32; 256]),
    Unsupported,
}

fn normalize_codec(name: &str) -> String {
    let mut result = String::new();
    let mut separator = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '.' {
            if separator && !result.is_empty() {
                result.push('_');
            }
            separator = false;
            result.push(c.to_ascii_lowercase());
        } else {
            separator = true;
        }
    }
    result
}
include!(env!("DJANGO_APP_CHARSET_TABLES"));

pub(super) fn default_encoding() -> FormEncoding {
    app_charset(env!("DJANGO_APP_DEFAULT_CHARSET")).unwrap_or(FormEncoding::Unsupported)
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

impl FormEncoding {
    fn decode(self, bytes: &[u8], fallback: bool) -> String {
        match self {
            Self::Utf8 => match std::str::from_utf8(bytes) {
                Ok(text) => text.to_owned(),
                Err(_) if fallback => latin1(bytes),
                Err(_) => String::from_utf8_lossy(bytes).into_owned(),
            },
            Self::Single(table) => {
                let mut text = String::with_capacity(bytes.len());
                for b in bytes {
                    let cp = table[*b as usize];
                    if cp == 0xfffd && fallback {
                        return latin1(bytes);
                    }
                    text.push(char::from_u32(cp).unwrap_or(char::REPLACEMENT_CHARACTER));
                }
                text
            }
            Self::Unsupported => unreachable!(),
        }
    }
}

fn unquote(text: &str, enc: FormEncoding, plus: bool) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut ascii = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !c.is_ascii() {
            decoded.push_str(&enc.decode(&ascii, false));
            ascii.clear();
            decoded.push(c);
            continue;
        }
        if c == '%' {
            let mut probe = chars.clone();
            if let (Some(hi), Some(lo)) = (
                probe.next().and_then(|c| c.to_digit(16)),
                probe.next().and_then(|c| c.to_digit(16)),
            ) {
                ascii.push((hi * 16 + lo) as u8);
                chars = probe;
                continue;
            }
        }
        ascii.push(if plus && c == '+' { b' ' } else { c as u8 });
    }
    decoded.push_str(&enc.decode(&ascii, false));
    decoded
}

pub(super) fn form_values(raw: &[u8], encoding: FormEncoding) -> Value {
    let fields = if raw.is_empty() {
        0
    } else {
        1 + raw.iter().filter(|&&b| b == b'&').count()
    };
    if env!("DJANGO_APP_FIELD_LIMIT")
        .parse::<i64>()
        .is_ok_and(|limit| fields as i64 > limit)
    {
        return Value::None;
    }
    if matches!(encoding, FormEncoding::Unsupported) {
        return Value::Bool(false);
    }
    let text = encoding.decode(raw, true);
    let mut fields = FormFields::default();
    for field in text.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = field.split_once('=').unwrap_or((field, ""));
        fields.push(
            unquote(key, encoding, true),
            Value::text(unquote(value, encoding, true)),
        );
    }
    fields.finish()
}

#[derive(Default)]
pub(super) struct FormFields {
    indices: std::collections::HashMap<String, usize>,
    rows: Vec<(Value, Vec<Value>)>,
}

impl FormFields {
    fn push(&mut self, key: String, value: Value) {
        let rows = &mut self.rows;
        let i = *self.indices.entry(key.clone()).or_insert_with(|| {
            rows.push((Value::text(key), Vec::new()));
            rows.len() - 1
        });
        self.rows[i].1.push(value);
    }
    pub(super) fn finish(self) -> Value {
        Value::from_map_rows(
            self.rows
                .into_iter()
                .map(|(k, v)| (k, Value::list(v)))
                .collect(),
        )
    }
}

pub(super) struct MediaType {
    multipart_header_ok: bool,
    #[cfg(app_content_params)]
    pub(super) param_order: Vec<String>,
    pub(super) name: String,
    pub(super) params: std::collections::BTreeMap<String, String>,
}

impl MediaType {
    pub(super) fn parse(text: &str) -> Self {
        let mut quoted = false;
        let mut prev = '\0';
        let mut parts = text.split(|c| {
            if c == '"' && prev != '\\' {
                quoted = !quoted;
            }
            prev = c;
            c == ';' && !quoted
        });
        let name = parts.next().unwrap_or("").trim().to_lowercase();
        let mut params = std::collections::BTreeMap::new();
        #[cfg(app_content_params)]
        let mut param_order = Vec::new();
        for part in parts {
            let Some((key, value)) = part.split_once('=') else {
                continue;
            };
            let key = key.trim().to_lowercase();
            let value = value.trim();
            let mut value = match value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
                Some(v) => v.replace(r"\\", r"\").replace(r#"\""#, "\""),
                None => value.to_owned(),
            };
            let key = if let Some(key) = key.strip_suffix('*') {
                let mut pieces = value.split('\'');
                if let (Some(enc), Some(_lang), Some(body), None) =
                    (pieces.next(), pieces.next(), pieces.next(), pieces.next())
                {
                    if let Some(enc @ (FormEncoding::Utf8 | FormEncoding::Single(_))) =
                        app_charset(enc)
                    {
                        value = unquote(body, enc, false);
                    }
                }
                key.to_owned()
            } else {
                key
            };
            #[cfg(app_content_params)]
            if !params.contains_key(&key) {
                param_order.push(key.clone());
            }
            params.insert(key, value);
        }
        Self {
            name,
            params,
            #[cfg(app_content_params)]
            param_order,
            multipart_header_ok: text.is_ascii() && text.starts_with("multipart/"),
        }
    }

    pub(super) fn charset(&self) -> Option<(&str, FormEncoding)> {
        let value = self.params.get("charset")?;
        Some((value, app_charset(value)?))
    }
}

#[cfg(any(app_post, app_files))]
pub(super) fn multipart(raw: &[u8], media: &MediaType, files: &mut FormFields) -> Value {
    let Some(boundary) = media.params.get("boundary") else {
        return Value::None;
    };
    if !media.multipart_header_ok
        || boundary.is_empty()
        || boundary.len() > 201
        || boundary.ends_with(' ')
        || !boundary.bytes().all(|b| (32..=126).contains(&b))
    {
        return Value::None;
    }
    let encoding = media
        .charset()
        .map(|(_, enc)| enc)
        .unwrap_or_else(default_encoding);
    if matches!(encoding, FormEncoding::Unsupported) {
        return Value::Bool(false);
    }
    let marker = format!("--{boundary}");
    let mut rest = raw;
    let mut fields = FormFields::default();
    let mut field_count = 0i64;
    let mut file_count = 0i64;
    let mut used = 0i64;
    let field_limit = env!("DJANGO_APP_FIELD_LIMIT").parse::<i64>().ok();
    let file_limit = env!("DJANGO_APP_FILE_LIMIT").parse::<i64>().ok();
    let memory_limit = env!("DJANGO_APP_BODY_LIMIT").parse::<i64>().ok();
    let header_limit: usize = env!("DJANGO_APP_PART_HEADERS").parse().unwrap();
    while !rest.is_empty() {
        let part = match rest
            .windows(marker.len())
            .position(|w| w == marker.as_bytes())
        {
            Some(i) => {
                let end = &rest[..i];
                rest = &rest[i + marker.len()..];
                let end = end.strip_suffix(b"\n").unwrap_or(end);
                end.strip_suffix(b"\r").unwrap_or(end)
            }
            None => {
                let end = rest;
                rest = &[];
                end
            }
        };
        let head = &part[..header_limit.min(part.len())];
        let split = head.windows(4).position(|w| w == b"\r\n\r\n");
        if split.is_none() && part.len() >= header_limit {
            return Value::None;
        }
        let mut disposition = None;
        let mut base64 = false;
        #[cfg(app_files)]
        let mut content_type = String::new();
        if let Some(pos) = split {
            for line in part[..pos].split(|&b| b == b'\n') {
                let Ok(text) = std::str::from_utf8(line) else {
                    continue;
                };
                let Some((key, val)) = text.split_once(':') else {
                    continue;
                };
                match key.to_ascii_lowercase().as_str() {
                    "content-disposition" => disposition = Some(MediaType::parse(val)),
                    #[cfg(app_files)]
                    "content-type" => content_type = MediaType::parse(val).name,
                    "content-transfer-encoding" => {
                        base64 = val.trim().eq_ignore_ascii_case("base64")
                    }
                    _ => {}
                }
            }
        }
        let file = disposition
            .as_ref()
            .and_then(|d| d.params.get("filename"))
            .is_some_and(|s| !s.is_empty());
        if !file {
            field_count += 1;
            if field_limit.is_some_and(|limit| field_count - 2 > limit) {
                return Value::None;
            }
        }
        let Some(key) = disposition.as_ref().and_then(|d| d.params.get("name")) else {
            continue;
        };
        let key = encoding.decode(key.trim_ascii().as_bytes(), false);
        let data = &part[split.unwrap() + 4..];
        if file {
            file_count += 1;
            if file_limit.is_some_and(|limit| file_count > limit) {
                return Value::None;
            }
            let decoded = if base64 {
                match super::super::base64_decode(data, false, false) {
                    Ok(bytes) => Some(bytes),
                    Err(_) => return Value::None,
                }
            } else {
                None
            };
            #[cfg(app_files)]
            if let Some(name) = disposition.as_ref().and_then(|d| d.params.get("filename")).and_then(|n| upload_name::sanitize(n)) {
                let data = decoded.as_deref().unwrap_or(data);
                files.push(key, Value::dictionary(vec![
                    ("name".into(), Value::text(name)),
                    ("size".into(), Value::Int(data.len().to_string())),
                    ("content_type".into(), Value::text(content_type)),
                    ("data".into(), Value::Bytes(data.to_vec())),
                    ("pos".into(), Value::Int("0".into())),
                ]));
            }
            continue;
        }
        used += (key.chars().count() + 2 + data.len()) as i64;
        if memory_limit.is_some_and(|limit| used > limit) {
            return Value::None;
        }
        let value = if base64 {
            super::super::base64_decode(data, false, false).ok()
        } else {
            None
        };
        fields.push(
            key,
            Value::text(encoding.decode(value.as_deref().unwrap_or(data), false)),
        );
    }
    fields.finish()
}
