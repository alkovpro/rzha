// File-backed subset of tokenize.open used by the linecache adapter.
fn coding_cookie(line: &[u8]) -> Option<String> {
    let line = line.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(line);
    let line = &line[line.iter().position(|b| !matches!(b, b' ' | b'\t' | 12))?..];
    if line.first() != Some(&b'#') {
        return None;
    }
    for (i, token) in line.windows(6).enumerate() {
        if token != b"coding" || !matches!(line.get(i + 6), Some(b':' | b'=')) {
            continue;
        }
        let tail = &line[i + 7..];
        let start = tail.iter().position(|b| !matches!(b, b' ' | b'\t'))?;
        let name = &tail[start..];
        let len = name
            .iter()
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
            .count();
        if len > 0 {
            return Some(
                String::from_utf8_lossy(&name[..len])
                    .to_ascii_lowercase()
                    .replace('_', "-"),
            );
        }
    }
    None
}

fn file_stamp(metadata: &std::fs::Metadata) -> Value {
    use std::os::unix::fs::MetadataExt;
    // CPython's linecache compares st_size and st_mtime (a float in seconds).
    Value::Tuple(vec![
        Value::Int(metadata.len().to_string()),
        Value::Float(metadata.mtime() as f64 + metadata.mtime_nsec() as f64 / 1e9),
    ])
}
fn source_stamp(path: Value) -> Result<Value, String> {
    Ok(std::fs::metadata(string_value(&path)?)
        .ok()
        .as_ref()
        .map_or(Value::None, file_stamp))
}
fn source_lines(path: Value, search_roots: bool) -> Result<Value, String> {
    match source_entry(path, search_roots)? {
        Value::Tuple(mut entry) => Ok(entry.pop().unwrap()),
        _ => Ok(Value::None),
    }
}
fn source_entry(path: Value, search_roots: bool) -> Result<Value, String> {
    use std::io::Read;
    let filename = string_value(&path)?;
    if filename.is_empty() || (filename.starts_with('<') && filename.ends_with('>')) {
        return Ok(Value::None);
    }
    let requested = std::path::Path::new(filename);
    let file = match std::fs::File::open(requested) {
        Ok(f) => Some((requested.to_path_buf(), f)),
        Err(_) if search_roots && !requested.is_absolute() && !requested.exists() => {
            SOURCE_ROOTS.iter().find_map(|root| {
                let path = std::path::Path::new(root).join(requested);
                std::fs::File::open(&path).ok().map(|f| (path, f))
            })
        }
        _ => None,
    };
    let Some((resolved, mut file)) = file else {
        return Ok(Value::None);
    };
    let Ok(meta) = file.metadata() else {
        return Ok(Value::None);
    };
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes).is_err() {
        return Ok(Value::None);
    }
    let bom = bytes.starts_with(&[0xef, 0xbb, 0xbf]);
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    let mut lines = bytes.split(|b| *b == b'\n');
    let first = lines.next().unwrap_or_default();
    let leading = first
        .iter()
        .copied()
        .find(|b| !matches!(b, b' ' | b'\t' | 12 | b'\r'));
    let encoding = coding_cookie(first).or_else(|| {
        if matches!(leading, None | Some(b'#')) {
            lines.next().and_then(coding_cookie)
        } else {
            None
        }
    });
    let utf8 = matches!(
        encoding.as_deref(),
        None | Some("utf-8" | "utf8" | "utf-8-sig" | "u8")
    );
    if bom && !matches!(encoding.as_deref(), None | Some("utf-8" | "utf-8-sig")) {
        return Ok(Value::None);
    }
    let source = if utf8 {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return Ok(Value::None);
        };
        text.to_owned()
    } else {
        match encoding.as_deref().unwrap() {
            "ascii" | "us-ascii" if !bytes.is_ascii() => return Ok(Value::None),
            "ascii" | "us-ascii" | "latin-1" | "latin1" | "iso-8859-1" | "iso8859-1" => {
                bytes.iter().copied().map(char::from).collect()
            }
            other => return Err(format!("UnsupportedOperation: source encoding {other}")),
        }
    };
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut result = Vec::new();
    for line in source.split_inclusive('\n') {
        let mut text = line.to_owned();
        if !text.ends_with('\n') {
            text.push('\n');
        }
        result.push(Value::text(text));
    }
    Ok(Value::Tuple(vec![
        file_stamp(&meta),
        Value::text(resolved.to_string_lossy().into_owned()),
        Value::list(result),
    ]))
}

fn file_error(e: std::io::Error) -> String {
    let kind = match e.kind() {
        std::io::ErrorKind::NotFound => "FileNotFoundError",
        std::io::ErrorKind::PermissionDenied => "PermissionError",
        std::io::ErrorKind::IsADirectory => "IsADirectoryError",
        _ => "OSError",
    };
    format!("{kind}: {e}")
}
fn native_extremum(state: &State, min: bool, mut args: Vec<Value>) -> Result<Value, PyError> {
    let mut iter: FallibleIter = if args.len() == 1 {
        args.pop().unwrap().checked_iter()?
    } else {
        Box::new(args.into_iter().map(Ok))
    };
    let mut best = iter.next().ok_or("ValueError: empty sequence")??;
    for item in iter {
        let item = item?;
        if rich_compare(
            state,
            item.clone(),
            if min { "<" } else { ">" },
            best.clone(),
        )?
        .truth()
        {
            best = item;
        }
    }
    Ok(best)
}
fn decode_bytes(args: Vec<Value>) -> Result<Value, PyError> {
    let mut args = args.into_iter();
    let data = args.next().unwrap();
    if !matches!(&data, Value::Bytes(_)) {
        return Err("TypeError: decoding requires bytes".into());
    }
    data.call_method("decode", args.collect())
}
fn bytes_coding_search(subject: Value) -> Result<Value, String> {
    let Value::Bytes(bytes) = subject else {
        return Err("TypeError: expected bytes".into());
    };
    for (start, w) in bytes.windows(7).enumerate() {
        if &w[..6] != b"coding" || !matches!(w[6], b':' | b'=') {
            continue;
        }
        let mut from = start + 7;
        while bytes
            .get(from)
            .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 11 | 12))
        {
            from += 1;
        }
        let end = from
            + bytes[from..]
                .iter()
                .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
                .count();
        if end > from {
            return Ok(Value::Match(std::rc::Rc::new(RegexMatch {
                text: "".into(),
                bytes: Some(bytes),
                start,
                end,
                first: start,
                last: end,
                capture: true,
                subgroup: Some((from, end)),
                groups: None,
            })));
        }
    }
    Ok(Value::None)
}
