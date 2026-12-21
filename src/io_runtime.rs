// The descriptor may be borrowed (closefd=False), or even closed separately
// by Python code. Use POSIX syscalls without claiming Rust OwnedFd exclusivity.
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::os::fd::{FromRawFd, IntoRawFd};
struct Descriptor {
    fd: i32,
    owned: bool,
}
mod posix_io {
    extern "C" {
        pub fn read(fd: i32, buf: *mut std::ffi::c_void, count: usize) -> isize;
        pub fn write(fd: i32, buf: *const std::ffi::c_void, count: usize) -> isize;
        pub fn lseek(fd: i32, offset: i64, whence: i32) -> i64;
        pub fn close(fd: i32) -> i32;
        pub fn dup(fd: i32) -> i32;
        pub fn isatty(fd: i32) -> i32;
    }
}
impl Drop for Descriptor {
    fn drop(&mut self) {
        if self.owned {
            unsafe { posix_io::close(self.fd) };
        }
    }
}
impl Read for Descriptor {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        let n = unsafe { posix_io::read(self.fd, b.as_mut_ptr().cast(), b.len()) };
        if n < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(n as usize)
        }
    }
}
impl Write for Descriptor {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = unsafe { posix_io::write(self.fd, b.as_ptr().cast(), b.len()) };
        if n < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(n as usize)
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Seek for Descriptor {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let (offset, whence) = match pos {
            SeekFrom::Start(n) => (
                i64::try_from(n).map_err(|_| io::ErrorKind::InvalidInput)?,
                0,
            ),
            SeekFrom::Current(n) => (n, 1),
            SeekFrom::End(n) => (n, 2),
        };
        let p = unsafe { posix_io::lseek(self.fd, offset, whence) };
        if p < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(p as u64)
        }
    }
}
struct WriteSide(io::BufWriter<Descriptor>);
impl Read for WriteSide {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.0.flush()?;
        self.0.get_mut().read(b)
    }
}
impl Seek for WriteSide {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}
type FileBuffers = io::BufReader<WriteSide>;
#[derive(Clone)]
struct FileStream(std::rc::Rc<NativeStream>);
impl std::ops::Deref for FileStream {
    type Target = NativeStream;
    fn deref(&self) -> &NativeStream {
        &self.0
    }
}
impl PartialEq for FileStream {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}
struct TextLayer {
    buffer: FileStream,
    write_through: bool,
    pending: std::cell::RefCell<Vec<u8>>,
}
struct NativeStream {
    name: Value,
    mode: String,
    read: bool,
    write: bool,
    raw: bool,
    closefd: bool,
    line_buffering: bool,
    encoding: Option<String>,
    newline: Option<String>,
    wrapper: Option<TextLayer>,
    handle: std::rc::Rc<std::cell::RefCell<Option<FileBuffers>>>,
}
impl NativeStream {
    fn kind(&self) -> &'static str {
        if self.encoding.is_some() {
            "TextIOWrapper"
        } else if self.raw {
            "FileIO"
        } else if self.read && self.write {
            "BufferedRandom"
        } else if self.read {
            "BufferedReader"
        } else {
            "BufferedWriter"
        }
    }
    fn drain_text(&self, h: &mut FileBuffers) -> Result<(), String> {
        if let Some(layer) = &self.wrapper {
            let mut bytes = layer.pending.borrow_mut();
            let mut written = 0;
            while written < bytes.len() {
                let result = h.get_mut().0.write(&bytes[written..]);
                match result {
                    Ok(0) => {
                        bytes.drain(..written);
                        return Err(file_error(io::ErrorKind::WriteZero.into()));
                    }
                    Ok(n) => written += n,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        bytes.drain(..written);
                        return Err(file_error(error));
                    }
                }
            }
            bytes.clear();
        }
        Ok(())
    }
    fn close(&self) -> Result<Value, String> {
        if let Some(mut h) = self.handle.borrow_mut().take() {
            self.drain_text(&mut h)?;
            h.get_mut().0.flush().map_err(file_error)?;
        }
        Ok(Value::None)
    }
    fn method(&self, method: &str, args: &[Value]) -> Result<Value, String> {
        if method == "close" && args.is_empty() {
            return self.close();
        }
        let mut handle = self.handle.borrow_mut();
        let h = handle
            .as_mut()
            .ok_or("ValueError: I/O operation on closed file.")?;
        if matches!(method, "read" | "readline" | "flush" | "seek" | "tell") {
            self.drain_text(h)?;
        }
        let fd = h.get_ref().0.get_ref().fd;
        let int = |n: u64| Value::Int(n.to_string());
        match (method, args) {
            ("fileno", []) => Ok(Value::Int(fd.to_string())),
            ("flush", []) => {
                h.get_mut().0.flush().map_err(file_error)?;
                Ok(Value::None)
            }
            ("readable", []) => Ok(Value::Bool(self.read)),
            ("writable", []) => Ok(Value::Bool(self.write)),
            ("isatty", []) => Ok(Value::Bool(unsafe { posix_io::isatty(fd) } != 0)),
            ("seekable", []) => Ok(Value::Bool(unsafe { posix_io::lseek(fd, 0, 1) } >= 0)),
            ("tell", []) => Ok(int(h.stream_position().map_err(file_error)?)),
            ("seek", [offset]) | ("seek", [offset, _]) => {
                let offset = io_integer(offset)?;
                let whence = args.get(1).map(io_integer).transpose()?.unwrap_or(0);
                if self.encoding.is_some() && whence != 0 && offset != 0 {
                    return Err("UnsupportedOperation: nonzero relative text seek".into());
                }
                let pos = match whence {
                    0 => SeekFrom::Start(
                        offset
                            .try_into()
                            .map_err(|_| "ValueError: negative seek position")?,
                    ),
                    1 => SeekFrom::Current(offset),
                    2 => SeekFrom::End(offset),
                    _ => return Err("ValueError: invalid whence".into()),
                };
                Ok(int(h.seek(pos).map_err(file_error)?))
            }
            ("read" | "readline", []) | ("read" | "readline", [_]) => {
                if !self.read {
                    return Err("UnsupportedOperation: not readable".into());
                }
                let size = match args.first() {
                    None | Some(Value::None) => -1,
                    Some(v) => io_integer(v)?,
                };
                if method == "read" && size < -1 && self.encoding.is_none() && !self.raw {
                    return Err("ValueError: read length must be non-negative or -1".into());
                }
                let limit = if size < 0 { u64::MAX } else { size as u64 };
                if self.encoding.is_some() {
                    return read_text(h, self.newline.as_deref(), method == "readline", limit);
                }
                let mut bytes = Vec::new();
                if method == "readline" {
                    h.take(limit)
                        .read_until(b'\n', &mut bytes)
                        .map_err(file_error)?;
                } else if self.raw && size >= 0 {
                    let size = size as usize;
                    bytes
                        .try_reserve_exact(size)
                        .map_err(|_| "MemoryError: read size too large")?;
                    bytes.resize(size, 0);
                    let n = h.read(&mut bytes).map_err(file_error)?;
                    bytes.truncate(n);
                } else {
                    h.take(limit).read_to_end(&mut bytes).map_err(file_error)?;
                }
                Ok(Value::Bytes(bytes))
            }
            ("write", [value]) => {
                if !self.write {
                    return Err("UnsupportedOperation: not writable".into());
                }
                let (data, n) = match (&self.encoding, value) {
                    (None, Value::Bytes(b)) => (b.as_slice(), b.len()),
                    (Some(_), Value::Str(s)) => (s.as_bytes(), s.chars().count()),
                    _ => return Err("TypeError: write argument has incorrect type".into()),
                };
                let translated;
                let data = if self.encoding.is_some()
                    && matches!(self.newline.as_deref(), Some("\r" | "\r\n"))
                {
                    translated =
                        string_value(value)?.replace('\n', self.newline.as_deref().unwrap());
                    translated.as_bytes()
                } else {
                    data
                };
                if !h.buffer().is_empty() {
                    h.seek(SeekFrom::Current(0)).map_err(file_error)?;
                }
                if self.raw {
                    return Ok(int(
                        h.get_mut().0.get_mut().write(data).map_err(file_error)? as u64,
                    ));
                }
                let flush_line =
                    self.line_buffering && data.iter().any(|b| matches!(b, b'\r' | b'\n'));
                if let Some(layer) = &self.wrapper {
                    layer.pending.borrow_mut().extend_from_slice(data);
                    if layer.write_through || flush_line || layer.pending.borrow().len() >= 8192 {
                        self.drain_text(h)?;
                    }
                } else {
                    h.get_mut().0.write_all(data).map_err(file_error)?;
                }
                if flush_line {
                    h.get_mut().0.flush().map_err(file_error)?;
                }
                Ok(int(n as u64))
            }
            _ => Err(format!(
                "UnsupportedOperation: unsupported file method {method} or arguments"
            )),
        }
    }
}
fn io_integer(value: &Value) -> Result<i64, String> {
    value
        .number()
        .ok_or("TypeError: integer required")?
        .parse()
        .map_err(|_| "OverflowError: integer exceeds native I/O range".into())
}
fn read_text(
    h: &mut impl BufRead,
    newline: Option<&str>,
    line: bool,
    limit: u64,
) -> Result<Value, String> {
    let mut s = String::new();
    let mut consumed = 0;
    let mut previous_cr = false;
    while consumed < limit {
        let Some(&first) = h.fill_buf().map_err(file_error)?.first() else {
            break;
        };
        h.consume(1);
        let c = if newline.is_none() && first == b'\r' {
            if h.fill_buf().map_err(file_error)?.first() == Some(&b'\n') {
                h.consume(1);
            }
            '\n'
        } else if first.is_ascii() {
            first as char
        } else {
            let n = match first {
                0xc2..=0xdf => 2,
                0xe0..=0xef => 3,
                0xf0..=0xf4 => 4,
                _ => return Err("UnicodeDecodeError: invalid UTF-8 start byte".into()),
            };
            let mut buf = [first; 4];
            h.read_exact(&mut buf[1..n]).map_err(|e| {
                if e.kind() == io::ErrorKind::UnexpectedEof {
                    "UnicodeDecodeError: unexpected end of UTF-8 data".into()
                } else {
                    file_error(e)
                }
            })?;
            std::str::from_utf8(&buf[..n])
                .map_err(|_| "UnicodeDecodeError: invalid UTF-8 sequence")?
                .chars()
                .next()
                .unwrap()
        };
        s.push(c);
        consumed += 1;
        if line {
            let at_end = match newline {
                Some("") if c == '\r' => {
                    if consumed < limit && h.fill_buf().map_err(file_error)?.first() == Some(&b'\n')
                    {
                        h.consume(1);
                        s.push('\n');
                    }
                    true
                }
                Some("\r") => c == '\r',
                Some("\r\n") => previous_cr && c == '\n',
                _ => c == '\n',
            };
            if at_end {
                break;
            }
            previous_cr = c == '\r';
        }
    }
    Ok(Value::text(s))
}
fn io_text_encoding(args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() || !(1..=2).contains(&args.pos.len()) {
        return Err("TypeError: text_encoding requires one or two positional arguments".into());
    }
    if let Some(v) = args.pos.get(1) {
        let _: i32 = io_integer(v)?
            .try_into()
            .map_err(|_| "OverflowError: stacklevel exceeds C int")?;
    }
    Ok(if matches!(args.pos[0], Value::None) {
        Value::text(IO_ENCODING_DEFAULT.into())
    } else {
        args.pos[0].clone()
    })
}
fn io_bound_read(slot: &str, mut args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() || args.pos.is_empty() {
        return Err("TypeError: read requires positional arguments".into());
    }
    let Value::File(file) = args.pos.remove(0) else {
        return Err("TypeError: expected file".into());
    };
    Ok(file.method(&slot[4..], &args.pos)?)
}
fn io_fileio(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let mut a = args.bind(
        &["file", "mode", "closefd", "opener"],
        4,
        0,
        vec![
            None,
            Some(Value::text("r".into())),
            Some(Value::Bool(true)),
            Some(Value::None),
        ],
        false,
        false,
    )?;
    let mode = string_value(&a[1])?;
    if !mode.bytes().all(|c| b"rwax+b".contains(&c)) {
        return Err(format!("ValueError: invalid mode: {mode}").into());
    }
    if mode.bytes().filter(|c| b"rwax".contains(c)).count() != 1
        || mode.bytes().filter(|c| *c == b'+').count() > 1
    {
        return Err("ValueError: Must have exactly one of create/read/write/append mode and at most one plus".into());
    }
    a[1] = Value::text(format!("{}b", mode.replace('b', "")));
    a.splice(
        2..2,
        [
            Value::Int("0".into()),
            Value::None,
            Value::None,
            Value::None,
        ],
    );
    io_open(
        state,
        CallArgs {
            pos: a,
            keywords: vec![],
        },
    )
}
fn io_open_code(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let a = args.bind(&["path"], 1, 1, vec![None], false, false)?;
    if !matches!(a[0], Value::Str(_)) {
        return Err(format!(
            "TypeError: open_code() argument 'path' must be str, not {}",
            a[0].type_name()
        )
        .into());
    }
    io_open(
        state,
        CallArgs {
            pos: vec![a[0].clone(), Value::text("rb".into())],
            keywords: vec![],
        },
    )
}
fn io_open(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let a = args.bind(
        &[
            "file",
            "mode",
            "buffering",
            "encoding",
            "errors",
            "newline",
            "closefd",
            "opener",
        ],
        8,
        0,
        vec![
            None,
            Some(Value::text("r".into())),
            Some(Value::Int("-1".into())),
            Some(Value::None),
            Some(Value::None),
            Some(Value::None),
            Some(Value::Bool(true)),
            Some(Value::None),
        ],
        false,
        false,
    )?;
    let mode = string_value(&a[1])?;
    let mut flags = std::collections::BTreeSet::new();
    if !mode
        .chars()
        .all(|c| "rwxa+bt".contains(c) && flags.insert(c))
        || mode.chars().filter(|c| "rwxa".contains(*c)).count() != 1
        || flags.contains(&'b') && flags.contains(&'t')
    {
        return Err(format!("ValueError: invalid mode: {mode:?}").into());
    }
    let binary = flags.contains(&'b');
    let buffer: i32 = io_integer(&a[2])?
        .try_into()
        .map_err(|_| "OverflowError: buffering exceeds C int")?;
    if !binary && buffer == 0 {
        return Err("ValueError: can't have unbuffered text I/O".into());
    }
    if binary && a[3..6].iter().any(|v| !matches!(v, Value::None)) {
        return Err("ValueError: binary mode doesn't take encoding, errors, or newline".into());
    }
    let encoding = if binary {
        None
    } else {
        let name = match &a[3] {
            Value::None => IO_LOCALE_ENCODING,
            Value::Str(s) if s.as_ref() == "locale" => IO_LOCALE_ENCODING,
            v => string_value(v)?,
        };
        if !matches!(
            name.to_ascii_lowercase().replace('_', "-").as_str(),
            "utf-8" | "utf8"
        ) {
            return Err(format!("UnsupportedOperation: text encoding {name}").into());
        }
        Some(name.to_owned())
    };
    if !(matches!(a[4], Value::None) || a[4].named("strict"))
        || !(matches!(a[5], Value::None) || a[5].named("\n"))
        || !matches!(a[7], Value::None)
    {
        return Err(
            "UnsupportedOperation: unsupported file error handler, newline, or opener".into(),
        );
    }
    let update = flags.contains(&'+');
    let read = update || flags.contains(&'r');
    let write = update || !flags.contains(&'r');
    let owned = a[6].truth();
    let fd = if a[0].number().is_some() {
        let fd: i32 = io_integer(&a[0])?
            .try_into()
            .map_err(|_| "OverflowError: descriptor exceeds C int")?;
        if fd < 0 {
            return Err(format!("ValueError: negative file descriptor: {fd}").into());
        }
        let copy = unsafe { posix_io::dup(fd) };
        if copy < 0 {
            return Err(file_error(io::Error::last_os_error()).into());
        }
        let check = unsafe { std::fs::File::from_raw_fd(copy) };
        if check.metadata().map_err(file_error)?.is_dir() {
            return Err("IsADirectoryError: expected a file".into());
        }
        fd
    } else {
        if !owned {
            return Err("ValueError: Cannot use closefd=False with file name".into());
        }
        use std::os::unix::ffi::OsStrExt;
        let (path, _) = path_bytes(a[0].clone(), state)?;
        let f = std::fs::OpenOptions::new()
            .read(read)
            .write(write)
            .append(flags.contains(&'a'))
            .create(flags.contains(&'w') || flags.contains(&'a'))
            .create_new(flags.contains(&'x'))
            .truncate(flags.contains(&'w'))
            .open(std::ffi::OsStr::from_bytes(&path))
            .map_err(file_error)?;
        if f.metadata().map_err(file_error)?.is_dir() {
            return Err("IsADirectoryError: expected a file".into());
        }
        f.into_raw_fd()
    };
    let mut descriptor = Descriptor { fd, owned };
    if flags.contains(&'a') {
        if let Err(e) = descriptor.seek(SeekFrom::End(0)) {
            if e.kind() != io::ErrorKind::NotSeekable {
                return Err(file_error(e).into());
            }
        }
    }
    let capacity = if buffer <= 1 {
        8192
    } else {
        usize::try_from(buffer).map_err(|_| "OverflowError: buffer size")?
    };
    let writer = WriteSide(io::BufWriter::with_capacity(
        if buffer == 0 { 0 } else { capacity },
        descriptor,
    ));
    let stream = NativeStream {
        name: a[0].clone(),
        mode: if buffer == 0 {
            let primary = if flags.contains(&'a') {
                'a'
            } else if flags.contains(&'x') {
                'x'
            } else if read {
                'r'
            } else {
                'w'
            };
            format!("{primary}b{}", if update { "+" } else { "" })
        } else {
            mode.into()
        },
        read,
        write,
        raw: buffer == 0,
        closefd: owned,
        line_buffering: !binary && buffer == 1,
        encoding,
        newline: if matches!(a[5], Value::None) {
            None
        } else {
            Some("\n".into())
        },
        wrapper: None,
        handle: std::rc::Rc::new(std::cell::RefCell::new(Some(io::BufReader::with_capacity(
            if buffer == 0 { 1 } else { capacity },
            writer,
        )))),
    };
    Ok(Value::File(FileStream(std::rc::Rc::new(stream))))
}
impl Drop for NativeStream {
    fn drop(&mut self) {
        // TextIOWrapper closes its buffer even when another reference owns it.
        if self.wrapper.is_some() {
            let _ = self.close();
        }
    }
}

fn io_text_wrapper(args: CallArgs) -> Result<Value, PyError> {
    let a = args.bind(
        &[
            "buffer",
            "encoding",
            "errors",
            "newline",
            "line_buffering",
            "write_through",
        ],
        6,
        0,
        vec![
            None,
            Some(Value::None),
            Some(Value::None),
            Some(Value::None),
            Some(Value::Bool(false)),
            Some(Value::Bool(false)),
        ],
        false,
        false,
    )?;
    let Value::File(buffer) = &a[0] else {
        return Err("UnsupportedOperation: TextIOWrapper requires a native binary file".into());
    };
    if buffer.encoding.is_some() {
        return Err("UnsupportedOperation: TextIOWrapper requires a binary buffer".into());
    }
    if buffer.handle.borrow().is_none() {
        return Err("ValueError: I/O operation on closed file.".into());
    }
    let encoding = match &a[1] {
        Value::None => IO_LOCALE_ENCODING,
        Value::Str(s) if s.as_ref() == "locale" => IO_LOCALE_ENCODING,
        other => string_value(other)?,
    };
    if !matches!(encoding_key(encoding).as_str(), "utf8" | "utf_8") {
        return Err(format!("UnsupportedOperation: text encoding {encoding}").into());
    }
    if !matches!(a[2], Value::None) && !a[2].named("strict") {
        return Err("UnsupportedOperation: TextIOWrapper requires strict decoding".into());
    }
    let newline = match &a[3] {
        Value::None => None,
        v => {
            let s = string_value(v)?;
            if !matches!(s, "" | "\n" | "\r" | "\r\n") {
                return Err("ValueError: illegal newline value".into());
            }
            Some(s.to_owned())
        }
    };
    Ok(Value::File(FileStream(std::rc::Rc::new(NativeStream {
        name: buffer.name.clone(),
        mode: buffer.mode.clone(),
        read: buffer.read,
        write: buffer.write,
        raw: false,
        closefd: true,
        line_buffering: a[4].truth(),
        encoding: Some(encoding.to_owned()),
        newline,
        handle: buffer.handle.clone(),
        wrapper: Some(TextLayer {
            buffer: buffer.clone(),
            write_through: a[5].truth(),
            pending: Default::default(),
        }),
    }))))
}
struct FileGuard(Value);
impl FileGuard {
    fn enter(value: Value) -> Result<Self, PyError> {
        let closed = match &value {
            Value::File(f) => f.handle.borrow().is_none(),
            Value::StringIO(s) => s.0.borrow().closed,
            _ => return Err("UnsupportedOperation: expected a native file context manager".into()),
        };
        if closed {
            return Err("ValueError: I/O operation on closed file.".into());
        }
        Ok(Self(value))
    }
    fn close(&self) -> Result<Value, String> {
        self.0.clone().method("close", vec![])
    }
}
impl Drop for FileGuard {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
