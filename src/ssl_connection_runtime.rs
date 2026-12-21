// SSL_new, SSL_get1_session and BIO_up_ref each transfer one owned reference.
type TlsPointer = std::ptr::NonNull<std::ffi::c_void>;
struct TlsConnection {
    hostname: Option<String>,
    ptr: TlsPointer,
    context_id: std::rc::Rc<()>,
}
struct TlsSession {
    ptr: TlsPointer,
    context_id: std::rc::Rc<()>,
}
impl Drop for TlsConnection {
    fn drop(&mut self) {
        unsafe {
            openssl_context::SSL_free(self.ptr.as_ptr());
        }
    }
}
impl Drop for TlsSession {
    fn drop(&mut self) {
        unsafe {
            openssl_context::SSL_SESSION_free(self.ptr.as_ptr());
        }
    }
}
fn tls_object(class: &Value, state: &State, resource: NativeTlsResource) -> Result<Value, PyError> {
    let instance = class.clone().new_instance(state)?;
    let Value::Instance(obj) = &instance else {
        return Err("TypeError: expected a TLS class".into());
    };
    *obj.5.borrow_mut() = Some(Box::new(resource));
    Ok(instance)
}
fn tls_status(code: i32, value: Value) -> Value {
    Value::Tuple(vec![Value::Int(code.to_string()), value])
}
fn tls_string(ptr: *const std::ffi::c_char) -> Option<String> {
    if ptr.is_null() {
        None
    } else {
        Some(
            unsafe { std::ffi::CStr::from_ptr(ptr) }
                .to_string_lossy()
                .into_owned(),
        )
    }
}
fn tls_reason() -> String {
    unsafe {
        let code = openssl_context::ERR_get_error();
        let text = tls_string(openssl_context::ERR_reason_error_string(code))
            .unwrap_or_else(|| "OpenSSL operation failed".into());
        openssl_context::ERR_clear_error();
        text
    }
}
fn tls_path(v: &Value, state: &State) -> Result<Option<std::ffi::CString>, PyError> {
    if matches!(v, Value::None) {
        return Ok(None);
    }
    let (bytes, _) = path_bytes(v.clone(), state)?;
    Ok(Some(
        std::ffi::CString::new(bytes).map_err(|_| "ValueError: embedded null byte")?,
    ))
}
unsafe extern "C" fn no_tls_password(
    _: *mut std::ffi::c_char,
    _: i32,
    _: i32,
    _: *mut std::ffi::c_void,
) -> i32 {
    0
}
impl NativeTlsContext {
    fn connection_call(
        &self,
        slot: &str,
        state: &State,
        params: &[Value],
    ) -> Result<Value, PyError> {
        use openssl_context::*;
        let ctx = self.ptr.as_ptr();
        unsafe {
            ERR_clear_error();
        }
        let ok = match (slot, params) {
            ("@_ssl.context_default_trust", []) => unsafe {
                SSL_CTX_set_default_verify_paths(ctx) == 1
            },
            ("@_ssl.context_trust", [file, dir]) => {
                let file = tls_path(file, state)?;
                let dir = tls_path(dir, state)?;
                unsafe {
                    SSL_CTX_load_verify_locations(
                        ctx,
                        file.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                        dir.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                    ) == 1
                }
            }
            ("@_ssl.context_chain", [cert, key]) => {
                let cert =
                    tls_path(cert, state)?.ok_or("TypeError: expected a certificate file")?;
                let key = tls_path(key, state)?.ok_or("TypeError: expected a key file")?;
                unsafe {
                    SSL_CTX_set_default_passwd_cb(ctx, Some(no_tls_password));
                    SSL_CTX_use_certificate_chain_file(ctx, cert.as_ptr()) == 1
                        && SSL_CTX_use_PrivateKey_file(ctx, key.as_ptr(), 1) == 1
                        && SSL_CTX_check_private_key(ctx) == 1
                }
            }
            ("@_ssl.context_wrap_bio", [class, incoming, outgoing, server, host, session]) => {
                return self.wrap(
                    state,
                    class,
                    incoming,
                    outgoing,
                    server.truth(),
                    host,
                    session,
                );
            }
            _ => return Err("TypeError: invalid TLS context operation".into()),
        };
        Ok(if ok {
            tls_status(0, Value::None)
        } else {
            tls_status(1, Value::text(tls_reason()))
        })
    }
    fn wrap(
        &self,
        state: &State,
        class: &Value,
        incoming: &Value,
        outgoing: &Value,
        server: bool,
        host: &Value,
        session: &Value,
    ) -> Result<Value, PyError> {
        use openssl_context::*;
        if server && self.protocol == 16 || !server && self.protocol == 17 {
            return Ok(tls_status(
                1,
                Value::text("TLS context does not support this connection role".into()),
            ));
        }
        let ptr = std::ptr::NonNull::new(unsafe { SSL_new(self.ptr.as_ptr()) })
            .ok_or("RuntimeError: SSL_new failed")?;
        let ssl = ptr.as_ptr();
        let conn = TlsConnection {
            hostname: if let Value::Str(host) = host {
                Some(host.to_string())
            } else {
                None
            },
            ptr,
            context_id: self.identity.clone(),
        };
        for (value, reading) in [(incoming, true), (outgoing, false)] {
            let Value::Instance(obj) = value else {
                return Err("TypeError: expected a MemoryBIO".into());
            };
            let resource = obj
                .5
                .try_borrow()
                .map_err(|_| "TypeError: expected a MemoryBIO")?;
            let Some(NativeTlsResource::Bio(bio)) = resource
                .as_deref()
                .and_then(|v| v.downcast_ref::<NativeTlsResource>())
            else {
                return Err("TypeError: expected a MemoryBIO".into());
            };
            let b = bio.ptr.as_ptr();
            unsafe {
                if BIO_up_ref(b) != 1 {
                    return Err("RuntimeError: could not retain SSL BIO".into());
                }
                if reading {
                    SSL_set0_rbio(ssl, b)
                } else {
                    SSL_set0_wbio(ssl, b)
                }
            }
        }
        unsafe {
            if server {
                SSL_set_accept_state(ssl)
            } else {
                SSL_set_connect_state(ssl)
            }
        }
        if !matches!(host, Value::None) {
            let Value::Str(name) = host else {
                return Err("TypeError: TLS hostname must be a string".into());
            };
            if name.is_empty() || name.starts_with('.') {
                return Err("ValueError: server_hostname cannot be an empty string or start with a leading dot.".into());
            }
            if !name.is_ascii() {
                return Err("ValueError: TLS hostname must be IDNA encoded".into());
            }
            let c = std::ffi::CString::new(name.as_bytes())
                .map_err(|_| "TypeError: embedded null character")?;
            let ip = name.parse::<std::net::IpAddr>().is_ok();
            unsafe {
                if !ip && SSL_ctrl(ssl, 55, 0, c.as_ptr().cast_mut().cast()) != 1 {
                    return Err("RuntimeError: unable to set SNI".into());
                }
                if self.protocol == 16 {
                    let result = if ip {
                        X509_VERIFY_PARAM_set1_ip_asc(SSL_get0_param(ssl), c.as_ptr())
                    } else {
                        SSL_set1_host(ssl, c.as_ptr())
                    };
                    if result != 1 {
                        return Err(
                            "RuntimeError: unable to configure peer identity verification".into(),
                        );
                    }
                }
            }
        }
        if !matches!(session, Value::None) {
            if server {
                return Err("ValueError: Cannot set session for server-side SSLSocket.".into());
            }
            let Value::Instance(obj) = session else {
                return Err("TypeError: Value is not a SSLSession.".into());
            };
            let borrow = obj
                .5
                .try_borrow()
                .map_err(|_| "TypeError: Value is not a SSLSession.")?;
            let Some(NativeTlsResource::Session(sess)) = borrow
                .as_deref()
                .and_then(|v| v.downcast_ref::<NativeTlsResource>())
            else {
                return Err("TypeError: Value is not a SSLSession.".into());
            };
            if !std::rc::Rc::ptr_eq(&sess.context_id, &self.identity) {
                return Err("ValueError: Session refers to a different SSLContext.".into());
            }
            if unsafe { SSL_set_session(ssl, sess.ptr.as_ptr()) } != 1 {
                return Ok(tls_status(1, Value::text(tls_reason())));
            }
        }
        Ok(tls_status(
            0,
            tls_object(class, state, NativeTlsResource::Connection(conn))?,
        ))
    }
}
impl TlsConnection {
    fn call(&self, slot: &str, state: &State, params: &[Value]) -> Result<Value, PyError> {
        use openssl_context::*;
        let ssl = self.ptr.as_ptr();
        unsafe {
            ERR_clear_error();
        }
        let (ret, data) = match (slot, params) {
            ("@_ssl.tls_handshake", []) => (unsafe { SSL_do_handshake(ssl) }, Value::None),
            ("@_ssl.tls_version", []) => {
                return Ok(if unsafe { SSL_is_init_finished(ssl) } == 1 {
                    tls_string(unsafe { SSL_get_version(ssl) })
                        .map(Value::text)
                        .unwrap_or(Value::None)
                } else {
                    Value::None
                })
            }
            ("@_ssl.tls_session", [class]) => {
                let Some(ptr) = TlsPointer::new(unsafe { SSL_get1_session(ssl) }) else {
                    return Ok(Value::None);
                };
                let session = TlsSession {
                    ptr,
                    context_id: self.context_id.clone(),
                };
                return tls_object(class, state, NativeTlsResource::Session(session));
            }
            ("@_ssl.tls_write", [data]) => {
                let write = |bytes: &[u8]| {
                    let mut n = 0;
                    let ret = unsafe { SSL_write_ex(ssl, bytes.as_ptr(), bytes.len(), &mut n) };
                    (ret, Value::Int(n.to_string()))
                };
                match data {
                    Value::Bytes(b) => write(b),
                    Value::ByteArray(b) => write(&b.borrow()),
                    _ => return Err("TypeError: expected a bytes-like object".into()),
                }
            }
            ("@_ssl.tls_read", [size]) => {
                let size: i32 = size
                    .number()
                    .ok_or("TypeError: expected a byte count")?
                    .parse()
                    .map_err(|_| "OverflowError: invalid SSL read length")?;
                if size < 0 {
                    return Err("ValueError: size should not be negative".into());
                }
                if size == 0 {
                    return Ok(tls_status(0, Value::Bytes(vec![])));
                }
                // A single SSL_read_ex returns at most one 16 KiB application record.
                let mut bytes = vec![0; (size as usize).min(16384)];
                let mut n = 0;
                let ret = unsafe { SSL_read_ex(ssl, bytes.as_mut_ptr(), bytes.len(), &mut n) };
                bytes.truncate(n);
                (ret, Value::Bytes(bytes))
            }
            _ => return Err("TypeError: invalid TLS connection operation".into()),
        };
        if ret == 1 {
            return Ok(tls_status(0, data));
        }
        let error = unsafe { SSL_get_error(ssl, ret) };
        let verification = unsafe { SSL_get_verify_result(ssl) };
        let message = match error {
            2 => "The operation did not complete (read)".into(),
            3 => "The operation did not complete (write)".into(),
            6 if slot == "@_ssl.tls_read" => return Ok(tls_status(0, Value::Bytes(vec![]))),
            1 if verification != 0 => {
                let detail = match (verification, self.hostname.as_deref()) {
                    (62, Some(host)) => {
                        format!("Hostname mismatch, certificate is not valid for '{host}'.")
                    }
                    (64, Some(host)) => {
                        format!("IP address mismatch, certificate is not valid for '{host}'.")
                    }
                    _ => tls_string(unsafe { X509_verify_cert_error_string(verification) })
                        .unwrap_or_else(|| "certificate verify failed".into()),
                };
                unsafe {
                    ERR_clear_error();
                }
                return Ok(tls_status(
                    -1,
                    Value::Tuple(vec![
                        Value::Int(verification.to_string()),
                        Value::text(detail),
                    ]),
                ));
            }
            _ => tls_reason(),
        };
        Ok(tls_status(error, Value::text(message)))
    }
}
impl TlsSession {
    fn call(&self, slot: &str, params: &[Value]) -> Result<Value, PyError> {
        use openssl_context::*;
        let ("@_ssl.tls_session_attr", [Value::Str(name)]) = (slot, params) else {
            return Err("TypeError: invalid TLS session operation".into());
        };
        let s = self.ptr.as_ptr();
        unsafe {
            Ok(match name.as_ref() {
                "id" => {
                    let mut len = 0;
                    let p = SSL_SESSION_get_id(s, &mut len);
                    Value::Bytes(if len == 0 {
                        vec![]
                    } else {
                        std::slice::from_raw_parts(p, len as usize).to_vec()
                    })
                }
                "time" => Value::Int(SSL_SESSION_get_time(s).to_string()),
                "timeout" => Value::Int(SSL_SESSION_get_timeout(s).to_string()),
                "has_ticket" => Value::Bool(SSL_SESSION_has_ticket(s) != 0),
                "ticket_lifetime_hint" => {
                    Value::Int(SSL_SESSION_get_ticket_lifetime_hint(s).to_string())
                }
                _ => return Err("AttributeError: unknown TLS session attribute".into()),
            })
        }
    }
}
