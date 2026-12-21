// OpenSSL 3 contexts are owned by the instance and shared by all Python aliases.
mod openssl_context {
    use std::ffi::{c_char, c_int, c_long, c_ulong, c_void};
    type Ptr = *mut c_void;
    #[cfg_attr(target_os = "linux", link(name = "ssl", kind = "static"))]
    #[cfg_attr(not(target_os = "linux"), link(name = "ssl"))]
    extern "C" {
        pub(super) fn TLS_method() -> Ptr;
        pub(super) fn TLS_client_method() -> Ptr;
        pub(super) fn TLS_server_method() -> Ptr;
        pub(super) fn TLSv1_method() -> Ptr;
        pub(super) fn TLSv1_1_method() -> Ptr;
        pub(super) fn TLSv1_2_method() -> Ptr;
        pub(super) fn SSL_CTX_new(method: Ptr) -> Ptr;
        pub(super) fn SSL_CTX_free(ctx: Ptr);
        pub(super) fn SSL_CTX_get_options(ctx: Ptr) -> u64;
        pub(super) fn SSL_CTX_set_options(ctx: Ptr, options: u64) -> u64;
        pub(super) fn SSL_CTX_clear_options(ctx: Ptr, options: u64) -> u64;
        pub(super) fn SSL_CTX_ctrl(ctx: Ptr, cmd: c_int, value: c_long, arg: Ptr) -> c_long;
        pub(super) fn SSL_CTX_get0_param(ctx: Ptr) -> Ptr;
        pub(super) fn SSL_CTX_get_verify_mode(ctx: Ptr) -> c_int;
        pub(super) fn SSL_CTX_set_verify(
            ctx: Ptr,
            mode: c_int,
            cb: Option<unsafe extern "C" fn(c_int, Ptr) -> c_int>,
        );
        pub(super) fn SSL_CTX_set_cipher_list(ctx: Ptr, list: *const c_char) -> c_int;
        pub(super) fn SSL_CTX_get_security_level(ctx: Ptr) -> c_int;
        pub(super) fn SSL_CTX_get_num_tickets(ctx: Ptr) -> usize;
        pub(super) fn SSL_CTX_set_default_verify_paths(ctx: Ptr) -> c_int;
        pub(super) fn SSL_CTX_load_verify_locations(
            ctx: Ptr,
            file: *const c_char,
            dir: *const c_char,
        ) -> c_int;
        pub(super) fn SSL_CTX_use_certificate_chain_file(ctx: Ptr, file: *const c_char) -> c_int;
        pub(super) fn SSL_CTX_use_PrivateKey_file(
            ctx: Ptr,
            file: *const c_char,
            kind: c_int,
        ) -> c_int;
        pub(super) fn SSL_CTX_check_private_key(ctx: Ptr) -> c_int;
        pub(super) fn SSL_CTX_set_default_passwd_cb(
            ctx: Ptr,
            cb: Option<unsafe extern "C" fn(*mut c_char, c_int, c_int, Ptr) -> c_int>,
        );
        pub(super) fn SSL_new(ctx: Ptr) -> Ptr;
        pub(super) fn SSL_free(ssl: Ptr);
        pub(super) fn SSL_set0_rbio(ssl: Ptr, bio: Ptr);
        pub(super) fn SSL_set0_wbio(ssl: Ptr, bio: Ptr);
        pub(super) fn SSL_set_accept_state(ssl: Ptr);
        pub(super) fn SSL_set_connect_state(ssl: Ptr);
        pub(super) fn SSL_ctrl(ssl: Ptr, cmd: c_int, n: c_long, arg: Ptr) -> c_long;
        pub(super) fn SSL_set1_host(ssl: Ptr, host: *const c_char) -> c_int;
        pub(super) fn SSL_get0_param(ssl: Ptr) -> Ptr;
        pub(super) fn SSL_do_handshake(ssl: Ptr) -> c_int;
        pub(super) fn SSL_get_error(ssl: Ptr, ret: c_int) -> c_int;
        pub(super) fn SSL_is_init_finished(ssl: Ptr) -> c_int;
        pub(super) fn SSL_get_version(ssl: Ptr) -> *const c_char;
        pub(super) fn SSL_set_session(ssl: Ptr, session: Ptr) -> c_int;
        pub(super) fn SSL_get1_session(ssl: Ptr) -> Ptr;
        pub(super) fn SSL_SESSION_free(session: Ptr);
        pub(super) fn SSL_SESSION_get_id(session: Ptr, len: *mut u32) -> *const u8;
        pub(super) fn SSL_SESSION_get_time(session: Ptr) -> c_long;
        pub(super) fn SSL_SESSION_get_timeout(session: Ptr) -> c_long;
        pub(super) fn SSL_SESSION_has_ticket(session: Ptr) -> c_int;
        pub(super) fn SSL_SESSION_get_ticket_lifetime_hint(session: Ptr) -> c_ulong;
        pub(super) fn SSL_get_verify_result(ssl: Ptr) -> c_long;
        pub(super) fn SSL_write_ex(
            ssl: Ptr,
            data: *const u8,
            len: usize,
            count: *mut usize,
        ) -> c_int;
        pub(super) fn SSL_read_ex(ssl: Ptr, data: *mut u8, len: usize, count: *mut usize) -> c_int;
    }
    #[cfg_attr(target_os = "linux", link(name = "crypto", kind = "static"))]
    #[cfg_attr(not(target_os = "linux"), link(name = "crypto"))]
    extern "C" {
        pub(super) fn X509_VERIFY_PARAM_get_flags(p: Ptr) -> c_ulong;
        pub(super) fn X509_VERIFY_PARAM_clear_flags(p: Ptr, flags: c_ulong) -> c_int;
        pub(super) fn X509_VERIFY_PARAM_set_flags(p: Ptr, flags: c_ulong) -> c_int;
        pub(super) fn X509_VERIFY_PARAM_set_hostflags(p: Ptr, flags: u32);
        pub(super) fn RAND_pseudo_bytes(buf: *mut u8, n: c_int) -> c_int;
        pub(super) fn RAND_status() -> c_int;
        pub(super) fn RAND_add(data: *const u8, n: c_int, entropy: f64);
        pub(super) fn RAND_bytes(buf: *mut u8, n: c_int) -> c_int;
        pub(super) fn X509_get_default_cert_dir() -> *const c_char;
        pub(super) fn X509_get_default_cert_file() -> *const c_char;
        pub(super) fn X509_get_default_cert_dir_env() -> *const c_char;
        pub(super) fn X509_get_default_cert_file_env() -> *const c_char;
        pub(super) fn ERR_clear_error();
        pub(super) fn OBJ_txt2obj(text: *const c_char, no_name: c_int) -> Ptr;
        pub(super) fn OBJ_nid2obj(nid: c_int) -> Ptr;
        pub(super) fn OBJ_obj2nid(obj: Ptr) -> c_int;
        pub(super) fn OBJ_obj2txt(buf: *mut c_char, size: c_int, obj: Ptr, no_name: c_int)
            -> c_int;
        pub(super) fn OBJ_nid2ln(nid: c_int) -> *const c_char;
        pub(super) fn OBJ_nid2sn(nid: c_int) -> *const c_char;
        pub(super) fn ASN1_OBJECT_free(obj: Ptr);
        pub(super) fn BIO_s_mem() -> Ptr;
        pub(super) fn BIO_new(method: Ptr) -> Ptr;
        pub(super) fn BIO_free(bio: Ptr) -> c_int;
        pub(super) fn BIO_up_ref(bio: Ptr) -> c_int;
        pub(super) fn X509_VERIFY_PARAM_set1_ip_asc(param: Ptr, ip: *const c_char) -> c_int;
        pub(super) fn X509_verify_cert_error_string(n: c_long) -> *const c_char;
        pub(super) fn ERR_get_error() -> c_ulong;
        pub(super) fn ERR_reason_error_string(n: c_ulong) -> *const c_char;
        pub(super) fn BIO_ctrl(bio: Ptr, cmd: c_int, n: c_long, p: Ptr) -> c_long;
        pub(super) fn BIO_ctrl_pending(bio: Ptr) -> usize;
        pub(super) fn BIO_read_ex(bio: Ptr, data: *mut u8, len: usize, count: *mut usize) -> c_int;
        pub(super) fn BIO_write_ex(
            bio: Ptr,
            data: *const u8,
            len: usize,
            count: *mut usize,
        ) -> c_int;
    }
}
struct NativeTlsContext {
    ptr: std::ptr::NonNull<std::ffi::c_void>,
    protocol: i32,
    identity: std::rc::Rc<()>,
}
impl Drop for NativeTlsContext {
    fn drop(&mut self) {
        unsafe { openssl_context::SSL_CTX_free(self.ptr.as_ptr()) }
    }
}
impl NativeTlsContext {
    fn new(protocol: &Value, ciphers: &Value) -> Result<Self, PyError> {
        use openssl_context::*;
        let proto: i32 = protocol
            .number()
            .ok_or_else(|| {
                format!(
                    "TypeError: '{}' object cannot be interpreted as an integer",
                    protocol.type_name()
                )
            })?
            .parse()
            .map_err(|_| "OverflowError: Python int too large to convert to C int")?;
        let invalid = || format!("ValueError: invalid or unsupported protocol version {proto}");
        let &(_, options, flags, minimum, maximum) = TLS_DEFAULTS
            .iter()
            .find(|d| d.0 == proto)
            .ok_or_else(invalid)?;
        // These protocol numbers identify CPython's _ssl protocol enum, not wire versions.
        unsafe {
            let method = match proto {
                2 => TLS_method(),
                16 => TLS_client_method(),
                17 => TLS_server_method(),
                3 => TLSv1_method(),
                4 => TLSv1_1_method(),
                5 => TLSv1_2_method(),
                _ => return Err(invalid().into()),
            };
            let ptr = std::ptr::NonNull::new(SSL_CTX_new(method))
                .ok_or("RuntimeError: unable to allocate OpenSSL context")?;
            let ctx = Self {
                ptr,
                protocol: proto,
                identity: std::rc::Rc::new(()),
            };
            let raw = ptr.as_ptr();
            SSL_CTX_clear_options(raw, SSL_CTX_get_options(raw) & !options);
            SSL_CTX_set_options(raw, options);
            let param = SSL_CTX_get0_param(raw);
            if X509_VERIFY_PARAM_clear_flags(param, X509_VERIFY_PARAM_get_flags(param) & !flags)
                != 1
                || X509_VERIFY_PARAM_set_flags(param, flags) != 1
            {
                return Err(
                    "RuntimeError: unable to configure certificate verification flags".into(),
                );
            }
            X509_VERIFY_PARAM_set_hostflags(param, 4); // X509_CHECK_FLAG_NO_PARTIAL_WILDCARDS
            SSL_CTX_set_verify(raw, if proto == 16 { 3 } else { 0 }, None);
            if matches!(proto, 2 | 16 | 17) {
                for (cmd, version) in [(123, minimum), (124, maximum)] {
                    if SSL_CTX_ctrl(raw, cmd, i64::from(version.max(0)), std::ptr::null_mut()) != 1
                    {
                        return Err("RuntimeError: unable to configure TLS protocol bounds".into());
                    }
                }
            }
            if !ctx.ciphers(ciphers)? {
                return Err("RuntimeError: unable to configure target TLS cipher list".into());
            }
            Ok(ctx)
        }
    }
    fn ciphers(&self, value: &Value) -> Result<bool, PyError> {
        let Value::Str(s) = value else {
            return Err("TypeError: cipherlist must be a string".into());
        };
        let text = std::ffi::CString::new(s.as_bytes())
            .map_err(|_| "ValueError: embedded null character")?;
        let ok = unsafe {
            openssl_context::SSL_CTX_set_cipher_list(self.ptr.as_ptr(), text.as_ptr()) == 1
        };
        if !ok {
            unsafe { openssl_context::ERR_clear_error() }
        }
        Ok(ok)
    }
    fn get(&self, key: &str) -> Result<Value, PyError> {
        use openssl_context::*;
        let p = self.ptr.as_ptr();
        let ctrl = |cmd| unsafe { SSL_CTX_ctrl(p, cmd, 0, std::ptr::null_mut()) };
        let number = unsafe {
            match key {
                "protocol" => i64::from(self.protocol),
                "check_hostname" => return Ok(Value::Bool(self.protocol == 16)),
                "verify_mode" => match SSL_CTX_get_verify_mode(p) {
                    0 => 0,
                    1 => 1,
                    _ => 2,
                },
                "options" => return Ok(Value::Int(SSL_CTX_get_options(p).to_string())),
                "verify_flags" => {
                    return Ok(Value::Int(
                        X509_VERIFY_PARAM_get_flags(SSL_CTX_get0_param(p)).to_string(),
                    ))
                }
                "security_level" => i64::from(SSL_CTX_get_security_level(p)),
                "num_tickets" => return Ok(Value::Int(SSL_CTX_get_num_tickets(p).to_string())),
                "minimum_version" => match ctrl(130) {
                    0 => -2,
                    v => v,
                },
                "maximum_version" => match ctrl(131) {
                    0 => -1,
                    v => v,
                },
                "session_stats" => {
                    let counters = [
                        ("number", 20),
                        ("connect", 21),
                        ("connect_good", 22),
                        ("connect_renegotiate", 23),
                        ("accept", 24),
                        ("accept_good", 25),
                        ("accept_renegotiate", 26),
                        ("hits", 27),
                        ("misses", 29),
                        ("timeouts", 30),
                        ("cache_full", 31),
                    ];
                    return Ok(Value::dictionary(
                        counters
                            .iter()
                            .map(|(name, cmd)| {
                                (name.to_string(), Value::Int(ctrl(*cmd).to_string()))
                            })
                            .collect(),
                    ));
                }
                _ => return Err("AttributeError: unknown SSL context property".into()),
            }
        };
        Ok(Value::Int(number.to_string()))
    }
}
enum NativeTlsResource {
    Context(NativeTlsContext),
    Bio(MemoryBio),
    Connection(TlsConnection),
    Session(TlsSession),
}
struct MemoryBio {
    ptr: std::ptr::NonNull<std::ffi::c_void>,
    eof_written: bool,
}
impl Drop for MemoryBio {
    fn drop(&mut self) {
        unsafe {
            openssl_context::BIO_free(self.ptr.as_ptr());
        }
    }
}
impl MemoryBio {
    fn new() -> Result<Self, PyError> {
        let ptr = unsafe { openssl_context::BIO_new(openssl_context::BIO_s_mem()) };
        Ok(Self {
            ptr: std::ptr::NonNull::new(ptr).ok_or("MemoryError: allocating SSL memory BIO")?,
            eof_written: false,
        })
    }
    fn pending(&self) -> usize {
        unsafe { openssl_context::BIO_ctrl_pending(self.ptr.as_ptr()) }
    }
    fn read(&self, size: &Value) -> Result<Value, PyError> {
        let n: i32 = size
            .number()
            .ok_or_else(|| {
                format!(
                    "TypeError: '{}' object cannot be interpreted as an integer",
                    size.type_name()
                )
            })?
            .parse()
            .map_err(|_| "OverflowError: Python int too large to convert to C int")?;
        let pending = self.pending();
        let len = if n < 0 {
            pending
        } else {
            pending.min(n as usize)
        };
        let mut data = vec![0; len];
        if len > 0 {
            let mut count = 0;
            if unsafe {
                openssl_context::BIO_read_ex(self.ptr.as_ptr(), data.as_mut_ptr(), len, &mut count)
            } != 1
            {
                return Err("RuntimeError: SSL memory BIO read failed".into());
            }
            data.truncate(count);
        }
        Ok(Value::Bytes(data))
    }
    fn write(&self, bytes: &Value) -> Result<Value, PyError> {
        let write = |data: &[u8]| -> Result<Value, PyError> {
            if data.len() > i32::MAX as usize {
                return Err("OverflowError: input buffer too large".into());
            }
            if self.eof_written {
                return Ok(Value::None);
            }
            let mut n = 0;
            if !data.is_empty()
                && unsafe {
                    openssl_context::BIO_write_ex(
                        self.ptr.as_ptr(),
                        data.as_ptr(),
                        data.len(),
                        &mut n,
                    )
                } != 1
            {
                return Err("MemoryError: SSL memory BIO write failed".into());
            }
            Ok(Value::Int(n.to_string()))
        };
        match bytes {
            Value::Bytes(b) => write(b),
            Value::ByteArray(b) => write(&b.borrow()),
            _ => Err(format!(
                "TypeError: a bytes-like object is required, not '{}'",
                bytes.type_name()
            )
            .into()),
        }
    }
    fn call(&mut self, slot: &str, params: &[Value]) -> Result<Value, PyError> {
        match (slot, params) {
            ("@_ssl.bio_pending", []) => Ok(Value::Int(self.pending().to_string())),
            ("@_ssl.bio_eof", []) => Ok(Value::Bool(self.eof_written && self.pending() == 0)),
            ("@_ssl.bio_write_eof", []) => {
                unsafe {
                    openssl_context::BIO_ctrl(self.ptr.as_ptr(), 130, 0, std::ptr::null_mut());
                }
                self.eof_written = true;
                Ok(Value::None)
            }
            ("@_ssl.bio_read", [size]) => self.read(size),
            ("@_ssl.bio_write", [data]) => self.write(data),
            _ => Err("TypeError: invalid memory BIO operation".into()),
        }
    }
}
fn ssl_context_call(slot: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
    if slot == "@_ssl.cert_paths" {
        use openssl_context::*;
        let paths = unsafe {
            [
                X509_get_default_cert_file_env(),
                X509_get_default_cert_file(),
                X509_get_default_cert_dir_env(),
                X509_get_default_cert_dir(),
            ]
        };
        return Ok(Value::Tuple(
            paths
                .iter()
                .map(|p| tls_string(*p).map(Value::text).unwrap_or(Value::None))
                .collect(),
        ));
    }
    if slot.starts_with("@_ssl.rand_") {
        return tls_random(slot, &args.pos);
    }
    if matches!(slot, "@_ssl.oid_text" | "@_ssl.oid_number") {
        return tls_oid(slot, &args.pos);
    }
    let Some((Value::Instance(instance), params)) = args.pos.split_first() else {
        return Err("TypeError: expected an SSL context".into());
    };
    match (slot, params) {
        ("@_ssl.context_init", [protocol, ciphers]) => {
            let ctx = NativeTlsContext::new(protocol, ciphers)?;
            *instance.5.borrow_mut() = Some(Box::new(NativeTlsResource::Context(ctx)));
            Ok(Value::None)
        }
        ("@_ssl.bio_init", []) => {
            *instance.5.borrow_mut() = Some(Box::new(NativeTlsResource::Bio(MemoryBio::new()?)));
            Ok(Value::None)
        }
        _ => {
            let mut borrow = instance
                .5
                .try_borrow_mut()
                .map_err(|_| "TypeError: conflicting TLS resources")?;
            let resource = borrow
                .as_deref_mut()
                .and_then(|v| v.downcast_mut::<NativeTlsResource>())
                .ok_or("RuntimeError: uninitialized TLS resource")?;
            let ctx = match resource {
                NativeTlsResource::Bio(bio) => return bio.call(slot, params),
                NativeTlsResource::Context(ctx) => ctx,
                NativeTlsResource::Connection(conn) => return conn.call(slot, state, params),
                NativeTlsResource::Session(session) => return session.call(slot, params),
            };
            match (slot, params) {
                ("@_ssl.context_get", [Value::Str(key)]) => ctx.get(key),
                ("@_ssl.context_options", [option]) => {
                    let mask: u64 = option
                        .number()
                        .ok_or("TypeError: expected an integer")?
                        .parse()
                        .map_err(|_| "OverflowError: SSL options out of range")?;
                    let raw = ctx.ptr.as_ptr();
                    unsafe {
                        let old = openssl_context::SSL_CTX_get_options(raw);
                        openssl_context::SSL_CTX_clear_options(raw, old & !mask);
                        openssl_context::SSL_CTX_set_options(raw, mask & !old);
                    }
                    Ok(Value::None)
                }

                ("@_ssl.context_ciphers", [ciphers]) => Ok(Value::Bool(ctx.ciphers(ciphers)?)),
                _ => ctx.connection_call(slot, state, params),
            }
        }
    }
}

fn tls_oid(slot: &str, args: &[Value]) -> Result<Value, PyError> {
    use openssl_context::*;
    fn describe(obj: *mut std::ffi::c_void) -> Result<Value, PyError> {
        unsafe {
            let id = OBJ_obj2nid(obj);
            if id == 0 {
                return Err("ValueError: Unknown object".into());
            }
            let len = OBJ_obj2txt(std::ptr::null_mut(), 0, obj, 1);
            let oid = if len > 0 {
                let size = len.checked_add(1).ok_or("OverflowError: OID too long")?;
                let mut buf = vec![0; size as usize];
                if OBJ_obj2txt(buf.as_mut_ptr(), size, obj, 1) != len {
                    return Err("RuntimeError: OID conversion failed".into());
                }
                Value::text(tls_string(buf.as_ptr()).ok_or("RuntimeError: invalid OID")?)
            } else {
                Value::None
            };
            Ok(Value::Tuple(vec![
                Value::Int(id.to_string()),
                tls_string(OBJ_nid2sn(id))
                    .map(Value::text)
                    .unwrap_or(Value::None),
                tls_string(OBJ_nid2ln(id))
                    .map(Value::text)
                    .unwrap_or(Value::None),
                oid,
            ]))
        }
    }
    unsafe {
        ERR_clear_error();
    }
    match (slot, args) {
        ("@_ssl.oid_text", [value, accept_names]) => {
            let Value::Str(text) = value else {
                return Err(format!(
                    "TypeError: txt2obj() argument 'txt' must be str, not {}",
                    value.type_name()
                )
                .into());
            };
            let name = std::ffi::CString::new(text.as_bytes())
                .map_err(|_| "ValueError: embedded null character")?;
            let obj = unsafe { OBJ_txt2obj(name.as_ptr(), i32::from(!accept_names.truth())) };
            if obj.is_null() {
                unsafe { ERR_clear_error() };
                return Err(format!("ValueError: unknown object '{text}'").into());
            }
            let result = describe(obj);
            unsafe {
                ASN1_OBJECT_free(obj);
            }
            result
        }
        ("@_ssl.oid_number", [value]) => {
            let id: i32 = value
                .number()
                .ok_or_else(|| {
                    format!(
                        "TypeError: '{}' object cannot be interpreted as an integer",
                        value.type_name()
                    )
                })?
                .parse()
                .map_err(|_| "OverflowError: Python int too large to convert to C int")?;
            if id < 0 {
                return Err("ValueError: NID must be positive.".into());
            }
            let obj = unsafe { OBJ_nid2obj(id) };
            if obj.is_null() {
                unsafe { ERR_clear_error() };
                return Err(format!("ValueError: unknown NID {id}").into());
            }
            describe(obj)
        }
        _ => Err("TypeError: invalid OID operation".into()),
    }
}

fn tls_random(slot: &str, args: &[Value]) -> Result<Value, PyError> {
    use openssl_context::*;
    match (slot, args) {
        ("@_ssl.rand_status", []) => Ok(Value::Bool(unsafe { RAND_status() } == 1)),
        ("@_ssl.rand_bytes" | "@_ssl.rand_pseudo", [size]) => {
            let n: i32 = size
                .number()
                .ok_or_else(|| {
                    format!(
                        "TypeError: '{}' object cannot be interpreted as an integer",
                        size.type_name()
                    )
                })?
                .parse()
                .map_err(|_| "OverflowError: Python int too large to convert to C int")?;
            if n < 0 {
                return Err("ValueError: num must be positive".into());
            }
            let mut data = vec![0; n as usize];
            if slot == "@_ssl.rand_pseudo" {
                let strength = unsafe { RAND_pseudo_bytes(data.as_mut_ptr(), n) };
                if strength < 0 {
                    return Err("RuntimeError: OpenSSL pseudo-random generation failed".into());
                }
                return Ok(Value::Tuple(vec![
                    Value::Bytes(data),
                    Value::Bool(strength == 1),
                ]));
            }
            if unsafe { RAND_bytes(data.as_mut_ptr(), n) } != 1 {
                return Ok(Value::None);
            }
            Ok(Value::Bytes(data))
        }
        ("@_ssl.rand_add", [value, estimate]) => {
            let entropy = estimate.as_float()?;
            let add = |bytes: &[u8]| -> Result<Value, PyError> {
                let n: i32 = bytes
                    .len()
                    .try_into()
                    .map_err(|_| "OverflowError: entropy buffer too long")?;
                unsafe {
                    RAND_add(bytes.as_ptr(), n, entropy);
                }
                Ok(Value::None)
            };
            match value {
                Value::Str(s) => add(s.as_bytes()),
                Value::Bytes(b) => add(b),
                Value::ByteArray(b) => add(&b.borrow()),
                _ => Err(format!(
                    "TypeError: a bytes-like object is required, not '{}'",
                    value.type_name()
                )
                .into()),
            }
        }
        _ => Err("TypeError: invalid OpenSSL random operation".into()),
    }
}
