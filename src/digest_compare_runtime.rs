// OpenSSL performs the content comparison in constant time for equal lengths.
fn digest_compare(args: CallArgs) -> Result<Value, PyError> {
    #[link(name = "crypto", kind = "static")]
    extern "C" {
        fn CRYPTO_memcmp(a: *const std::ffi::c_void, b: *const std::ffi::c_void, len: usize)
            -> i32;
    }
    let [a, b] = args.pos.as_slice() else {
        return Err("TypeError: compare_digest requires two arguments".into());
    };
    if !args.keywords.is_empty() {
        return Err("TypeError: compare_digest takes no keyword arguments".into());
    }
    let cmp = |a: &[u8], b: &[u8]| {
        let same_length = a.len() == b.len();
        let first = if same_length { a } else { b };
        let diff = unsafe { CRYPTO_memcmp(first.as_ptr().cast(), b.as_ptr().cast(), b.len()) };
        Value::Bool(same_length && diff == 0)
    };
    match (a, b) {
        (Value::Str(a), Value::Str(b)) if a.is_ascii() && b.is_ascii() => {
            Ok(cmp(a.as_bytes(), b.as_bytes()))
        }
        (Value::Str(_), Value::Str(_)) => {
            Err("TypeError: comparing strings with non-ASCII characters is not supported".into())
        }
        (Value::Bytes(a), Value::Bytes(b)) => Ok(cmp(a, b)),
        (Value::Bytes(a), Value::ByteArray(b)) => Ok(cmp(a, &b.borrow())),
        (Value::ByteArray(a), Value::Bytes(b)) => Ok(cmp(&a.borrow(), b)),
        (Value::ByteArray(a), Value::ByteArray(b)) => Ok(cmp(&a.borrow(), &b.borrow())),
        (Value::Bytes(_) | Value::ByteArray(_), other)
        | (other, Value::Bytes(_) | Value::ByteArray(_)) => Err(format!(
            "TypeError: a bytes-like object is required, not '{}'",
            other.type_name()
        )
        .into()),
        _ => Err(format!(
            "TypeError: unsupported operand types(s) or combination of types: '{}' and '{}'",
            a.type_name(),
            b.type_name()
        )
        .into()),
    }
}
