mod native_hmac {
    use super::{native_hash, CallArgs, PyError, State, Value};
    use std::convert::TryFrom;
    use std::ffi::{c_int, c_void, CStr};
    use std::ptr::{null_mut, NonNull};

    #[link(name = "crypto", kind = "static")]
    extern "C" {
        fn HMAC_CTX_new() -> *mut c_void;
        fn HMAC_CTX_free(ctx: *mut c_void);
        fn HMAC_CTX_copy(dst: *mut c_void, src: *mut c_void) -> c_int;
        fn HMAC_Init_ex(
            ctx: *mut c_void,
            key: *const c_void,
            len: c_int,
            md: *const c_void,
            engine: *mut c_void,
        ) -> c_int;
        fn HMAC_Update(ctx: *mut c_void, data: *const u8, len: usize) -> c_int;
        fn HMAC_Final(ctx: *mut c_void, out: *mut u8, size: *mut u32) -> c_int;
        fn HMAC_CTX_get_md(ctx: *const c_void) -> *const c_void;
        fn PKCS5_PBKDF2_HMAC(
            password: *const std::ffi::c_char,
            plen: c_int,
            salt: *const u8,
            slen: c_int,
            iterations: c_int,
            md: *const c_void,
            size: c_int,
            out: *mut u8,
        ) -> c_int;
        fn EVP_PBE_scrypt(
            password: *const std::ffi::c_char,
            plen: usize,
            salt: *const u8,
            slen: usize,
            n: u64,
            r: u64,
            p: u64,
            maxmem: u64,
            out: *mut u8,
            size: usize,
        ) -> c_int;
    }

    struct Mac(NonNull<c_void>);
    impl Drop for Mac {
        fn drop(&mut self) {
            unsafe { HMAC_CTX_free(self.0.as_ptr()) }
        }
    }
    impl Mac {
        fn empty() -> Result<Self, PyError> {
            NonNull::new(unsafe { HMAC_CTX_new() })
                .map(Self)
                .ok_or_else(|| "MemoryError: cannot allocate HMAC context".into())
        }
        fn copy(&self) -> Result<Self, PyError> {
            let copy = Self::empty()?;
            native_hash::status(unsafe { HMAC_CTX_copy(copy.0.as_ptr(), self.0.as_ptr()) })?;
            Ok(copy)
        }
        fn digest(&self) -> Result<Vec<u8>, PyError> {
            let copy = self.copy()?;
            let mut buf = [0; 64];
            let mut size = 0;
            native_hash::status(unsafe {
                HMAC_Final(copy.0.as_ptr(), buf.as_mut_ptr(), &mut size)
            })?;
            Ok(buf[..size as usize].to_vec())
        }
        fn update(&self, v: &Value) -> Result<(), PyError> {
            let bytes = buffer(v)?;
            native_hash::status(unsafe {
                HMAC_Update(self.0.as_ptr(), bytes.as_ptr(), bytes.len())
            })
        }
        fn object(self, state: &State) -> Result<Value, PyError> {
            let v = state
                .get("@class:_hashlib.HMAC")
                .ok_or("RuntimeError: missing HMAC class")?
                .new_instance(state)?;
            let Value::Instance(obj) = &v else {
                unreachable!()
            };
            *obj.5.borrow_mut() = Some(Box::new(self));
            Ok(v)
        }
    }
    fn buffer(v: &Value) -> Result<std::borrow::Cow<'_, [u8]>, PyError> {
        match v {
            Value::Bytes(b) => Ok(b.as_slice().into()),
            Value::ByteArray(b) => Ok(b.borrow().clone().into()),
            _ => Err(format!(
                "TypeError: a bytes-like object is required, not '{}'",
                v.type_name()
            )
            .into()),
        }
    }
    fn int_len(len: usize) -> Result<i32, PyError> {
        i32::try_from(len).map_err(|_| "OverflowError: buffer is too long".into())
    }
    pub(super) fn construct(slot: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
        let oneshot = slot == "@hash.hmac_digest";
        let bound = if oneshot {
            args.bind(
                &["key", "msg", "digest"],
                3,
                0,
                vec![None, None, None],
                false,
                false,
            )?
        } else {
            args.bind(
                &["key", "msg", "digestmod"],
                3,
                0,
                vec![None, Some(Value::None), Some(Value::None)],
                false,
                false,
            )?
        };
        let key = buffer(&bound[0])?;
        let name = match &bound[2] {
            Value::Str(s) => s.as_ref(),
            Value::UserCallable(slot, _, None) if slot.starts_with("@hash.openssl_") => {
                &slot["@hash.openssl_".len()..]
            }
            other => {
                let cls = state
                    .get("@class:_hashlib.UnsupportedDigestmodError")
                    .ok_or("RuntimeError: missing digest exception")?;
                let msg = format!(
                    "Unsupported digestmod {}",
                    other.clone().python_repr(state)?
                );
                return Err(PyError::raised(
                    cls.user_call(state, vec![Value::text(msg)])?,
                ));
            }
        };
        let md = native_hash::Algorithm::fetch(name, true)?
            .ok_or("ValueError: [digital envelope routines] unsupported")?;
        if unsafe { native_hash::EVP_MD_get_flags(md.0.as_ptr()) } & 2 != 0 {
            return Err("ValueError: no reason supplied".into());
        }
        let mac = Mac::empty()?;
        native_hash::status(unsafe {
            HMAC_Init_ex(
                mac.0.as_ptr(),
                key.as_ptr().cast(),
                int_len(key.len())?,
                md.0.as_ptr(),
                null_mut(),
            )
        })?;
        if oneshot || !matches!(bound[1], Value::None) {
            mac.update(&bound[1])?;
        }
        if oneshot {
            Ok(Value::Bytes(mac.digest()?))
        } else {
            mac.object(state)
        }
    }
    pub(super) fn operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
        let [Value::Instance(obj), Value::Str(op), rest @ ..] = args.pos.as_slice() else {
            return Err("TypeError: expected HMAC instance".into());
        };
        let slot = obj.5.borrow();
        let mac = slot
            .as_deref()
            .and_then(|v| v.downcast_ref::<Mac>())
            .ok_or("TypeError: uninitialized HMAC")?;
        let md = unsafe { HMAC_CTX_get_md(mac.0.as_ptr()) };
        match op.as_ref() {
            "name" => {
                let id = unsafe { CStr::from_ptr(native_hash::EVP_MD_get0_name(md)) }
                    .to_string_lossy()
                    .to_ascii_lowercase();
                Ok(Value::text(format!("hmac-{}", native_hash::names(&id).0)))
            }
            "digest_size" => Ok(Value::Int(
                unsafe { native_hash::EVP_MD_get_size(md) }.to_string(),
            )),
            "block_size" => Ok(Value::Int(
                unsafe { native_hash::EVP_MD_get_block_size(md) }.to_string(),
            )),
            "update" => {
                mac.update(&rest[0])?;
                Ok(Value::None)
            }
            "copy" => mac.copy()?.object(state),
            "digest" => Ok(Value::Bytes(mac.digest()?)),
            "hexdigest" => Ok(Value::text(
                mac.digest()?.iter().map(|b| format!("{b:02x}")).collect(),
            )),
            _ => Err("TypeError: unknown HMAC operation".into()),
        }
    }
    fn allocate(size: i32) -> Result<Vec<u8>, PyError> {
        if size < 1 {
            return Err("ValueError: key length must be greater than 0.".into());
        }
        let mut data = Vec::new();
        data.try_reserve_exact(size as usize)
            .map_err(|_| "MemoryError: derived key too large")?;
        data.resize(size as usize, 0);
        Ok(data)
    }
    pub(super) fn derive(slot: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
        if slot == "@hash.pbkdf2_hmac" {
            let v = args.bind(
                &["hash_name", "password", "salt", "iterations", "dklen"],
                5,
                0,
                vec![None, None, None, None, Some(Value::None)],
                false,
                false,
            )?;
            let name = super::string_value(&v[0])?;
            let md = native_hash::Algorithm::fetch(name, true)?
                .ok_or("ValueError: [digital envelope routines] unsupported")?;
            let pass = buffer(&v[1])?;
            let salt = buffer(&v[2])?;
            let rounds = v[3].clone().process_int(state)?;
            if rounds <= 0 {
                return Err("ValueError: iteration value must be greater than 0.".into());
            }
            let size = if matches!(v[4], Value::None) {
                unsafe { native_hash::EVP_MD_get_size(md.0.as_ptr()) }
            } else {
                v[4].clone().process_int(state)?
            };
            let mut out = allocate(size)?;
            native_hash::status(unsafe {
                PKCS5_PBKDF2_HMAC(
                    pass.as_ptr().cast(),
                    int_len(pass.len())?,
                    salt.as_ptr(),
                    int_len(salt.len())?,
                    rounds,
                    md.0.as_ptr(),
                    size,
                    out.as_mut_ptr(),
                )
            })?;
            return Ok(Value::Bytes(out));
        }
        let v = args.bind(
            &["password", "salt", "n", "r", "p", "maxmem", "dklen"],
            1,
            0,
            vec![
                None,
                None,
                None,
                None,
                None,
                Some(Value::Int("0".into())),
                Some(Value::Int("64".into())),
            ],
            false,
            false,
        )?;
        let pass = buffer(&v[0])?;
        let salt = buffer(&v[1])?;
        let number = |v: &Value| -> Result<u64, PyError> {
            v.number()
                .ok_or("TypeError: expected an integer")?
                .parse()
                .map_err(|_| "OverflowError: unsigned integer out of range".into())
        };
        let (n, r, p) = (number(&v[2])?, number(&v[3])?, number(&v[4])?);
        if n < 2 || !n.is_power_of_two() {
            return Err("ValueError: n must be a power of 2.".into());
        }
        let maxmem = v[5].clone().process_int(state)?;
        if maxmem < 0 {
            return Err("ValueError: maxmem must be positive and smaller than 2147483647".into());
        }
        let size = v[6].clone().process_int(state)?;
        // Ask OpenSSL to validate work parameters and memory cost before allocating output.
        let derive = |out: *mut u8, size: usize| unsafe {
            EVP_PBE_scrypt(
                pass.as_ptr().cast(),
                pass.len(),
                salt.as_ptr(),
                salt.len(),
                n,
                r,
                p,
                maxmem as u64,
                out,
                size,
            )
        };
        if derive(null_mut(), 0) != 1 {
            unsafe { native_hash::ERR_clear_error() };
            return Err("ValueError: [digital envelope routines] memory limit exceeded".into());
        }
        let mut out = allocate(size)?;
        native_hash::status(derive(out.as_mut_ptr(), out.len()))?;
        Ok(Value::Bytes(out))
    }
}
