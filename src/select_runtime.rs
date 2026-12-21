// POSIX descriptors remain borrowed. The result of select() contains the
// original Python objects, including repeated references to the same fd.
#[derive(Clone, Default)]
struct PollObject(std::rc::Rc<std::cell::RefCell<Vec<(i32, u16)>>>);
impl PartialEq for PollObject {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}
fn select_fd(value: &Value, state: &State) -> Result<i32, PyError> {
    let converted;
    let n = if let Some(n) = value.number() {
        n
    } else {
        converted = match value {
            Value::InputStream(_) => Value::Int("0".into()),
            Value::OutputStream(err, _) => Value::Int(if *err { "2" } else { "1" }.into()),
            Value::File(f) => f.method("fileno", &[])?,
            Value::Instance(_) => {
                let method = match value.clone().load_attr("fileno", state) {
                    Err(e) if e.kind() == "AttributeError" => {
                        return Err(
                            "TypeError: argument must be an int, or have a fileno() method".into(),
                        )
                    }
                    other => other?,
                };
                method.user_call(state, vec![])?
            }
            _ => {
                return Err("TypeError: argument must be an int, or have a fileno() method".into())
            }
        };
        converted
            .number()
            .ok_or("TypeError: fileno() returned a non-integer")?
    };
    let fd: i32 = n
        .parse()
        .map_err(|_| "OverflowError: file descriptor exceeds C int")?;
    if fd < 0 {
        return Err(
            format!("ValueError: file descriptor cannot be a negative integer ({fd})").into(),
        );
    }
    Ok(fd)
}
#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}
#[cfg(target_os = "macos")]
type PollCount = u32;
#[cfg(not(target_os = "macos"))]
type PollCount = std::ffi::c_ulong;
extern "C" {
    #[link_name = "poll"]
    fn system_poll(fds: *mut PollFd, count: PollCount, timeout: i32) -> i32;
}
impl PollObject {
    fn call(&self, method: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
        if !args.keywords.is_empty() {
            return Err("TypeError: poll methods take no keywords".into());
        }
        if method == "poll" {
            let millis = match args.pos.as_slice() {
                [] | [Value::None] => -1,
                [v] => {
                    let x = v.as_float()?;
                    if x.is_nan() {
                        return Err("ValueError: Invalid value NaN".into());
                    }
                    if !x.is_finite() || x.ceil() > i32::MAX as f64 || x.floor() < i32::MIN as f64 {
                        return Err("OverflowError: timeout exceeds C int".into());
                    }
                    if x < 0.0 {
                        -1
                    } else {
                        x.ceil() as i32
                    }
                }
                _ => return Err("TypeError: poll expects at most one timeout".into()),
            };
            let mut fds: Vec<_> = self
                .0
                .borrow()
                .iter()
                .map(|&(fd, events)| PollFd {
                    fd,
                    events: events as i16,
                    revents: 0,
                })
                .collect();
            let count = PollCount::try_from(fds.len())
                .map_err(|_| "OverflowError: too many poll descriptors")?;
            let start = std::time::Instant::now();
            let mut remaining = millis;
            loop {
                let rc = unsafe { system_poll(fds.as_mut_ptr(), count, remaining) };
                if rc >= 0 {
                    break;
                }
                let error = std::io::Error::last_os_error();
                if error.kind() != std::io::ErrorKind::Interrupted {
                    return Err(file_error(error).into());
                }
                if millis >= 0 {
                    let left = std::time::Duration::from_millis(millis as u64)
                        .saturating_sub(start.elapsed());
                    if left.is_zero() {
                        return Ok(Value::list(vec![]));
                    }
                    remaining = left.as_nanos().div_ceil(1_000_000) as i32;
                }
            }
            return Ok(Value::list(
                fds.into_iter()
                    .filter(|item| item.revents != 0)
                    .map(|item| {
                        Value::Tuple(vec![
                            Value::Int(item.fd.to_string()),
                            Value::Int((item.revents as u16).to_string()),
                        ])
                    })
                    .collect(),
            ));
        }
        let (value, mask) = match (method, args.pos.as_slice()) {
            ("register", [v]) => (v, 7),
            ("register" | "modify", [v, m]) => {
                let n = m.number().ok_or("TypeError: an integer is required")?;
                if n.starts_with('-') {
                    return Err("ValueError: value must be positive".into());
                }
                (
                    v,
                    n.parse::<u16>()
                        .map_err(|_| "OverflowError: event mask exceeds unsigned short")?,
                )
            }
            ("unregister", [v]) => (v, 0),
            _ => return Err(format!("TypeError: invalid arguments to poll.{method}").into()),
        };
        let fd = select_fd(value, state)?;
        let mut items = self.0.borrow_mut();
        if let Some(index) = items.iter().position(|(n, _)| *n == fd) {
            if method == "unregister" {
                items.remove(index);
            } else {
                items[index].1 = mask;
            }
        } else if method == "register" {
            items.push((fd, mask));
        } else if method == "modify" {
            return Err(file_error(std::io::Error::from_raw_os_error(2)).into());
        } else {
            return Err(format!("KeyError: {fd}").into());
        }
        Ok(Value::None)
    }
}

// Linux fd_set uses native longs, Darwin uses 32-bit words. Both expose
// FD_SETSIZE=1024 with the system headers used by the supported targets.
#[cfg(target_os = "macos")]
type FdWord = u32;
#[cfg(not(target_os = "macos"))]
type FdWord = std::ffi::c_ulong;
#[derive(Default, Clone)]
#[repr(C)]
struct SelectSet([FdWord; 1024 / FdWord::BITS as usize]);
#[repr(C)]
struct SelectTimeval {
    seconds: std::ffi::c_long,
    #[cfg(target_os = "macos")]
    micros: i32,
    #[cfg(not(target_os = "macos"))]
    micros: std::ffi::c_long,
}
extern "C" {
    #[link_name = "select"]
    fn system_select(
        n: i32,
        r: *mut SelectSet,
        w: *mut SelectSet,
        x: *mut SelectSet,
        timeout: *mut SelectTimeval,
    ) -> i32;
}
fn select_call(state: &State, args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() || !(3..=4).contains(&args.pos.len()) {
        return Err("TypeError: select expects three or four positional arguments".into());
    }
    let timeout = match args.pos.get(3) {
        None | Some(Value::None) => None,
        Some(v) => {
            let seconds = v.as_float()?;
            if seconds.is_nan() {
                return Err("ValueError: Invalid value NaN".into());
            }
            if !seconds.is_finite() || seconds.abs() > i64::MAX as f64 / 1e9 {
                return Err("OverflowError: timeout is too large".into());
            }
            if seconds < 0.0 {
                return Err("ValueError: timeout must be non-negative".into());
            }
            Some(std::time::Duration::from_secs_f64(seconds))
        }
    };
    let mut sets: [SelectSet; 3] = Default::default();
    let mut lists: [Vec<(usize, Value)>; 3] = Default::default();
    let mut highest = 0;
    for (i, seq) in args.pos.into_iter().take(3).enumerate() {
        for v in seq.checked_iter()? {
            let v = v?;
            if lists[i].len() == 1024 {
                return Err("ValueError: too many file descriptors in select()".into());
            }
            let fd = select_fd(&v, state)? as usize;
            if fd >= 1024 {
                return Err("ValueError: filedescriptor out of range in select()".into());
            }
            sets[i].0[fd / FdWord::BITS as usize] |= 1 << (fd % FdWord::BITS as usize);
            lists[i].push((fd, v));
            highest = highest.max(fd as i32 + 1);
        }
    }
    let start = std::time::Instant::now();
    let mut left = timeout;
    let ready = loop {
        let mut ready = sets.clone();
        let [r, w, x] = &mut ready;
        let mut tv = left.map(|v| {
            let micros = v.as_nanos().div_ceil(1000);
            SelectTimeval {
                seconds: (micros / 1_000_000) as _,
                micros: (micros % 1_000_000) as _,
            }
        });
        let rc = unsafe {
            system_select(
                highest,
                r,
                w,
                x,
                tv.as_mut().map_or(std::ptr::null_mut(), |t| t),
            )
        };
        if rc >= 0 {
            break ready;
        }
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::Interrupted {
            return Err(file_error(error).into());
        }
        left = timeout.map(|t| t.saturating_sub(start.elapsed()));
        if left.is_some_and(|t| t.is_zero()) {
            break Default::default();
        }
    };
    let result = IntoIterator::into_iter(lists)
        .zip(ready)
        .map(|(items, set)| {
            Value::list(
                items
                    .into_iter()
                    .filter_map(|(fd, v)| {
                        (set.0[fd / FdWord::BITS as usize] & (1 << (fd % FdWord::BITS as usize))
                            != 0)
                            .then_some(v)
                    })
                    .collect(),
            )
        })
        .collect();
    Ok(Value::Tuple(result))
}

// Only issue commands whose third C argument is an integer. Other fcntl
// operations require different platform-specific pointer layouts.
fn fcntl_integer(state: &State, args: CallArgs) -> Result<Value, PyError> {
    extern "C" {
        fn fcntl(fd: i32, command: i32, ...) -> i32;
    }
    if !args.keywords.is_empty() || !(2..=3).contains(&args.pos.len()) {
        return Err("TypeError: fcntl expects two or three positional arguments".into());
    }
    let mut values = args.pos.into_iter();
    let fd = select_fd(&values.next().unwrap(), state)?;
    let cmd = values.next().unwrap().process_int(state)?;
    if !FCNTL_INT_COMMANDS.contains(&cmd) {
        return Err("UnsupportedOperation: fcntl command requires unsupported argument ABI".into());
    }
    let arg = values
        .next()
        .unwrap_or(Value::Int("0".into()))
        .process_int(state)?;
    state.audit_event(
        "fcntl.fcntl",
        vec![
            Value::Int(fd.to_string()),
            Value::Int(cmd.to_string()),
            Value::Int(arg.to_string()),
        ],
    )?;
    loop {
        let result = unsafe { fcntl(fd, cmd, arg) };
        if result >= 0 {
            return Ok(Value::Int(result.to_string()));
        }
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::Interrupted {
            return Err(file_error(error).into());
        }
    }
}
