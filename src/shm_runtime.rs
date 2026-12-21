fn posix_shared_memory(state: &State, args: CallArgs) -> Result<Value, PyError> {
    use std::ffi::{c_char, c_int, CString};
    extern "C" {
        fn shm_open(name: *const c_char, flags: c_int, mode: u32) -> c_int;
        fn shm_unlink(name: *const c_char) -> c_int;
    }
    let Some(Value::Str(path)) = args.pos.first() else {
        return Err("TypeError: shared memory name must be str".into());
    };
    let name = CString::new(path.as_bytes()).map_err(|_| "ValueError: embedded null character")?;
    let result = match args.pos.as_slice() {
        [_] => unsafe { shm_unlink(name.as_ptr()) },
        [_, flags, mode] => {
            let flags = flags.clone().process_int(state)?;
            let mode = mode.clone().process_int(state)?;
            unsafe { shm_open(name.as_ptr(), flags, mode as u32) }
        }
        _ => return Err("TypeError: invalid shared memory arguments".into()),
    };
    if result < 0 {
        let err = std::io::Error::last_os_error();
        return Err(if err.kind() == std::io::ErrorKind::AlreadyExists {
            format!("FileExistsError: {err}").into()
        } else {
            file_error(err).into()
        });
    }
    Ok(if args.pos.len() == 1 {
        Value::None
    } else {
        Value::Int(result.to_string())
    })
}
