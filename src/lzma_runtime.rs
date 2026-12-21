// liblzma owns decoded option blocks and the internal state of each stream.
// Filter IDs and encoded properties have the same representation on both targets.
mod native_lzma {
    use super::{CallArgs, PyError, State, Value};
    use std::ffi::c_void;
    use std::ptr;
    const LZMA1: u64 = 0x4000_0000_0000_0001;
    const LZMA2: u64 = 33;
    const DELTA: u64 = 3;
    #[repr(C)]
    struct LzOptions {
        dict_size: u32,
        preset_dict: *const u8,
        preset_dict_size: u32,
        lc: u32,
        lp: u32,
        pb: u32,
        mode: u32,
        nice_len: u32,
        mf: u32,
        depth: u32,
        reserved_ints: [u32; 8],
        reserved_enums: [u32; 4],
        reserved_ptrs: [*mut c_void; 2],
    }
    #[repr(C)]
    struct DeltaOptions {
        kind: u32,
        dist: u32,
        reserved: [u32; 4],
        pointers: [*mut c_void; 2],
    }
    #[repr(C)]
    struct Filter {
        id: u64,
        options: *mut c_void,
    }
    enum Options {
        Lz(Box<LzOptions>),
        Delta(Box<DeltaOptions>),
        Bcj(Box<u32>),
    }
    #[cfg_attr(target_os = "linux", link(name = "lzma", kind = "static"))]
    #[cfg_attr(not(target_os = "linux"), link(name = "lzma"))]
    extern "C" {
        fn lzma_check_is_supported(check: u32) -> u8;
        fn lzma_lzma_preset(options: *mut LzOptions, preset: u32) -> u8;
        fn lzma_properties_size(size: *mut u32, filter: *const Filter) -> u32;
        fn lzma_properties_encode(filter: *const Filter, data: *mut u8) -> u32;
        fn lzma_properties_decode(
            filter: *mut Filter,
            alloc: *const c_void,
            data: *const u8,
            size: usize,
        ) -> u32;
        fn lzma_filters_free(filters: *mut Filter, alloc: *const c_void);
    }
    fn error(state: &State, message: &str) -> PyError {
        match state.get("@class:_lzma.LZMAError") {
            Some(class) => PyError::raised(Value::exception_with_trace(
                class,
                vec![Value::text(message.into())],
                None,
            )),
            None => "RuntimeError: LZMAError is not initialized".into(),
        }
    }
    fn uint<T: std::str::FromStr>(v: &Value) -> Result<T, PyError> {
        v.number()
            .ok_or("TypeError: expected an integer")?
            .parse()
            .map_err(|_| "OverflowError: integer out of range".into())
    }
    impl Options {
        fn from_spec(state: &State, spec: &Value) -> Result<(u64, Self), PyError> {
            let Value::Mapping("dict", entries) = spec else {
                return Err("TypeError: Filter specifier must be a dict".into());
            };
            let entries = entries.borrow();
            let field = |name: &str| entries.iter().find(|(k, _)| k.named(name)).map(|(_, v)| v);
            let id =
                uint(field("id").ok_or("ValueError: Filter specifier must have an \"id\" entry")?)?;
            let unknown = |keys: &[&str]| {
                entries
                    .iter()
                    .any(|(key, _)| !key.named("id") && !keys.iter().any(|k| key.named(k)))
            };
            let option = match id {
                LZMA1 | LZMA2 => {
                    if unknown(&[
                        "preset",
                        "dict_size",
                        "lc",
                        "lp",
                        "pb",
                        "mode",
                        "nice_len",
                        "mf",
                        "depth",
                    ]) {
                        return Err("ValueError: Invalid filter specifier for LZMA filter".into());
                    }
                    let preset = field("preset").map(uint).transpose()?.unwrap_or(6);
                    let mut opts: Box<LzOptions> = Box::new(unsafe { std::mem::zeroed() });
                    if unsafe { lzma_lzma_preset(&mut *opts, preset) } != 0 {
                        return Err(error(
                            state,
                            &format!("Invalid compression preset: {preset}"),
                        ));
                    }
                    for (key, slot) in [
                        ("dict_size", &mut opts.dict_size),
                        ("lc", &mut opts.lc),
                        ("lp", &mut opts.lp),
                        ("pb", &mut opts.pb),
                        ("mode", &mut opts.mode),
                        ("nice_len", &mut opts.nice_len),
                        ("mf", &mut opts.mf),
                        ("depth", &mut opts.depth),
                    ] {
                        if let Some(value) = field(key) {
                            *slot = uint(value)?;
                        }
                    }
                    Self::Lz(opts)
                }
                DELTA => {
                    if unknown(&["dist"]) {
                        return Err("ValueError: Invalid filter specifier for delta filter".into());
                    }
                    let mut opts: Box<DeltaOptions> = Box::new(unsafe { std::mem::zeroed() });
                    opts.dist = field("dist").map(uint).transpose()?.unwrap_or(1);
                    Self::Delta(opts)
                }
                4..=9 => {
                    if unknown(&["start_offset"]) {
                        return Err("ValueError: Invalid filter specifier for BCJ filter".into());
                    }
                    Self::Bcj(Box::new(
                        field("start_offset").map(uint).transpose()?.unwrap_or(0),
                    ))
                }
                _ => return Err(format!("ValueError: Invalid filter ID: {id}").into()),
            };
            Ok((id, option))
        }
        fn filter(&mut self, id: u64) -> Filter {
            let options = match self {
                Self::Lz(o) => ptr::from_mut(&mut **o).cast(),
                Self::Delta(o) => ptr::from_mut(&mut **o).cast(),
                Self::Bcj(o) => ptr::from_mut(&mut **o).cast(),
            };
            Filter { id, options }
        }
    }
    struct Decoded([Filter; 2]);
    impl Drop for Decoded {
        fn drop(&mut self) {
            unsafe { lzma_filters_free(self.0.as_mut_ptr(), ptr::null()) };
        }
    }
    fn decode(state: &State, id: u64, bytes: &[u8]) -> Result<Value, PyError> {
        let mut decoded = Decoded([
            Filter {
                id,
                options: ptr::null_mut(),
            },
            Filter {
                id: u64::MAX,
                options: ptr::null_mut(),
            },
        ]);
        let filter = &mut decoded.0[0];
        if unsafe { lzma_properties_decode(filter, ptr::null(), bytes.as_ptr(), bytes.len()) } != 0
        {
            return Err(error(state, "Invalid or unsupported options"));
        }
        let mut fields = vec![("id".into(), Value::Int(id.to_string()))];
        let mut add = |k: &str, v: u32| fields.push((k.into(), Value::Int(v.to_string())));
        // On success liblzma returns the option type designated by this filter's ID.
        unsafe {
            match id {
                LZMA1 | LZMA2 => {
                    let opt = &*filter.options.cast::<LzOptions>();
                    if id == LZMA1 {
                        add("lc", opt.lc);
                        add("lp", opt.lp);
                        add("pb", opt.pb);
                    }
                    add("dict_size", opt.dict_size);
                }
                DELTA => add("dist", (*filter.options.cast::<DeltaOptions>()).dist),
                4..=9 => add(
                    "start_offset",
                    filter.options.cast::<u32>().as_ref().copied().unwrap_or(0),
                ),
                _ => return Err(format!("ValueError: Invalid filter ID: {id}").into()),
            }
        }
        Ok(Value::dictionary(fields))
    }
    #[repr(C)]
    struct RawStream {
        next_in: *const u8,
        avail_in: usize,
        total_in: u64,
        next_out: *mut u8,
        avail_out: usize,
        total_out: u64,
        allocator: *const c_void,
        internal: *mut c_void,
        reserved_ptrs: [*mut c_void; 4],
        reserved_u64: [u64; 2],
        reserved_sizes: [usize; 2],
        reserved_enums: [u32; 2],
    }
    extern "C" {
        fn lzma_easy_encoder(s: *mut RawStream, preset: u32, check: u32) -> u32;
        fn lzma_stream_encoder(s: *mut RawStream, filters: *const Filter, check: u32) -> u32;
        fn lzma_alone_encoder(s: *mut RawStream, lz: *const LzOptions) -> u32;
        fn lzma_raw_encoder(s: *mut RawStream, filters: *const Filter) -> u32;
        fn lzma_raw_decoder(s: *mut RawStream, filters: *const Filter) -> u32;
        fn lzma_auto_decoder(s: *mut RawStream, mem: u64, flags: u32) -> u32;
        fn lzma_stream_decoder(s: *mut RawStream, mem: u64, flags: u32) -> u32;
        fn lzma_alone_decoder(s: *mut RawStream, mem: u64) -> u32;
        fn lzma_code(s: *mut RawStream, action: u32) -> u32;
        fn lzma_get_check(s: *const RawStream) -> u32;
        fn lzma_end(s: *mut RawStream);
    }
    struct Stream {
        raw: Box<RawStream>,
        compress: bool,
        finished: bool,
        needs_input: bool,
        check: u32,
        pending: Vec<u8>,
    }
    impl Drop for Stream {
        fn drop(&mut self) {
            unsafe { lzma_end(&mut *self.raw) };
        }
    }
    fn status(state: &State, code: u32) -> Result<(), PyError> {
        match code {
            0..=4 => Ok(()),
            5 => Err("MemoryError: cannot allocate LZMA stream".into()),
            _ => Err(error(
                state,
                match code {
                    6 => "Memory usage limit exceeded",
                    7 => "Input format not supported by decoder",
                    8 => "Invalid or unsupported options",
                    9 => "Corrupt input data",
                    10 => "Insufficient buffer space",
                    _ => "Internal error",
                },
            )),
        }
    }
    impl Stream {
        fn new(
            state: &State,
            format: i32,
            encoder: Option<(&Value, &Value)>,
            mem: &Value,
            filters: &Value,
        ) -> Result<Self, PyError> {
            let mut raw: Box<RawStream> = Box::new(unsafe { std::mem::zeroed() });
            if !(0..=3).contains(&format) || encoder.is_some() && format == 0 {
                return Err(format!("ValueError: Invalid container format: {format}").into());
            }
            let custom = !matches!(filters, Value::None);
            if format == 3 && !custom {
                return Err("ValueError: Must specify filters for FORMAT_RAW".into());
            }
            let mut options = Vec::new();
            if custom {
                for spec in filters.clone().checked_iter()? {
                    if options.len() == 4 {
                        return Err(
                            "ValueError: Too many filters - liblzma supports a maximum of 4".into(),
                        );
                    }
                    options.push(Options::from_spec(state, &spec?)?);
                }
            }
            let mut chain: Vec<_> = options
                .iter_mut()
                .map(|(id, opt)| opt.filter(*id))
                .collect();
            chain.push(Filter {
                id: u64::MAX,
                options: ptr::null_mut(),
            });
            let code = if let Some((check, preset)) = encoder {
                let check = check.clone().process_int(state)?;
                if format != 1 && !matches!(check, -1 | 0) {
                    return Err(
                        "ValueError: Integrity checks are only supported by FORMAT_XZ".into(),
                    );
                }
                if custom && !matches!(preset, Value::None) {
                    return Err("ValueError: Cannot specify both preset and filter chain".into());
                }
                let check = if check == -1 { 4 } else { check as u32 };
                let preset = if matches!(preset, Value::None) {
                    6
                } else {
                    uint(preset)?
                };
                let mut defaults: Box<LzOptions> = Box::new(unsafe { std::mem::zeroed() });
                if !custom && unsafe { lzma_lzma_preset(&mut *defaults, preset) } != 0 {
                    return Err(error(
                        state,
                        &format!("Invalid compression preset: {preset}"),
                    ));
                }
                match format {
                    1 if custom => unsafe { lzma_stream_encoder(&mut *raw, chain.as_ptr(), check) },
                    1 => unsafe { lzma_easy_encoder(&mut *raw, preset, check) },
                    2 => {
                        let opts = if custom {
                            match options.as_slice() {
                                [(LZMA1, Options::Lz(o))] => o,
                                _ => {
                                    return Err(
                                        "ValueError: Invalid filter chain for FORMAT_ALONE".into()
                                    )
                                }
                            }
                        } else {
                            &defaults
                        };
                        unsafe { lzma_alone_encoder(&mut *raw, &**opts) }
                    }
                    3 => unsafe { lzma_raw_encoder(&mut *raw, chain.as_ptr()) },
                    _ => unreachable!(),
                }
            } else {
                if format != 3 && custom {
                    return Err("ValueError: Cannot specify filters except with FORMAT_RAW".into());
                }
                if format == 3 && !matches!(mem, Value::None) {
                    return Err("ValueError: Cannot specify memory limit with FORMAT_RAW".into());
                }
                let limit = if matches!(mem, Value::None) {
                    u64::MAX
                } else {
                    uint(mem)?
                };
                unsafe {
                    match format {
                        0 => lzma_auto_decoder(&mut *raw, limit, 4),
                        1 => lzma_stream_decoder(&mut *raw, limit, 4),
                        2 => lzma_alone_decoder(&mut *raw, limit),
                        3 => lzma_raw_decoder(&mut *raw, chain.as_ptr()),
                        _ => unreachable!(),
                    }
                }
            };
            status(state, code)?;
            Ok(Self {
                raw,
                compress: encoder.is_some(),
                finished: false,
                needs_input: true,
                check: if format < 2 { 16 } else { 0 },
                pending: Vec::new(),
            })
        }
        fn run(
            &mut self,
            state: &State,
            data: Vec<u8>,
            limit: usize,
            flush: bool,
        ) -> Result<Value, PyError> {
            if self.finished {
                return Err(match (self.compress, flush) {
                    (true, true) => "ValueError: Repeated call to flush()",
                    (true, false) => "ValueError: Compressor has been flushed",
                    _ => "EOFError: Already at end of stream",
                }
                .into());
            }
            self.pending.extend(data);
            let mut consumed = 0;
            let mut output = Vec::new();
            let mut block = [0u8; 16384];
            loop {
                let input = &self.pending[consumed..];
                let capacity = block.len().min(limit - output.len());
                let raw = &mut *self.raw;
                raw.next_in = input.as_ptr();
                raw.avail_in = input.len();
                raw.next_out = block.as_mut_ptr();
                raw.avail_out = capacity;
                let code = unsafe { lzma_code(raw, if flush { 3 } else { 0 }) };
                raw.next_in = ptr::null();
                raw.next_out = ptr::null_mut();
                // liblzma reports BUF_ERROR on repeated calls with no input or output space.
                if !(code == 10 && !flush && (input.is_empty() || capacity == 0)) {
                    status(state, code)?;
                }
                consumed += input.len() - raw.avail_in;
                output.extend_from_slice(&block[..capacity - raw.avail_out]);
                if code == 4 || code == 2 || code == 3 {
                    self.check = unsafe { lzma_get_check(raw) };
                    continue;
                }
                if code == 1 {
                    self.finished = true;
                    break;
                }
                if output.len() == limit || !flush && raw.avail_in == 0 && raw.avail_out > 0 {
                    break;
                }
            }
            self.pending.drain(..consumed);
            self.needs_input = !self.finished && self.pending.is_empty() && output.len() < limit;
            Ok(Value::Bytes(output))
        }
    }
    fn stream_operation(
        state: &State,
        op: &str,
        obj: &std::rc::Rc<super::InstanceData>,
        rest: &[Value],
    ) -> Result<Value, PyError> {
        let new = match (op, rest) {
            ("compress_init", [f, c, p, filters]) => Some(Stream::new(
                state,
                f.clone().process_int(state)?,
                Some((c, p)),
                &Value::None,
                filters,
            )?),
            ("decompress_init", [f, m, filters]) => Some(Stream::new(
                state,
                f.clone().process_int(state)?,
                None,
                m,
                filters,
            )?),
            _ => None,
        };
        if let Some(resource) = new {
            *obj.5.borrow_mut() = Some(Box::new(resource));
            return Ok(Value::None);
        }
        let mut slot = obj.5.borrow_mut();
        let stream = slot
            .as_deref_mut()
            .and_then(|s| s.downcast_mut::<Stream>())
            .ok_or("TypeError: uninitialized LZMA stream")?;
        match (op, rest) {
            ("eof", []) => Ok(Value::Bool(stream.finished)),
            ("needs_input", []) => Ok(Value::Bool(stream.needs_input)),
            ("unused_data", []) => Ok(Value::Bytes(if stream.finished {
                stream.pending.clone()
            } else {
                vec![]
            })),
            ("stream_check", []) => Ok(Value::Int(stream.check.to_string())),
            ("compress", [data]) if stream.compress => {
                stream.run(state, data.clone().into_buffer()?, usize::MAX, false)
            }
            ("flush", []) if stream.compress => stream.run(state, vec![], usize::MAX, true),
            ("decompress", [data, n]) if !stream.compress => {
                let n: isize = n
                    .number()
                    .ok_or("TypeError: expected integer max_length")?
                    .parse()
                    .map_err(|_| "OverflowError: max_length out of range")?;
                stream.run(
                    state,
                    data.clone().into_buffer()?,
                    if n < 0 { usize::MAX } else { n as usize },
                    false,
                )
            }
            _ => Err("TypeError: invalid LZMA stream operation".into()),
        }
    }
    pub(super) fn operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
        let [Value::Str(op), rest @ ..] = args.pos.as_slice() else {
            return Err("TypeError: missing LZMA operation".into());
        };
        if let [Value::Instance(obj), tail @ ..] = rest {
            return stream_operation(state, op, obj, tail);
        }
        match (op.as_ref(), rest) {
            ("check", [id]) => {
                let id = id.clone().process_int(state)?;
                Ok(Value::Bool(
                    (0..=15).contains(&id) && unsafe { lzma_check_is_supported(id as u32) } != 0,
                ))
            }
            ("encode", [spec]) => {
                let (id, mut options) = Options::from_spec(state, spec)?;
                let filter = options.filter(id);
                let mut size = 0;
                if unsafe { lzma_properties_size(&mut size, &filter) } != 0 {
                    return Err(error(state, "Invalid or unsupported options"));
                }
                let mut data = vec![0; size as usize];
                if unsafe { lzma_properties_encode(&filter, data.as_mut_ptr()) } != 0 {
                    return Err(error(state, "Internal error"));
                }
                Ok(Value::Bytes(data))
            }
            ("decode", [id, props]) => decode(state, uint(id)?, &props.clone().into_buffer()?),
            _ => Err("TypeError: invalid LZMA operation".into()),
        }
    }
}
