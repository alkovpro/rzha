// Work on raw POSIX filename bytes. UTF-8 strings retain their input type.
fn filesystem_path(value: Value, state: &State) -> Result<Value, PyError> {
    let value = if let Value::Instance(obj) = &value {
        if let Some(member) = obj.0.class_member("__fspath__") {
            let result = value.bind_member(member, state)?.user_call(state, vec![])?;
            if !matches!(result, Value::Str(_) | Value::Bytes(_)) {
                return Err("TypeError: __fspath__ must return str or bytes".into());
            }
            result
        } else {
            value
        }
    } else {
        value
    };
    match value {
        Value::Str(_) | Value::Bytes(_) => Ok(value),
        other => Err(format!(
            "TypeError: expected str, bytes or os.PathLike object, not {}",
            other.type_name()
        )
        .into()),
    }
}
fn path_bytes(value: Value, state: &State) -> Result<(Vec<u8>, bool), PyError> {
    match filesystem_path(value, state)? {
        Value::Str(s) => Ok((s.as_bytes().to_vec(), true)),
        Value::Bytes(b) => Ok((b, false)),
        _ => unreachable!(),
    }
}
fn join_component(path: &mut Vec<u8>, part: &[u8]) {
    if part.starts_with(b"/") {
        path.clear();
    } else if !path.is_empty() && !path.ends_with(b"/") {
        path.push(b'/');
    }
    path.extend_from_slice(part);
}
fn normalize_posix(path: &[u8]) -> Vec<u8> {
    let leading = path.iter().take_while(|b| **b == b'/').count();
    let mut components: Vec<&[u8]> = Vec::new();
    for part in path.split(|b| *b == b'/') {
        match part {
            b"" | b"." => (),
            b".." if components.last().is_some_and(|p| *p != b"..") => {
                components.pop();
            }
            b".." if leading > 0 => (),
            component => components.push(component),
        }
    }
    let mut result = vec![
        b'/';
        if leading == 2 {
            2
        } else {
            usize::from(leading != 0)
        }
    ];
    for part in components {
        join_component(&mut result, part);
    }
    if result.is_empty() {
        result.push(b'.');
    }
    result
}
fn absolute_posix(path: &[u8]) -> Result<Vec<u8>, PyError> {
    if path.starts_with(b"/") {
        return Ok(normalize_posix(path));
    }
    let cwd = std::env::current_dir().map_err(file_error)?;
    #[cfg(unix)]
    let mut bytes = {
        use std::os::unix::ffi::OsStrExt;
        cwd.as_os_str().as_bytes().to_vec()
    };
    #[cfg(not(unix))]
    let mut bytes = cwd.to_string_lossy().as_bytes().to_vec();
    join_component(&mut bytes, path);
    Ok(normalize_posix(&bytes))
}
#[cfg(unix)]
fn descriptor_metadata(fd: i32) -> std::io::Result<std::fs::Metadata> {
    use std::os::fd::FromRawFd;
    // File owns only the successful duplicate. The caller retains its descriptor.
    let copy = unsafe { native_io_dup(fd) };
    if copy < 0 {
        return Err(std::io::Error::last_os_error());
    }
    unsafe { std::fs::File::from_raw_fd(copy) }.metadata()
}
#[cfg(unix)]
extern "C" {
    #[link_name = "dup"]
    fn native_io_dup(fd: i32) -> i32;
}
#[cfg(unix)]
fn path_identity(meta: std::fs::Metadata) -> Value {
    use std::os::unix::fs::MetadataExt;
    Value::Tuple(vec![
        Value::Int(meta.dev().to_string()),
        Value::Int(meta.ino().to_string()),
    ])
}
#[cfg(unix)]
fn resolve_posix_path(input: &[u8], strict: bool) -> Result<Vec<u8>, PyError> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    use std::path::PathBuf;
    enum Step {
        Part(Vec<u8>),
        Finish(PathBuf),
    }
    let parts = |p: &[u8]| {
        p.split(|b| *b == b'/')
            .rev()
            .filter(|c| !c.is_empty() && *c != b".")
            .map(|c| Step::Part(c.to_vec()))
            .collect::<Vec<_>>()
    };
    let mut pending = parts(input);
    let mut path = if input.starts_with(b"/") {
        PathBuf::from("/")
    } else {
        std::env::current_dir().map_err(file_error)?
    };
    let mut seen = std::collections::HashMap::<PathBuf, Option<PathBuf>>::new();
    let mut unresolved_loop = false;
    while let Some(step) = pending.pop() {
        let name = match step {
            Step::Finish(link) => {
                seen.insert(link, Some(path.clone()));
                continue;
            }
            Step::Part(name) => name,
        };
        if name == b".." {
            path.pop();
            continue;
        }
        path.push(std::ffi::OsStr::from_bytes(&name));
        if unresolved_loop {
            continue;
        }
        if name.contains(&0) {
            return Err("ValueError: embedded null byte".into());
        }
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_symlink() => (),
            Err(err) if strict => return Err(file_error(err).into()),
            _ => continue,
        }
        match seen.get(&path) {
            Some(Some(resolved)) => {
                path = resolved.clone();
                continue;
            }
            Some(None) => {
                if strict {
                    let error = std::fs::metadata(&path)
                        .err()
                        .map(file_error)
                        .unwrap_or_else(|| "OSError: symbolic link loop".into());
                    return Err(error.into());
                }
                // CPython 3.11 appends the rest lexically after the first loop.
                unresolved_loop = true;
                continue;
            }
            None => (),
        }
        let target = std::fs::read_link(&path).map_err(file_error)?;
        seen.insert(path.clone(), None);
        pending.push(Step::Finish(path.clone()));
        if target.is_absolute() {
            path = PathBuf::from("/");
        } else {
            path.pop();
        }
        pending.extend(parts(target.as_os_str().as_bytes()));
    }
    Ok(path.into_os_string().into_vec())
}
fn posix_path(
    op: &str,
    value: Value,
    rest: Option<Value>,
    state: &State,
) -> Result<Value, PyError> {
    let matches_metadata = |m: std::fs::Metadata| match op {
        "exists" => true,
        "isdir" => m.is_dir(),
        "isfile" => m.is_file(),
        _ => false,
    };
    #[cfg(unix)]
    if matches!(
        op,
        "exists" | "isdir" | "isfile" | "identity" | "fd_identity"
    ) {
        if let Some(n) = value.number() {
            let fd: i32 = n
                .parse()
                .map_err(|_| "OverflowError: file descriptor out of range")?;
            let meta = descriptor_metadata(fd);
            return if matches!(op, "identity" | "fd_identity") {
                Ok(path_identity(meta.map_err(file_error)?))
            } else {
                Ok(Value::Bool(meta.is_ok_and(matches_metadata)))
            };
        }
        if op == "fd_identity" {
            return Err("TypeError: file descriptor must be an integer".into());
        }
    }
    let (mut path, text) = match path_bytes(value, state) {
        Err(err)
            if matches!(op, "exists" | "isdir" | "isfile" | "islink" | "lexists")
                && (err.matches_kind("OSError") || err.matches_kind("ValueError")) =>
        {
            return Ok(Value::Bool(false))
        }
        result => result?,
    };
    match op {
        #[cfg(unix)]
        "identity" => {
            use std::os::unix::ffi::OsStrExt;
            if path.contains(&0) {
                return Err("ValueError: embedded null byte".into());
            }
            let meta = std::fs::metadata(std::ffi::OsStr::from_bytes(&path)).map_err(file_error)?;
            return Ok(path_identity(meta));
        }
        "join" => {
            let Some(Value::Tuple(parts)) = rest else {
                unreachable!()
            };
            for item in parts {
                let (part, other_text) = path_bytes(item, state)?;
                if text != other_text {
                    return Err("TypeError: Can't mix strings and bytes in path components".into());
                }
                join_component(&mut path, &part);
            }
        }
        "exists" | "isdir" | "isfile" | "islink" | "lexists" => {
            #[cfg(unix)]
            let name = {
                use std::os::unix::ffi::OsStrExt;
                std::ffi::OsStr::from_bytes(&path)
            };
            #[cfg(not(unix))]
            let name = std::ffi::OsStr::new(
                std::str::from_utf8(&path)
                    .map_err(|_| "UnsupportedOperation: filename encoding")?,
            );
            let result = if op == "lexists" {
                std::fs::symlink_metadata(name).is_ok()
            } else if op == "islink" {
                std::fs::symlink_metadata(name).is_ok_and(|m| m.is_symlink())
            } else {
                std::fs::metadata(name).is_ok_and(matches_metadata)
            };
            return Ok(Value::Bool(result));
        }
        #[cfg(unix)]
        "realpath" => path = resolve_posix_path(&path, rest.as_ref().is_some_and(Value::truth))?,
        "expanduser" if path.first() == Some(&b'~') => {
            let end = path.iter().position(|b| *b == b'/').unwrap_or(path.len());
            let user = &path[1..end];
            let home = if user.is_empty() {
                match state.posix_environ().index(Value::Bytes(b"HOME".to_vec())) {
                    Ok(Value::Bytes(value)) => Some(value),
                    _ => account_db::home_dir(None)?,
                }
            } else {
                if !text && !user.is_ascii() {
                    return Err("UnicodeDecodeError: account name must be ASCII".into());
                }
                account_db::home_dir(Some(user))?
            };
            if let Some(mut home) = home {
                while home.last() == Some(&b'/') {
                    home.pop();
                }
                home.extend_from_slice(&path[end..]);
                if home.is_empty() {
                    home.push(b'/');
                }
                path = home;
            }
        }
        "expanduser" => (),
        "splitext" => {
            let base = path.iter().rposition(|b| *b == b'/').map_or(0, |i| i + 1);
            let dot = path[base..]
                .iter()
                .rposition(|b| *b == b'.')
                .filter(|i| path[base..base + i].iter().any(|b| *b != b'.'));
            let ext = path.split_off(dot.map_or(path.len(), |i| base + i));
            return Ok(Value::Tuple(vec![
                path_value(path, text)?,
                path_value(ext, text)?,
            ]));
        }
        "dirname" | "split" => {
            let split = path.iter().rposition(|b| *b == b'/').map_or(0, |i| i + 1);
            let tail = path.split_off(split);
            if let Some(i) = path.iter().rposition(|b| *b != b'/') {
                path.truncate(i + 1);
            }
            if op == "split" {
                return Ok(Value::Tuple(vec![
                    path_value(path, text)?,
                    path_value(tail, text)?,
                ]));
            }
        }
        "isabs" => return Ok(Value::Bool(path.starts_with(b"/"))),
        "normcase" => (),
        "normpath" => path = normalize_posix(&path),
        "abspath" => path = absolute_posix(&path)?,
        "relpath" => {
            let start = match rest {
                None | Some(Value::None) => Vec::new(),
                Some(value) => {
                    let (start, start_text) = path_bytes(value, state)?;
                    if text != start_text {
                        return Err(
                            "TypeError: Can't mix strings and bytes in path components".into()
                        );
                    }
                    start
                }
            };
            let base = absolute_posix(&start)?;
            let absolute = absolute_posix(&path)?;
            let mut base = base
                .split(|b| *b == b'/')
                .filter(|p| !p.is_empty())
                .peekable();
            let mut target = absolute
                .split(|b| *b == b'/')
                .filter(|p| !p.is_empty())
                .peekable();
            while base.peek().is_some() && base.peek() == target.peek() {
                base.next();
                target.next();
            }
            path.clear();
            for part in base.map(|_| &b".."[..]).chain(target) {
                join_component(&mut path, part);
            }
            if path.is_empty() {
                path.push(b'.');
            }
        }
        _ => unreachable!(),
    }
    path_value(path, text)
}
fn path_value(path: Vec<u8>, text: bool) -> Result<Value, PyError> {
    Ok(if text {
        Value::text(
            String::from_utf8(path)
                .map_err(|_| "UnsupportedOperation: non-UTF-8 cwd for a text path")?,
        )
    } else {
        Value::Bytes(path)
    })
}

fn put_environment(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [name, value]: [Value; 2] = args
        .pos
        .try_into()
        .map_err(|_| "TypeError: putenv expects two positional arguments")?;
    if !args.keywords.is_empty() {
        return Err("TypeError: putenv takes no keywords".into());
    }
    let name = std::ffi::CString::new(path_bytes(name, state)?.0)
        .map_err(|_| "ValueError: embedded null byte")?;
    let value = std::ffi::CString::new(path_bytes(value, state)?.0)
        .map_err(|_| "ValueError: embedded null byte")?;
    if name.as_bytes().contains(&b'=') {
        return Err("ValueError: illegal environment variable name".into());
    }
    state.posix_environ();
    state.audit_event(
        "os.putenv",
        vec![
            Value::Bytes(name.as_bytes().to_vec()),
            Value::Bytes(value.as_bytes().to_vec()),
        ],
    )?;
    #[cfg(unix)]
    {
        extern "C" {
            fn setenv(
                name: *const std::os::raw::c_char,
                value: *const std::os::raw::c_char,
                overwrite: std::os::raw::c_int,
            ) -> std::os::raw::c_int;
        }
        if unsafe { setenv(name.as_ptr(), value.as_ptr(), 1) } != 0 {
            return Err(file_error(std::io::Error::last_os_error()).into());
        }
        Ok(Value::None)
    }
    #[cfg(not(unix))]
    Err("UnsupportedOperation: putenv requires POSIX".into())
}
