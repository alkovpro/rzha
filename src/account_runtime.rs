// POSIX account records point into the caller's lookup buffer. Convert every
// field while that buffer is alive; Python never owns a borrowed NSS pointer.
mod account_db {
    use super::{file_error, CallArgs, PyError, State, Value};
    use std::convert::TryInto;
    use std::ffi::{c_char, CStr, CString};

    #[repr(C)]
    struct Group {
        name: *const c_char,
        passwd: *const c_char,
        gid: u32,
        members: *const *const c_char,
    }
    #[repr(C)]
    struct Passwd {
        name: *const c_char,
        passwd: *const c_char,
        uid: u32,
        gid: u32,
        #[cfg(target_os = "macos")]
        change: std::ffi::c_long,
        #[cfg(target_os = "macos")]
        class: *const c_char,
        gecos: *const c_char,
        dir: *const c_char,
        shell: *const c_char,
        #[cfg(target_os = "macos")]
        expire: std::ffi::c_long,
    }
    extern "C" {
        fn getgrnam_r(
            name: *const c_char,
            record: *mut Group,
            buffer: *mut c_char,
            len: usize,
            result: *mut *mut Group,
        ) -> i32;
        fn getuid() -> u32;
        fn getpwuid_r(
            uid: u32,
            record: *mut Passwd,
            buffer: *mut c_char,
            len: usize,
            result: *mut *mut Passwd,
        ) -> i32;
        fn getpwnam_r(
            name: *const c_char,
            record: *mut Passwd,
            buffer: *mut c_char,
            len: usize,
            result: *mut *mut Passwd,
        ) -> i32;
    }
    unsafe fn field(s: *const c_char) -> Result<Value, PyError> {
        if s.is_null() {
            return Ok(Value::text(String::new()));
        }
        let text = CStr::from_ptr(s)
            .to_str()
            .map_err(|_| "UnsupportedOperation: non-UTF-8 account field")?;
        Ok(Value::text(text.into()))
    }
    type Lookup<K, T> = unsafe extern "C" fn(K, *mut T, *mut c_char, usize, *mut *mut T) -> i32;
    fn lookup<K: Copy, T, R>(
        key: K,
        function: Lookup<K, T>,
        convert: impl FnOnce(&T) -> Result<R, PyError>,
    ) -> Result<Option<R>, PyError> {
        let mut buffer = vec![0u8; 1024];
        loop {
            let mut record = std::mem::MaybeUninit::<T>::uninit();
            let mut result = std::ptr::null_mut();
            let status = unsafe {
                function(
                    key,
                    record.as_mut_ptr(),
                    buffer.as_mut_ptr().cast(),
                    buffer.len(),
                    &mut result,
                )
            };
            // ERANGE is 34 on both supported targets.
            if status == 34 {
                let len = buffer.len();
                buffer
                    .try_reserve_exact(len)
                    .map_err(|_| "MemoryError: account lookup buffer")?;
                buffer.resize(len * 2, 0);
                continue;
            }
            if status != 0 {
                return Err(file_error(std::io::Error::from_raw_os_error(status)).into());
            }
            if result.is_null() {
                return Ok(None);
            }
            return convert(unsafe { &*result }).map(Some);
        }
    }
    pub(super) fn home_dir(user: Option<&[u8]>) -> Result<Option<Vec<u8>>, PyError> {
        let dir = |p: &Passwd| {
            Ok(if p.dir.is_null() {
                vec![]
            } else {
                unsafe { CStr::from_ptr(p.dir) }.to_bytes().to_vec()
            })
        };
        match user {
            Some(bytes) => {
                let name = CString::new(bytes).map_err(|_| "ValueError: embedded null byte")?;
                lookup(name.as_ptr(), getpwnam_r, dir)
            }
            None => lookup(unsafe { getuid() }, getpwuid_r, dir),
        }
    }
    fn passwd_record(p: &Passwd) -> Result<Value, PyError> {
        unsafe {
            Ok(Value::Record(
                "pwd.struct_passwd",
                vec![
                    field(p.name)?,
                    field(p.passwd)?,
                    Value::Int(p.uid.to_string()),
                    Value::Int(p.gid.to_string()),
                    field(p.gecos)?,
                    field(p.dir)?,
                    field(p.shell)?,
                ],
            ))
        }
    }
    pub(super) fn call(op: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
        if op == "@posix.getuid" {
            args.bind(&[], 0, 0, vec![], false, false)?;
            return Ok(Value::Int(unsafe { getuid() }.to_string()));
        }
        let [value]: [Value; 1] = args
            .pos
            .try_into()
            .map_err(|_| "TypeError: account lookup expects one name")?;
        if !args.keywords.is_empty() {
            return Err("TypeError: account lookup takes no keywords".into());
        }
        if op == "@pwd.getpwuid" {
            let converted;
            let digits = if let Some(n) = value.number() {
                n
            } else {
                converted = value.integer_method("__index__", state)?.ok_or_else(|| {
                    format!(
                        "TypeError: uid should be integer, not {}",
                        value.type_name()
                    )
                })?;
                converted.number().unwrap()
            };
            let uid = if digits == "-1" {
                u32::MAX
            } else {
                digits
                    .parse::<u32>()
                    .map_err(|_| "KeyError: getpwuid(): uid not found")?
            };
            return lookup(uid, getpwuid_r, passwd_record)?.ok_or_else(|| {
                format!("KeyError: getpwuid(): uid not found: {}", uid as i32).into()
            });
        }
        let Value::Str(name) = value else {
            return Err("TypeError: account name must be a string".into());
        };
        let name = CString::new(name.as_bytes()).map_err(|_| "ValueError: embedded null byte")?;
        let missing = || {
            format!(
                "KeyError: {}(): name not found: '{}'",
                op.rsplit('.').next().unwrap(),
                name.to_string_lossy()
            )
            .into()
        };
        if op == "@grp.getgrnam" {
            return lookup(name.as_ptr(), getgrnam_r, |g| unsafe {
                let mut members = Vec::new();
                let mut entry = g.members;
                while !entry.is_null() && !(*entry).is_null() {
                    members.push(field(*entry)?);
                    entry = entry.add(1);
                }
                Ok(Value::Record(
                    "grp.struct_group",
                    vec![
                        field(g.name)?,
                        field(g.passwd)?,
                        Value::Int(g.gid.to_string()),
                        Value::list(members),
                    ],
                ))
            })?
            .ok_or_else(missing);
        }
        lookup(name.as_ptr(), getpwnam_r, passwd_record)?.ok_or_else(missing)
    }
}
