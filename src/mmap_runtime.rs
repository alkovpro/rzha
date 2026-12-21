mod linux_mmap {
    use super::*;
    use std::{
        ffi::c_void,
        fs::File,
        ops::Range,
        os::fd::{AsRawFd, FromRawFd},
        ptr::NonNull,
    };
    extern "C" {
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
        fn msync(addr: *mut c_void, len: usize, flags: i32) -> i32;
        fn fcntl(fd: i32, cmd: i32, ...) -> i32;
    }
    struct Mapping {
        ptr: Option<NonNull<u8>>,
        length: usize,
        pos: usize,
        prot: i32,
        file: Option<File>,
    }
    impl Mapping {
        fn ptr(&self) -> Result<*mut u8, String> {
            self.ptr
                .map(NonNull::as_ptr)
                .ok_or_else(|| "ValueError: mmap closed or invalid".into())
        }
        fn close(&mut self) {
            if let Some(addr) = self.ptr.take() {
                unsafe {
                    munmap(addr.as_ptr().cast(), self.length);
                }
            }
            self.file.take();
        }
    }
    impl Drop for Mapping {
        fn drop(&mut self) {
            self.close()
        }
    }
    impl NativeByteRegion for Mapping {
        fn len(&self) -> Result<usize, String> {
            self.ptr()?;
            Ok(self.length)
        }
        fn read(&self, range: Range<usize>) -> Result<Vec<u8>, String> {
            let ptr = self.ptr()?;
            if self.prot & 1 == 0 {
                return Err("TypeError: mmap is not readable".into());
            }
            if range.end > self.length || range.start > range.end {
                return Err("ValueError: read out of range".into());
            }
            Ok(range
                .map(|i| unsafe { ptr.add(i).read_volatile() })
                .collect())
        }
        fn write(&mut self, range: Range<usize>, data: &[u8]) -> Result<(), String> {
            let ptr = self.ptr()?;
            if self.prot & 2 == 0 {
                return Err("TypeError: mmap can't modify a readonly memory map.".into());
            }
            if range.end > self.length || range.start > range.end || range.len() != data.len() {
                return Err("IndexError: mmap slice assignment is wrong size".into());
            }
            for (i, &b) in range.zip(data) {
                unsafe { ptr.add(i).write_volatile(b) }
            }
            Ok(())
        }
    }
    fn offset(state: &State, v: &Value) -> Result<i64, PyError> {
        let n = if v.number().is_some() {
            v.clone()
        } else {
            v.integer_method("__index__", state)?
                .ok_or("TypeError: integer required")?
        };
        Ok(n.number()
            .unwrap()
            .parse()
            .map_err(|_| "OverflowError: integer out of range")?)
    }
    pub(super) fn call(state: &State, args: CallArgs) -> Result<Value, PyError> {
        let [Value::Instance(obj), Value::Str(op), rest @ ..] = args.pos.as_slice() else {
            return Err("TypeError: mmap instance required".into());
        };
        let os_err = || file_error(std::io::Error::last_os_error());
        if let ("init", [fd, sz, flags, prot, access, off]) = (op.as_ref(), rest) {
            let fd = fd.clone().process_int(state)?;
            let mut length = usize::try_from(offset(state, sz)?)
                .map_err(|_| "OverflowError: memory mapped length must be positive")?;
            let (mut flags, mut prot) = (
                flags.clone().process_int(state)?,
                prot.clone().process_int(state)?,
            );
            let access = access.clone().process_int(state)?;
            let off = offset(state, off)?;
            if off < 0 {
                return Err("OverflowError: memory mapped offset must be positive".into());
            }
            if access != 0 && (flags != 1 || prot != 3) {
                return Err("ValueError: mmap can't specify both access and flags, prot.".into());
            }
            match access {
                0 => {}
                1 => {
                    flags = 1;
                    prot = 1
                }
                2 => {
                    flags = 1;
                    prot = 3
                }
                3 => {
                    flags = 2;
                    prot = 3
                }
                _ => return Err("ValueError: mmap invalid access parameter.".into()),
            }
            let file = if fd == -1 {
                flags |= 32;
                None
            } else {
                // Keep a close-on-exec descriptor independent of the caller's descriptor.
                let duplicate = unsafe { fcntl(fd, 1030, 0) };
                if duplicate < 0 {
                    return Err(os_err().into());
                }
                let f = unsafe { File::from_raw_fd(duplicate) };
                let meta = f.metadata().map_err(|e| file_error(e))?;
                if meta.is_file() {
                    let available = meta
                        .len()
                        .checked_sub(off as u64)
                        .ok_or("ValueError: mmap offset is greater than file size")?;
                    if length == 0 {
                        length = usize::try_from(available)
                            .map_err(|_| "OverflowError: mapping too large")?;
                        if length == 0 {
                            return Err("ValueError: cannot mmap an empty file".into());
                        }
                    } else if length as u64 > available {
                        return Err("ValueError: mmap length is greater than file size".into());
                    }
                }
                Some(f)
            };
            let addr = unsafe {
                mmap(
                    std::ptr::null_mut(),
                    length,
                    prot,
                    flags,
                    file.as_ref().map_or(-1, AsRawFd::as_raw_fd),
                    off,
                )
            };
            if addr as isize == -1 {
                return Err(os_err().into());
            }
            let Some(ptr) = NonNull::new(addr.cast::<u8>()) else {
                unsafe { munmap(addr, length) };
                return Err("OSError: null mapping".into());
            };
            let region: Box<dyn NativeByteRegion> = Box::new(Mapping {
                ptr: Some(ptr),
                length,
                pos: 0,
                prot,
                file,
            });
            *obj.5.borrow_mut() = Some(Box::new(region));
            return Ok(Value::None);
        }
        // Convert user objects and copy any aliased buffer before borrowing the mapping.
        let n = match (op.as_ref(), rest) {
            ("get" | "set" | "seek" | "flush" | "write_byte", [v, ..]) => Some(offset(state, v)?),
            ("read", [v]) if !matches!(v, Value::None) => Some(offset(state, v)?),
            _ => None,
        };
        let second = match (op.as_ref(), rest) {
            ("seek" | "set" | "flush", [_, v]) if !matches!(v, Value::None) => {
                Some(offset(state, v)?)
            }
            _ => None,
        };
        let data = if let ("write", [v]) = (op.as_ref(), rest) {
            Some(v.clone().into_buffer()?)
        } else {
            None
        };
        let mut payload = obj.5.borrow_mut();
        let region = payload
            .as_deref_mut()
            .and_then(|v| v.downcast_mut::<Box<dyn NativeByteRegion>>())
            .ok_or("ValueError: uninitialized mmap")?;
        let m = (&mut **region as &mut dyn std::any::Any)
            .downcast_mut::<Mapping>()
            .ok_or("TypeError: expected mmap")?;
        if op.as_ref() == "close" {
            m.close();
            return Ok(Value::None);
        }
        if op.as_ref() == "closed" {
            return Ok(Value::Bool(m.ptr.is_none()));
        }
        let len = m.len()?;
        let int = |n: usize| Value::Int(n.to_string());
        match op.as_ref() {
            "len" => Ok(int(len)),
            "tell" => Ok(int(m.pos)),
            "size" => Ok(Value::Int(
                m.file
                    .as_ref()
                    .ok_or_else(|| file_error(std::io::Error::from_raw_os_error(9)))?
                    .metadata()
                    .map_err(file_error)?
                    .len()
                    .to_string(),
            )),
            "seek" => {
                let base = match second {
                    Some(0) => 0,
                    Some(1) => m.pos,
                    Some(2) => len,
                    _ => return Err("ValueError: unknown seek type".into()),
                };
                m.pos = base
                    .checked_add_signed(n.unwrap() as isize)
                    .filter(|p| *p <= len)
                    .ok_or("ValueError: seek out of range")?;
                Ok(Value::None)
            }
            "get" | "set" => {
                let i = n.unwrap();
                let i = if i < 0 {
                    len.checked_add_signed(i as isize)
                } else {
                    Some(i as usize)
                }
                .filter(|i| *i < len)
                .ok_or("IndexError: mmap index out of range")?;
                if op.as_ref() == "get" {
                    Ok(int(m.read(i..i + 1)?[0] as usize))
                } else {
                    let b = u8::try_from(second.ok_or("TypeError: integer required")?)
                        .map_err(|_| "ValueError: mmap item value must be in range(0, 256)")?;
                    m.write(i..i + 1, &[b])?;
                    Ok(Value::None)
                }
            }
            "read" | "read_byte" => {
                let wanted = if op.as_ref() == "read_byte" {
                    if m.pos == len {
                        return Err("ValueError: read byte out of range".into());
                    }
                    1
                } else {
                    n.and_then(|n| usize::try_from(n).ok()).unwrap_or(len)
                };
                let end = m.pos + wanted.min(len - m.pos);
                let data = m.read(m.pos..end)?;
                m.pos = end;
                Ok(if op.as_ref() == "read_byte" {
                    int(data[0] as usize)
                } else {
                    Value::Bytes(data)
                })
            }
            "write" | "write_byte" => {
                let data = if let Some(data) = data {
                    data
                } else {
                    vec![u8::try_from(n.unwrap())
                        .map_err(|_| "ValueError: byte must be in range(0, 256)")?]
                };
                if data.len() > len - m.pos {
                    return Err("ValueError: data out of range".into());
                }
                let end = m.pos + data.len();
                m.write(m.pos..end, &data)?;
                m.pos = end;
                Ok(if op.as_ref() == "write" {
                    int(data.len())
                } else {
                    Value::None
                })
            }
            "flush" => {
                let start = usize::try_from(n.unwrap())
                    .ok()
                    .filter(|i| *i <= len)
                    .ok_or("ValueError: flush values out of range")?;
                let count = second
                    .map_or(Some(len - start), |n| usize::try_from(n).ok())
                    .filter(|n| *n <= len - start)
                    .ok_or("ValueError: flush values out of range")?;
                if unsafe { msync(m.ptr()?.add(start).cast(), count, 4) } < 0 {
                    return Err(os_err().into());
                }
                Ok(Value::None)
            }
            _ => Err("TypeError: unsupported mmap operation".into()),
        }
    }
}
