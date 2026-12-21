// Use the target libc's address parser and formatter, including its IPv6 spelling.
fn socket_address_call(name: &str, args: CallArgs) -> Result<Value, PyError> {
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_int, c_void};
    extern "C" {
        fn inet_pton(family: c_int, text: *const c_char, address: *mut c_void) -> c_int;
        fn inet_ntop(
            family: c_int,
            address: *const c_void,
            text: *mut c_char,
            size: u32,
        ) -> *const c_char;
    }
    let [family, input] = args.pos.as_slice() else {
        return Err("TypeError: expected two positional arguments".into());
    };
    if !args.keywords.is_empty() {
        return Err("TypeError: keyword arguments are unsupported".into());
    }
    let family: i32 = family
        .number()
        .ok_or("TypeError: family must be an integer")?
        .parse()
        .map_err(|_| "OverflowError: address family exceeds C int")?;
    let length = if family == SOCKET_IPV4 {
        4
    } else if family == SOCKET_IPV6 {
        16
    } else {
        0
    };
    if name == "inet_pton" {
        let Value::Str(text) = input else {
            return Err("TypeError: address must be str".into());
        };
        let text =
            CString::new(text.as_bytes()).map_err(|_| "ValueError: embedded null character")?;
        if length == 0 {
            return Err("OSError: address family not supported".into());
        }
        let mut packed = [0u8; 16];
        match unsafe { inet_pton(family, text.as_ptr(), packed.as_mut_ptr().cast()) } {
            1 => Ok(Value::Bytes(packed[..length].to_vec())),
            0 => Err("OSError: illegal IP address string passed to inet_pton".into()),
            _ => Err(file_error(std::io::Error::last_os_error()).into()),
        }
    } else {
        let packed = match input {
            Value::Bytes(v) => v.clone(),
            Value::ByteArray(v) => v.borrow().clone(),
            _ => return Err("TypeError: address must be bytes-like".into()),
        };
        if length == 0 {
            return Err(format!("ValueError: unknown address family {family}").into());
        }
        if packed.len() != length {
            return Err("ValueError: invalid length of packed IP address string".into());
        }
        let mut text = [0 as c_char; 46];
        let result = unsafe {
            inet_ntop(
                family,
                packed.as_ptr().cast(),
                text.as_mut_ptr(),
                text.len() as u32,
            )
        };
        if result.is_null() {
            return Err(file_error(std::io::Error::last_os_error()).into());
        }
        Ok(Value::text(
            unsafe { CStr::from_ptr(text.as_ptr()) }
                .to_string_lossy()
                .into_owned(),
        ))
    }
}
