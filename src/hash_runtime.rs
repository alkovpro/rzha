// Incremental EVP state. Finalization consumes a copy, so callers can request
// the digest repeatedly and then continue updating the original hash.
mod native_hash {
    use super::{CallArgs, PyError, State, Value};
    use std::convert::TryFrom;
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::ptr::{null, null_mut, NonNull};

    #[link(name = "crypto", kind = "static")]
    extern "C" {
        fn EVP_MD_fetch(lib: *mut c_void, name: *const c_char, props: *const c_char)
            -> *mut c_void;
        fn EVP_MD_free(md: *mut c_void);
        fn EVP_MD_CTX_new() -> *mut c_void;
        fn EVP_MD_CTX_free(ctx: *mut c_void);
        fn EVP_MD_CTX_copy_ex(dst: *mut c_void, src: *const c_void) -> c_int;
        fn EVP_DigestInit_ex(ctx: *mut c_void, md: *const c_void, engine: *mut c_void) -> c_int;
        fn EVP_DigestUpdate(ctx: *mut c_void, data: *const c_void, len: usize) -> c_int;
        fn EVP_DigestFinal_ex(ctx: *mut c_void, buf: *mut u8, written: *mut u32) -> c_int;
        fn EVP_DigestFinalXOF(ctx: *mut c_void, buf: *mut u8, len: usize) -> c_int;
        fn EVP_MD_CTX_get0_md(ctx: *const c_void) -> *const c_void;
        pub(super) fn EVP_MD_get0_name(md: *const c_void) -> *const c_char;
        pub(super) fn EVP_MD_get_block_size(md: *const c_void) -> c_int;
        pub(super) fn EVP_MD_get_size(md: *const c_void) -> c_int;
        pub(super) fn EVP_MD_get_flags(md: *const c_void) -> std::ffi::c_ulong;
        pub(super) fn ERR_clear_error();
    }

    pub(super) struct Algorithm(pub(super) NonNull<c_void>);
    impl Drop for Algorithm {
        fn drop(&mut self) {
            unsafe { EVP_MD_free(self.0.as_ptr()) }
        }
    }
    impl Algorithm {
        pub(super) fn fetch(name: &str, secure: bool) -> Result<Option<Self>, PyError> {
            let normalized = name.to_ascii_lowercase();
            let c_name = CString::new(names(&normalized).1)
                .map_err(|_| "ValueError: embedded null character")?;
            let md = unsafe {
                EVP_MD_fetch(
                    null_mut(),
                    c_name.as_ptr(),
                    if secure {
                        null()
                    } else {
                        b"-fips\0".as_ptr().cast()
                    },
                )
            };
            Ok(NonNull::new(md).map(Self))
        }
    }
    struct Context(NonNull<c_void>);
    impl Drop for Context {
        fn drop(&mut self) {
            unsafe { EVP_MD_CTX_free(self.0.as_ptr()) }
        }
    }
    impl Context {
        fn empty() -> Result<Self, PyError> {
            NonNull::new(unsafe { EVP_MD_CTX_new() })
                .map(Self)
                .ok_or_else(|| "MemoryError: cannot allocate EVP digest context".into())
        }
        fn copy(&self) -> Result<Self, PyError> {
            let copy = Self::empty()?;
            status(unsafe { EVP_MD_CTX_copy_ex(copy.0.as_ptr(), self.0.as_ptr()) })?;
            Ok(copy)
        }
        fn md(&self) -> *const c_void {
            unsafe { EVP_MD_CTX_get0_md(self.0.as_ptr()) }
        }
        fn xof(&self) -> bool {
            unsafe { EVP_MD_get_flags(self.md()) & 2 != 0 }
        }
        fn update(&mut self, arg: &Value) -> Result<(), PyError> {
            let feed = |data: &[u8]| {
                status(unsafe {
                    EVP_DigestUpdate(self.0.as_ptr(), data.as_ptr().cast(), data.len())
                })
            };
            match arg {
                Value::Bytes(data) => feed(data),
                Value::ByteArray(data) => feed(&data.borrow()),
                Value::Str(_) => Err("TypeError: Strings must be encoded before hashing".into()),
                _ => Err("TypeError: object supporting the buffer API required".into()),
            }
        }
        fn object(self, state: &State, cls: Value) -> Result<Value, PyError> {
            let instance = cls.new_instance(state)?;
            let Value::Instance(obj) = &instance else {
                unreachable!()
            };
            *obj.5.borrow_mut() = Some(Box::new(self));
            Ok(instance)
        }
    }

    pub(super) fn status(code: i32) -> Result<(), PyError> {
        if code == 1 {
            Ok(())
        } else {
            unsafe { ERR_clear_error() };
            Err("ValueError: EVP digest operation failed".into())
        }
    }
    // Python exposes hashlib spellings even when OpenSSL prefers a provider alias.
    pub(super) fn names(name: &str) -> (&str, &str) {
        match name {
            "ripemd-160" => ("ripemd160", "RIPEMD160"),
            "sha2-224" | "sha224" => ("sha224", "SHA224"),
            "sha2-256" | "sha256" => ("sha256", "SHA256"),
            "sha2-384" | "sha384" => ("sha384", "SHA384"),
            "sha2-512" | "sha512" => ("sha512", "SHA512"),
            "sha2-512/224" | "sha512_224" => ("sha512_224", "SHA512-224"),
            "sha2-512/256" | "sha512_256" => ("sha512_256", "SHA512-256"),
            "sha3-224" | "sha3_224" => ("sha3_224", "SHA3-224"),
            "sha3-256" | "sha3_256" => ("sha3_256", "SHA3-256"),
            "sha3-384" | "sha3_384" => ("sha3_384", "SHA3-384"),
            "sha3-512" | "sha3_512" => ("sha3_512", "SHA3-512"),
            "shake-128" | "shake_128" => ("shake_128", "SHAKE128"),
            "shake-256" | "shake_256" => ("shake_256", "SHAKE256"),
            "blake2b-512" | "blake2b" => ("blake2b", "BLAKE2B-512"),
            "blake2s-256" | "blake2s" => ("blake2s", "BLAKE2S-256"),
            _ => (name, name),
        }
    }

    pub(super) fn construct(slot: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
        let default = Some(Value::Bytes(Vec::new()));
        let (name, data, secure) = if slot == "@hash.new" {
            let mut v = args
                .bind(
                    &["name", "data", "usedforsecurity"],
                    2,
                    0,
                    vec![None, default, Some(Value::Bool(true))],
                    false,
                    false,
                )?
                .into_iter();
            (
                super::string_value(&v.next().unwrap())?.to_owned(),
                v.next().unwrap(),
                v.next().unwrap().truth(),
            )
        } else {
            let mut v = args
                .bind(
                    &["string", "usedforsecurity"],
                    1,
                    0,
                    vec![default, Some(Value::Bool(true))],
                    false,
                    false,
                )?
                .into_iter();
            (
                slot.rsplit('.')
                    .next()
                    .unwrap()
                    .trim_start_matches("openssl_")
                    .into(),
                v.next().unwrap(),
                v.next().unwrap().truth(),
            )
        };
        let ctx = digest_context(state, &name, &data, secure)?;
        let cls = if let Some(path) = slot.strip_prefix("@hash.builtin.") {
            format!("@class:{path}")
        } else if ctx.xof() {
            "@class:_hashlib.HASHXOF".into()
        } else {
            "@class:_hashlib.HASH".into()
        };
        ctx.object(
            state,
            state
                .get(&cls)
                .ok_or("RuntimeError: hash class not initialized")?,
        )
    }
    fn digest_context(
        state: &State,
        name: &str,
        data: &Value,
        secure: bool,
    ) -> Result<Context, PyError> {
        let ctx = Context::empty()?;
        let md = Algorithm::fetch(name, secure)?;
        let Some(md) = md else {
            unsafe { ERR_clear_error() };
            let cls = state
                .get("@class:_hashlib.UnsupportedDigestmodError")
                .ok_or("RuntimeError: hash exception not initialized")?;
            return Err(PyError::raised(cls.user_call(
                state,
                vec![Value::text(format!("unsupported hash type {name}"))],
            )?));
        };
        let result = unsafe { EVP_DigestInit_ex(ctx.0.as_ptr(), md.0.as_ptr(), null_mut()) };
        status(result)?;
        let mut ctx = ctx;
        ctx.update(data)?;
        Ok(ctx)
    }

    pub(super) fn operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
        let [Value::Instance(obj), Value::Str(op), rest @ ..] = args.pos.as_slice() else {
            return Err("TypeError: expected a hash object".into());
        };
        if let ("init", [Value::Str(name), data, flag]) = (op.as_ref(), rest) {
            *obj.5.borrow_mut() = Some(Box::new(digest_context(state, name, data, flag.truth())?));
            return Ok(Value::None);
        }
        let length = if let [v] = rest {
            if matches!(op.as_ref(), "digest" | "hexdigest") {
                let k = super::bytesio_index(v, state)?;
                Some(usize::try_from(k).map_err(|_| "ValueError: length must be non-negative")?)
            } else {
                None
            }
        } else {
            None
        };
        let mut slot = obj.5.borrow_mut();
        let ctx = slot
            .as_deref_mut()
            .and_then(|v| v.downcast_mut::<Context>())
            .ok_or("TypeError: uninitialized hash object")?;
        match op.as_ref() {
            "copy" => ctx.copy()?.object(state, obj.0.clone()),
            "update" => {
                ctx.update(&rest[0])?;
                Ok(Value::None)
            }
            "name" => {
                let name = unsafe { CStr::from_ptr(EVP_MD_get0_name(ctx.md())) }
                    .to_string_lossy()
                    .to_ascii_lowercase();
                Ok(Value::text(names(&name).0.into()))
            }
            "digest_size" => Ok(Value::Int(
                if ctx.xof() {
                    0
                } else {
                    unsafe { EVP_MD_get_size(ctx.md()) }
                }
                .to_string(),
            )),
            "block_size" => Ok(Value::Int(
                unsafe { EVP_MD_get_block_size(ctx.md()) }.to_string(),
            )),
            "digest" | "hexdigest" => {
                let copy = ctx.copy()?;
                let size = length.unwrap_or_else(|| unsafe { EVP_MD_get_size(ctx.md()) } as usize);
                let mut bytes = Vec::new();
                bytes
                    .try_reserve_exact(size)
                    .map_err(|_| "MemoryError: digest output too large")?;
                bytes.resize(size, 0);
                if length.is_some() {
                    status(unsafe {
                        EVP_DigestFinalXOF(copy.0.as_ptr(), bytes.as_mut_ptr(), size)
                    })?;
                } else {
                    let mut written = 0;
                    status(unsafe {
                        EVP_DigestFinal_ex(copy.0.as_ptr(), bytes.as_mut_ptr(), &mut written)
                    })?;
                    bytes.truncate(written as usize);
                }
                if op.as_ref() == "digest" {
                    Ok(Value::Bytes(bytes))
                } else {
                    Ok(Value::text(
                        bytes.iter().map(|b| format!("{b:02x}")).collect(),
                    ))
                }
            }
            _ => Err("TypeError: unknown hash operation".into()),
        }
    }
}
