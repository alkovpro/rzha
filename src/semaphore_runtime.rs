fn semaphore_unlink(args: CallArgs) -> Result<Value, PyError> {
    let [Value::Str(name)] = args.pos.as_slice() else {
        return Err("TypeError: sem_unlink requires a string".into());
    };
    let name = std::ffi::CString::new(name.as_bytes())
        .map_err(|_| "ValueError: embedded null character")?;
    extern "C" {
        fn sem_unlink(name: *const std::ffi::c_char) -> std::ffi::c_int;
    }
    if unsafe { sem_unlink(name.as_ptr()) } != 0 {
        return Err(file_error(std::io::Error::last_os_error()).into());
    }
    Ok(Value::None)
}

mod linux_semlock {
    use super::*;
    use std::ffi::{c_char, c_int, c_long, c_void, CString};
    use std::ptr::NonNull;
    use std::rc::{Rc, Weak};

    #[repr(C)]
    struct Timespec {
        sec: c_long,
        nsec: c_long,
    }
    extern "C" {
        fn sem_open(name: *const c_char, flags: c_int, ...) -> *mut c_void;
        fn sem_unlink(name: *const c_char) -> c_int;
        fn sem_close(p: *mut c_void) -> c_int;
        fn sem_getvalue(p: *mut c_void, n: *mut c_int) -> c_int;
        fn sem_post(p: *mut c_void) -> c_int;
        fn sem_wait(p: *mut c_void) -> c_int;
        fn sem_trywait(p: *mut c_void) -> c_int;
        fn sem_timedwait(p: *mut c_void, deadline: *const Timespec) -> c_int;
    }
    struct Handle(NonNull<c_void>);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe {
                sem_close(self.0.as_ptr());
            }
        }
    }
    thread_local! {
        static INHERITED: std::cell::RefCell<std::collections::HashMap<usize, Weak<Handle>>> = Default::default();
    }
    struct Semaphore {
        handle: Rc<Handle>,
        kind: i32,
        max: i32,
        name: Value,
        count: i64,
        owner: Option<std::thread::ThreadId>,
    }
    fn last_error() -> PyError {
        let err = std::io::Error::last_os_error();
        if err.kind() == std::io::ErrorKind::AlreadyExists {
            format!("FileExistsError: {err}").into()
        } else {
            file_error(err).into()
        }
    }
    fn checked(result: i32) -> Result<(), PyError> {
        if result == 0 {
            Ok(())
        } else {
            Err(last_error())
        }
    }
    fn open(name: &Value, initial: Option<i32>, unlink: bool) -> Result<Rc<Handle>, PyError> {
        let Value::Str(name) = name else {
            return Err("TypeError: semaphore name must be str".into());
        };
        let name =
            CString::new(name.as_bytes()).map_err(|_| "ValueError: embedded null character")?;
        let raw = match initial {
            Some(value) => unsafe {
                sem_open(name.as_ptr(), 0o100 | 0o200, 0o600u32, value as u32)
            },
            None => unsafe { sem_open(name.as_ptr(), 0) },
        };
        let handle = Rc::new(Handle(NonNull::new(raw).ok_or_else(last_error)?));
        if unlink {
            checked(unsafe { sem_unlink(name.as_ptr()) })?;
            INHERITED.with(|registry| {
                let mut registry = registry.borrow_mut();
                registry.retain(|_, weak| weak.strong_count() != 0);
                registry.insert(raw as usize, Rc::downgrade(&handle));
            });
        }
        Ok(handle)
    }
    fn deadline(timeout: &Value) -> Result<Option<Timespec>, PyError> {
        if matches!(timeout, Value::None) {
            return Ok(None);
        }
        let secs = timeout.as_float()?;
        if secs.is_nan() {
            return Err("ValueError: Invalid value NaN".into());
        }
        let span = std::time::Duration::try_from_secs_f64(secs.max(0.0))
            .map_err(|_| "OverflowError: timeout too large")?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "OSError: invalid clock")?;
        let end = now
            .checked_add(span)
            .ok_or("OverflowError: timeout too large")?;
        Ok(Some(Timespec {
            sec: end
                .as_secs()
                .try_into()
                .map_err(|_| "OverflowError: timeout too large")?,
            nsec: end.subsec_nanos() as c_long,
        }))
    }
    pub(super) fn call(state: &State, args: CallArgs) -> Result<Value, PyError> {
        let [receiver, Value::Str(op), rest @ ..] = args.pos.as_slice() else {
            return Err("TypeError: invalid SemLock call".into());
        };
        let integer = |v: &Value| v.clone().process_int(state);
        let install = |obj: &Value, handle, kind, max, name| -> Result<(), PyError> {
            let Value::Instance(obj) = obj else {
                return Err("TypeError: expected a SemLock".into());
            };
            *obj.5.borrow_mut() = Some(Box::new(Semaphore {
                handle,
                kind,
                max,
                name,
                count: 0,
                owner: None,
            }));
            Ok(())
        };
        match (op.as_ref(), rest) {
            ("init", [kind, value, max, name, unlink]) => {
                let (kind, value, max, unlink) = (
                    integer(kind)?,
                    integer(value)?,
                    integer(max)?,
                    integer(unlink)? != 0,
                );
                if !matches!(kind, 0 | 1) {
                    return Err("ValueError: unrecognized kind".into());
                }
                install(
                    receiver,
                    open(name, Some(value), unlink)?,
                    kind,
                    max,
                    if unlink { Value::None } else { name.clone() },
                )?;
                return Ok(Value::None);
            }
            ("rebuild", [address, kind, max, name]) => {
                let handle = if matches!(name, Value::None) {
                    let address = address
                        .number()
                        .and_then(|s| s.parse::<usize>().ok())
                        .ok_or("TypeError: invalid semaphore handle")?;
                    INHERITED
                        .with(|r| r.borrow().get(&address).and_then(Weak::upgrade))
                        .ok_or("ValueError: unknown inherited semaphore handle")?
                } else {
                    open(name, None, false)?
                };
                let rebuilt = receiver.clone().new_instance(state)?;
                install(
                    &rebuilt,
                    handle,
                    integer(kind)?,
                    integer(max)?,
                    name.clone(),
                )?;
                return Ok(rebuilt);
            }
            _ => {}
        }
        let wait = if let ("acquire", [block, timeout]) = (op.as_ref(), rest) {
            Some((integer(block)? != 0, deadline(timeout)?))
        } else {
            None
        };
        let Value::Instance(obj) = receiver else {
            return Err("TypeError: expected a SemLock".into());
        };
        let mut payload = obj.5.borrow_mut();
        let s = payload
            .as_deref_mut()
            .and_then(|v| v.downcast_mut::<Semaphore>())
            .ok_or("TypeError: uninitialized SemLock")?;
        let ptr = s.handle.0.as_ptr();
        let value = || -> Result<i32, PyError> {
            let mut n = 0;
            checked(unsafe { sem_getvalue(ptr, &mut n) })?;
            Ok(n.max(0))
        };
        let current = std::thread::current().id();
        let mine = s.count > 0 && s.owner == Some(current);
        let int = |n: i64| Value::Int(n.to_string());
        match op.as_ref() {
            "kind" => Ok(int(s.kind.into())),
            "max" => Ok(int(s.max.into())),
            "value" => Ok(int(value()?.into())),
            "handle" => Ok(Value::Int((ptr as usize).to_string())),
            "name" => Ok(s.name.clone()),
            "count" => Ok(int(s.count)),
            "mine" => Ok(Value::Bool(mine)),
            "reset" => {
                s.count = 0;
                s.owner = None;
                Ok(Value::None)
            }
            "acquire" => {
                if s.kind != 0 || !mine {
                    let (block, end) = wait.unwrap();
                    loop {
                        let rc = unsafe {
                            if !block {
                                sem_trywait(ptr)
                            } else if let Some(end) = &end {
                                sem_timedwait(ptr, end)
                            } else {
                                sem_wait(ptr)
                            }
                        };
                        if rc == 0 {
                            break;
                        }
                        match std::io::Error::last_os_error().kind() {
                            std::io::ErrorKind::Interrupted => continue,
                            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => {
                                return Ok(Value::Bool(false))
                            }
                            _ => return Err(last_error()),
                        }
                    }
                }
                s.count += 1;
                s.owner = Some(current);
                Ok(Value::Bool(true))
            }
            "release" => {
                if s.kind == 0 && !mine {
                    return Err(
                        "AssertionError: attempt to release recursive lock not owned by thread"
                            .into(),
                    );
                }
                if s.kind != 0 || s.count == 1 {
                    if value()? >= s.max {
                        return Err("ValueError: semaphore or lock released too many times".into());
                    }
                    checked(unsafe { sem_post(ptr) })?;
                }
                s.count -= 1;
                Ok(Value::None)
            }
            _ => Err("TypeError: unknown SemLock operation".into()),
        }
    }
}
