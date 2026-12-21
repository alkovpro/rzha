// libbz2 retains the address of bz_stream until End. Its input and output
// buffers are borrowed only for a single call and cleared before returning.
mod native_bz2 {
    use super::{CallArgs, PyError, State, Value};
    use std::convert::TryFrom;
    use std::ffi::{c_char, c_int, c_uint, c_void};
    #[repr(C)]
    struct Raw {
        next_in: *mut c_char,
        avail_in: c_uint,
        total_in_lo32: c_uint,
        total_in_hi32: c_uint,
        next_out: *mut c_char,
        avail_out: c_uint,
        total_out_lo32: c_uint,
        total_out_hi32: c_uint,
        state: *mut c_void,
        alloc: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int) -> *mut c_void>,
        free: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
        opaque: *mut c_void,
    }
    #[cfg_attr(target_os = "linux", link(name = "bz2", kind = "static"))]
    #[cfg_attr(not(target_os = "linux"), link(name = "bz2"))]
    extern "C" {
        fn BZ2_bzCompressInit(
            stream: *mut Raw,
            level: c_int,
            verbosity: c_int,
            work: c_int,
        ) -> c_int;
        fn BZ2_bzCompress(stream: *mut Raw, action: c_int) -> c_int;
        fn BZ2_bzCompressEnd(stream: *mut Raw) -> c_int;
        fn BZ2_bzDecompressInit(stream: *mut Raw, verbosity: c_int, small: c_int) -> c_int;
        fn BZ2_bzDecompress(stream: *mut Raw) -> c_int;
        fn BZ2_bzDecompressEnd(stream: *mut Raw) -> c_int;
    }
    struct Stream {
        raw: Box<Raw>,
        compress: bool,
        finished: bool,
        needs_input: bool,
        pending: Vec<u8>,
    }
    impl Drop for Stream {
        fn drop(&mut self) {
            unsafe {
                if self.compress {
                    BZ2_bzCompressEnd(&mut *self.raw);
                } else {
                    BZ2_bzDecompressEnd(&mut *self.raw);
                }
            }
        }
    }
    fn check(status: i32) -> Result<(), PyError> {
        match status {
            0..=4 => Ok(()),
            -3 => Err("MemoryError: cannot allocate bzip2 stream".into()),
            -4 | -5 => Err("OSError: Invalid data stream".into()),
            _ => Err(format!("OSError: bzip2 stream error ({status})").into()),
        }
    }
    impl Stream {
        fn new(level: Option<i32>) -> Result<Self, PyError> {
            // A zeroed allocator/free pair requests libbz2's default allocator.
            let mut raw: Box<Raw> = Box::new(unsafe { std::mem::zeroed() });
            let status = match level {
                Some(l @ 1..=9) => unsafe { BZ2_bzCompressInit(&mut *raw, l, 0, 0) },
                Some(_) => return Err("ValueError: compresslevel must be between 1 and 9".into()),
                None => unsafe { BZ2_bzDecompressInit(&mut *raw, 0, 0) },
            };
            check(status)?;
            Ok(Self {
                raw,
                compress: level.is_some(),
                finished: false,
                needs_input: true,
                pending: Vec::new(),
            })
        }
        fn run(&mut self, data: &[u8], limit: usize, flush: bool) -> Result<Value, PyError> {
            if self.finished {
                return Err(match (self.compress, flush) {
                    (true, true) => "ValueError: Repeated call to flush()",
                    (true, false) => "ValueError: Compressor has been flushed",
                    _ => "EOFError: End of stream already reached",
                }
                .into());
            }
            self.pending.extend_from_slice(data);
            let mut consumed = 0;
            let mut result = Vec::new();
            let mut block = [0u8; 16384];
            loop {
                let input = &self.pending[consumed..];
                if self.compress && input.is_empty() && !flush {
                    break;
                }
                let n = input.len().min(c_uint::MAX as usize) as c_uint;
                let capacity = block.len().min(limit - result.len()) as c_uint;
                let raw = &mut *self.raw;
                raw.next_in = input.as_ptr() as *mut c_char;
                raw.avail_in = n;
                raw.next_out = block.as_mut_ptr().cast();
                raw.avail_out = capacity;
                let status = unsafe {
                    if self.compress {
                        BZ2_bzCompress(raw, if flush { 2 } else { 0 })
                    } else {
                        BZ2_bzDecompress(raw)
                    }
                };
                raw.next_in = std::ptr::null_mut();
                raw.next_out = std::ptr::null_mut();
                check(status)?;
                consumed += (n - raw.avail_in) as usize;
                result.extend_from_slice(&block[..(capacity - raw.avail_out) as usize]);
                if status == 4 {
                    self.finished = true;
                    break;
                }
                if result.len() == limit {
                    break;
                }
                if !flush && consumed == self.pending.len() && raw.avail_out != 0 {
                    break;
                }
            }
            self.pending.drain(..consumed);
            self.needs_input = !self.finished && self.pending.is_empty();
            Ok(Value::Bytes(result))
        }
    }
    pub(super) fn operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
        let [Value::Instance(obj), Value::Str(method), rest @ ..] = args.pos.as_slice() else {
            return Err("TypeError: expected a bzip2 stream".into());
        };
        let level = match (method.as_ref(), rest) {
            ("compress_init", [level]) => Some(Some(level.clone().process_int(state)?)),
            ("decompress_init", []) => Some(None),
            _ => None,
        };
        if let Some(level) = level {
            *obj.5.borrow_mut() = Some(Box::new(Stream::new(level)?));
            return Ok(Value::None);
        }
        let limit = match (method.as_ref(), rest) {
            ("decompress", [_, value]) => {
                let indexed = if value.number().is_some() {
                    value.clone()
                } else {
                    value
                        .integer_method("__index__", state)?
                        .ok_or("TypeError: expected an integer length")?
                };
                let n: isize = indexed
                    .number()
                    .ok_or("TypeError: expected integer length")?
                    .parse()
                    .map_err(|_| "OverflowError: length is too large")?;
                usize::try_from(n).unwrap_or(usize::MAX)
            }
            _ => usize::MAX,
        };
        let mut slot = obj.5.borrow_mut();
        let stream = slot
            .as_deref_mut()
            .and_then(|r| r.downcast_mut::<Stream>())
            .ok_or("TypeError: uninitialized bzip2 stream")?;
        match (method.as_ref(), rest) {
            ("eof", []) => Ok(Value::Bool(stream.finished)),
            ("needs_input", []) => Ok(Value::Bool(stream.needs_input)),
            ("unused_data", []) => Ok(Value::Bytes(if stream.finished {
                stream.pending.clone()
            } else {
                vec![]
            })),
            ("flush", []) if stream.compress => stream.run(&[], limit, true),
            ("compress", [data]) | ("decompress", [data, _])
                if stream.compress == (method.as_ref() == "compress") =>
            {
                match data {
                    Value::Bytes(b) => stream.run(b, limit, false),
                    Value::ByteArray(b) => stream.run(&b.borrow(), limit, false),
                    _ => Err("TypeError: a bytes-like object is required".into()),
                }
            }
            _ => Err("TypeError: invalid bzip2 operation".into()),
        }
    }
}
