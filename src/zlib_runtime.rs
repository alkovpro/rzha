fn zlib_checksum(state: &State, args: CallArgs) -> Result<Value, PyError> {
    use std::ffi::c_ulong;
    #[link(name = "z")]
    extern "C" {
        fn crc32_z(crc: c_ulong, buf: *const u8, len: usize) -> c_ulong;
    }
    let [data, seed] = args.pos.as_slice() else {
        return Err("TypeError: expected data and CRC seed".into());
    };
    let converted;
    let digits = if let Some(n) = seed.number() {
        n
    } else {
        converted = seed
            .integer_method("__index__", state)?
            .ok_or("TypeError: expected an integer CRC seed")?;
        converted.number().unwrap()
    };
    // CPython masks arbitrary-width signed seeds to the low 32 bits.
    let unsigned = digits
        .trim_start_matches('-')
        .bytes()
        .fold(0u32, |n, digit| {
            n.wrapping_mul(10).wrapping_add(u32::from(digit - b'0'))
        });
    let initial = if digits.starts_with('-') {
        unsigned.wrapping_neg()
    } else {
        unsigned
    };
    let update = |bytes: &[u8]| unsafe { crc32_z(initial.into(), bytes.as_ptr(), bytes.len()) };
    let crc = match data {
        Value::Bytes(raw) => update(raw),
        Value::ByteArray(raw) => update(&raw.borrow()),
        _ => return Err("TypeError: a bytes-like object is required".into()),
    };
    Ok(Value::Int(crc.to_string()))
}
