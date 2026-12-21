// A primitive lock has no owning thread. Release wakes one waiting acquirer.
#[derive(Clone, Default)]
struct PrimitiveLock(std::sync::Arc<LockState>);
#[derive(Default)]
struct LockState {
    held: std::sync::Mutex<bool>,
    wake: std::sync::Condvar,
}
impl PartialEq for PrimitiveLock {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0)
    }
}
impl PrimitiveLock {
    fn acquire(&self, blocking: bool, timeout: Option<std::time::Duration>) -> bool {
        let mut held = self.0.held.lock().unwrap();
        if *held && blocking {
            held = match timeout {
                Some(duration) => {
                    self.0
                        .wake
                        .wait_timeout_while(held, duration, |locked| *locked)
                        .unwrap()
                        .0
                }
                None => self.0.wake.wait_while(held, |locked| *locked).unwrap(),
            };
        }
        if *held {
            return false;
        }
        *held = true;
        true
    }
    fn release(&self) -> Result<(), PyError> {
        let mut held = self.0.held.lock().unwrap();
        if !*held {
            return Err("RuntimeError: release unlocked lock".into());
        }
        *held = false;
        self.0.wake.notify_one();
        Ok(())
    }
    fn call(&self, name: &str, args: CallArgs) -> Result<Value, PyError> {
        if name == "acquire" {
            let values = args.bind(
                &["blocking", "timeout"],
                2,
                0,
                vec![Some(Value::Bool(true)), Some(Value::Int("-1".into()))],
                false,
                false,
            )?;
            let blocking = if LOCK_TRUTHY_BLOCKING {
                values[0].truth()
            } else {
                // CPython 3.11 parses this argument as a signed C int.
                values[0]
                    .number()
                    .ok_or("TypeError: blocking must be an integer")?
                    .parse::<i32>()
                    .map_err(|_| "OverflowError: blocking argument exceeds C int")?
                    != 0
            };
            let timeout = values[1].as_float()?;
            if timeout.is_nan() {
                return Err("ValueError: Invalid value NaN".into());
            }
            if !timeout.is_finite() || timeout > (i64::MAX / 1_000_000_000) as f64 {
                return Err("OverflowError: timeout value is too large".into());
            }
            if timeout != -1.0 && (!blocking || timeout < 0.0) {
                return Err("ValueError: invalid timeout for lock acquisition".into());
            }
            let duration = (timeout >= 0.0).then(|| std::time::Duration::from_secs_f64(timeout));
            return Ok(Value::Bool(self.acquire(blocking, duration)));
        }
        if !args.pos.is_empty() || !args.keywords.is_empty() {
            return Err("TypeError: lock method takes no arguments".into());
        }
        match name {
            "locked" => Ok(Value::Bool(*self.0.held.lock().unwrap())),
            "release" => {
                self.release()?;
                Ok(Value::None)
            }
            _ => unreachable!(),
        }
    }
}

// pthread_attr_t is opaque. This storage covers its public ABI on the supported
// Linux (glibc and musl) and Darwin targets, including 64-bit Darwin's 64 bytes.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn valid_stack_size(size: usize) -> bool {
    use std::ffi::{c_int, c_void};
    #[repr(align(16))]
    struct Attr([std::mem::MaybeUninit<u8>; 128]);
    extern "C" {
        fn pthread_attr_init(attr: *mut c_void) -> c_int;
        fn pthread_attr_setstacksize(attr: *mut c_void, size: usize) -> c_int;
        fn pthread_attr_destroy(attr: *mut c_void) -> c_int;
    }
    let mut storage = Attr([std::mem::MaybeUninit::uninit(); 128]);
    let attr = storage.0.as_mut_ptr().cast();
    unsafe {
        if pthread_attr_init(attr) != 0 {
            return false;
        }
        let valid = pthread_attr_setstacksize(attr, size) == 0;
        pthread_attr_destroy(attr);
        valid
    }
}
fn stack_size(state: &State, args: CallArgs) -> Result<Value, PyError> {
    if args.pos.len() > 1 || !args.keywords.is_empty() {
        return Err("TypeError: stack_size takes at most one positional argument".into());
    }
    let mut size = args
        .pos
        .into_iter()
        .next()
        .unwrap_or(Value::Int("0".into()));
    if size.number().is_none()
        && matches!(&size, Value::Instance(o) if o.0.class_member("__index__").is_some())
    {
        size = size
            .load_attr("__index__", state)?
            .user_call(state, vec![])?;
    }
    let size = size
        .number()
        .ok_or("TypeError: stack size requires an integer")?
        .parse::<isize>()
        .map_err(|_| "OverflowError: stack size exceeds ssize_t")?;
    if size < 0 {
        return Err("ValueError: size must be 0 or a positive value".into());
    }
    let size = size as usize;
    if size != 0 {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if size < 32768 || !valid_stack_size(size) {
            return Err(format!("ValueError: size not valid: {size} bytes").into());
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        return Err("RuntimeError: setting thread stack size is unsupported".into());
    }
    Ok(Value::Int(
        state.thread_stack_size.replace(size).to_string(),
    ))
}

fn thread_ident(args: CallArgs) -> Result<Value, PyError> {
    if !args.pos.is_empty() || !args.keywords.is_empty() {
        return Err("TypeError: get_ident takes no arguments".into());
    }
    #[cfg(unix)]
    {
        // CPython's POSIX threading backend converts pthread_self() to unsigned long.
        #[cfg(target_vendor = "apple")]
        type Pthread = *mut std::ffi::c_void;
        #[cfg(not(target_vendor = "apple"))]
        type Pthread = usize;
        extern "C" {
            fn pthread_self() -> Pthread;
        }
        Ok(Value::Int((unsafe { pthread_self() } as usize).to_string()))
    }
    #[cfg(not(unix))]
    Err("UnsupportedOperation: native thread identification requires Unix".into())
}

fn thread_native_id(args: CallArgs) -> Result<Value, PyError> {
    args.bind(&[], 0, 0, vec![], false, false)?;
    #[cfg(target_os = "linux")]
    {
        extern "C" {
            fn gettid() -> std::ffi::c_int;
        }
        return Ok(Value::Int(unsafe { gettid() }.to_string()));
    }
    #[cfg(target_vendor = "apple")]
    {
        extern "C" {
            fn pthread_threadid_np(thread: *mut std::ffi::c_void, id: *mut u64) -> i32;
        }
        let mut id = 0;
        let rc = unsafe { pthread_threadid_np(std::ptr::null_mut(), &mut id) };
        if rc != 0 {
            return Err(format!("OSError: {}", std::io::Error::from_raw_os_error(rc)).into());
        }
        return Ok(Value::Int(id.to_string()));
    }
    #[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
    Err("NotImplementedError: native thread IDs are unsupported on this target".into())
}

fn import_lock(slot: &str, args: CallArgs) -> Result<Value, PyError> {
    use std::sync::{Condvar, Mutex};
    use std::thread::ThreadId;
    static OWNER: Mutex<Option<(ThreadId, usize)>> = Mutex::new(None);
    static AVAILABLE: Condvar = Condvar::new();
    if !args.pos.is_empty() || !args.keywords.is_empty() {
        return Err("TypeError: import lock operation takes no arguments".into());
    }
    let current = std::thread::current().id();
    let mut owner = OWNER.lock().unwrap();
    match slot {
        "@implock.lock_held" => return Ok(Value::Bool(owner.is_some())),
        "@implock.acquire_lock" => {
            owner = AVAILABLE
                .wait_while(owner, |v| v.is_some_and(|(id, _)| id != current))
                .unwrap();
            match owner.as_mut() {
                Some((_, depth)) => *depth += 1,
                None => *owner = Some((current, 1)),
            }
        }
        "@implock.release_lock" => match owner.as_mut() {
            Some((id, depth)) if *id == current => {
                *depth -= 1;
                if *depth == 0 {
                    *owner = None;
                    AVAILABLE.notify_one();
                }
            }
            _ => return Err("RuntimeError: not holding the import lock".into()),
        },
        _ => unreachable!(),
    }
    Ok(Value::None)
}
