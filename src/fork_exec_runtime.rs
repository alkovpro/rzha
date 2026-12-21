// Linux CPython 3.11 fork_exec argument layout used by spawnv_passfds.
// Prepare all strings, pointers and fd lists before fork. The child only calls
// async-signal-safe libc operations and never returns to the Rust runtime.
fn fork_exec_native(state: &State, args: CallArgs) -> Result<Value, PyError> {
    use std::ffi::{c_char, CString};
    extern "C" {
        fn fork() -> i32;
        fn close(fd: i32) -> i32;
        fn fcntl(fd: i32, cmd: i32, ...) -> i32;
        fn execv(path: *const c_char, argv: *const *const c_char) -> i32;
        fn write(fd: i32, buf: *const std::ffi::c_void, len: usize) -> isize;
        fn _exit(status: i32) -> !;
        fn __errno_location() -> *mut i32;
    }

    // The wire format is read by subprocess._execute_child in the parent.
    unsafe fn fail(pipe: i32, errno: i32, before_exec: bool) -> ! {
        let mut msg = [0u8; 32];
        msg[..8].copy_from_slice(b"OSError:");
        let mut len = 8;
        let mut started = false;
        for shift in (0..8).rev() {
            let digit = (errno as u32 >> (shift * 4)) & 15;
            if digit != 0 || started || shift == 0 {
                msg[len] = b"0123456789ABCDEF"[digit as usize];
                len += 1;
                started = true;
            }
        }
        msg[len] = b':';
        len += 1;
        if before_exec {
            msg[len..len + 6].copy_from_slice(b"noexec");
            len += 6;
        }
        while write(pipe, msg.as_ptr().cast(), len) < 0 && *__errno_location() == 4 {}
        _exit(255)
    }

    let a = &args.pos;
    if a.len() != 23 || !args.keywords.is_empty() {
        return Err("TypeError: fork_exec requires 23 positional arguments".into());
    }
    if !matches!(a[4], Value::None)
        || !matches!(a[5], Value::None)
        || !a[6..12].iter().all(|v| v.number() == Some("-1"))
        || a[14].truth()
        || a[15].truth()
        || a[16].number() != Some("-1")
        || !a[17..20].iter().all(|v| matches!(v, Value::None))
        || a[20].number() != Some("-1")
        || !matches!(a[21], Value::None)
    {
        return Err("NotImplementedError: unsupported fork_exec process options".into());
    }
    let strings = |value: &Value, bytes_only: bool| -> Result<Vec<CString>, PyError> {
        value
            .clone()
            .checked_iter_in(state)?
            .map(|arg| {
                let arg = arg?;
                if bytes_only && !matches!(arg, Value::Bytes(_)) {
                    return Err(
                        format!("TypeError: expected bytes, {} found", arg.type_name()).into(),
                    );
                }
                CString::new(path_bytes(arg, state)?.0)
                    .map_err(|_| "ValueError: embedded null byte".into())
            })
            .collect()
    };
    let argv = strings(&a[0], false)?;
    let paths = strings(&a[1], true)?;
    if argv.is_empty() || paths.is_empty() {
        return Err("ValueError: expected a nonempty executable and argument list".into());
    }
    let pointers: Vec<_> = argv
        .iter()
        .map(|arg| arg.as_ptr())
        .chain(std::iter::once(std::ptr::null()))
        .collect();
    let Value::Tuple(keep) = &a[3] else {
        return Err("TypeError: fork_exec pass_fds must be a tuple".into());
    };
    let keep: Vec<_> = keep
        .iter()
        .map(|v| v.clone().process_int(state))
        .collect::<Result<_, _>>()?;
    if keep.first().is_some_and(|fd| *fd < 0) || keep.windows(2).any(|w| w[0] >= w[1]) {
        return Err("ValueError: bad value(s) in fds_to_keep".into());
    }
    let read_fd = a[12].clone().process_int(state)?;
    let write_fd = a[13].clone().process_int(state)?;
    if a[2].truth() && write_fd < 3 {
        return Err("ValueError: errpipe_write must be >= 3".into());
    }
    let mut closing = Vec::new();
    if a[2].truth() {
        // Generated programs execute on a single thread. Snapshot after all
        // argument conversions, which may themselves open or close descriptors.
        for item in std::fs::read_dir("/proc/self/fd").map_err(file_error)? {
            let item = item.map_err(file_error)?;
            if let Ok(fd) = item.file_name().to_string_lossy().parse::<i32>() {
                if fd >= 3 && keep.binary_search(&fd).is_err() {
                    closing.push(fd);
                }
            }
        }
    }

    let pid = unsafe { fork() };
    if pid < 0 {
        return Err(file_error(std::io::Error::last_os_error()).into());
    }
    if pid == 0 {
        unsafe {
            for &fd in &keep {
                if fd != write_fd && fcntl(fd, 2, 0) < 0 {
                    fail(write_fd, *__errno_location(), true);
                }
            }
            if read_fd >= 0 {
                close(read_fd);
            }
            for fd in closing.iter().copied() {
                close(fd);
            }
            let mut first_error = 0;
            let mut last_error = 0;
            for path in &paths {
                execv(path.as_ptr(), pointers.as_ptr());
                last_error = *__errno_location();
                if first_error == 0 && !matches!(last_error, 2 | 20) {
                    first_error = last_error;
                }
            }
            fail(
                write_fd,
                if first_error == 0 {
                    last_error
                } else {
                    first_error
                },
                false,
            );
        }
    }
    Ok(Value::Int(pid.to_string()))
}
