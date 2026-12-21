mod native_blake2 {
    use super::{CallArgs, PyError, State, Value};
    use std::convert::TryFrom;

    // The public libb2 blake2{b,s}_state structs are packed and contain no
    // pointers. Copying the struct produces an independent streaming state.
    #[repr(C, packed)]
    #[derive(Clone)]
    struct Raw<W, const N: usize> {
        h: [W; 8],
        t: [W; 2],
        f: [W; 2],
        buffer: [u8; N],
        used: u32,
        output: u8,
        last_node: u8,
    }
    type B = Raw<u64, 256>;
    type S = Raw<u32, 128>;
    #[link(name = "b2", kind = "static")]
    extern "C" {
        fn blake2b_init_param(s: *mut B, p: *const u8) -> i32;
        fn blake2s_init_param(s: *mut S, p: *const u8) -> i32;
        fn blake2b_update(s: *mut B, p: *const u8, n: usize) -> i32;
        fn blake2s_update(s: *mut S, p: *const u8, n: usize) -> i32;
        fn blake2b_final(s: *mut B, p: *mut u8, n: usize) -> i32;
        fn blake2s_final(s: *mut S, p: *mut u8, n: usize) -> i32;
    }
    #[derive(Clone)]
    enum Hash {
        B(B),
        S(S),
    }
    fn checked(code: i32) -> Result<(), PyError> {
        if code == 0 {
            Ok(())
        } else {
            Err("ValueError: BLAKE2 operation failed".into())
        }
    }
    fn bytes(value: &Value) -> Result<std::borrow::Cow<'_, [u8]>, PyError> {
        match value {
            Value::ByteArray(v) => Ok(v.borrow().clone().into()),
            Value::Bytes(v) => Ok(v.as_slice().into()),
            _ => Err("TypeError: a bytes-like object is required".into()),
        }
    }
    fn integer(value: &Value, state: &State) -> Result<u64, PyError> {
        let indexed;
        let n = if let Some(n) = value.number() {
            n
        } else {
            indexed = value
                .integer_method("__index__", state)?
                .ok_or("TypeError: an integer is required")?;
            indexed
                .number()
                .ok_or("TypeError: __index__ must return an integer")?
        };
        n.parse()
            .map_err(|_| "OverflowError: value out of range".into())
    }
    impl Hash {
        fn size(&self) -> usize {
            match self {
                Self::B(s) => s.output as usize,
                Self::S(s) => s.output as usize,
            }
        }
        fn update(&mut self, b: &[u8]) -> Result<(), PyError> {
            checked(unsafe {
                match self {
                    Self::B(s) => blake2b_update(s, b.as_ptr(), b.len()),
                    Self::S(s) => blake2s_update(s, b.as_ptr(), b.len()),
                }
            })
        }
        fn digest(&self) -> Result<Vec<u8>, PyError> {
            let mut b = vec![0; self.size()];
            checked(unsafe {
                match &mut self.clone() {
                    Self::B(s) => blake2b_final(s, b.as_mut_ptr(), b.len()),
                    Self::S(s) => blake2s_final(s, b.as_mut_ptr(), b.len()),
                }
            })?;
            Ok(b)
        }
        fn init(state: &State, big: bool, params: &[Value]) -> Result<Self, PyError> {
            let [data, size, key, salt, person, fanout, depth, leaf, offset, node, inner, last] =
                params
            else {
                return Err("TypeError: invalid BLAKE2 parameters".into());
            };
            let max = if big { 64 } else { 32 };
            let limit = max / 4;
            let key = bytes(key)?;
            let salt = bytes(salt)?;
            let person = bytes(person)?;
            let size = size.clone().process_int(state)?;
            if size < 1 || size > max as i32 {
                return Err(
                    format!("ValueError: digest_size must be between 1 and {max} bytes").into(),
                );
            }
            if key.len() > max {
                return Err(format!("ValueError: maximum key length is {max} bytes").into());
            }
            if salt.len() > limit {
                return Err(format!("ValueError: maximum salt length is {limit} bytes").into());
            }
            if person.len() > limit {
                return Err(format!("ValueError: maximum person length is {limit} bytes").into());
            }
            let byte = |v: &Value, low: i32, high: i32, label: &str| -> Result<u8, PyError> {
                let n = v.clone().process_int(state)?;
                if n < low || n > high {
                    return Err(
                        format!("ValueError: {label} must be between {low} and {high}").into(),
                    );
                }
                Ok(n as u8)
            };
            let mut p = [0u8; 64];
            p[0] = size as u8;
            p[1] = key.len() as u8;
            p[2] = byte(fanout, 0, 255, "fanout")?;
            p[3] = byte(depth, 1, 255, "depth")?;
            let leaf = u32::try_from(integer(leaf, state)?)
                .map_err(|_| "OverflowError: leaf_size is too large")?;
            p[4..8].copy_from_slice(&leaf.to_le_bytes());
            let offset = integer(offset, state)?;
            if !big && offset >= 1 << 48 {
                return Err("OverflowError: node_offset is too large".into());
            }
            let end = if big { 16 } else { 14 };
            p[8..end].copy_from_slice(&offset.to_le_bytes()[..end - 8]);
            p[end] = byte(node, 0, 255, "node_depth")?;
            p[end + 1] = byte(inner, 0, max as i32, "inner_size")?;
            let start = max / 2;
            p[start..start + salt.len()].copy_from_slice(&salt);
            p[start + limit..start + limit + person.len()].copy_from_slice(&person);
            let mut hash = unsafe {
                if big {
                    let mut s: B = std::mem::zeroed();
                    checked(blake2b_init_param(&mut s, p.as_ptr()))?;
                    s.last_node = last.truth() as u8;
                    Self::B(s)
                } else {
                    let mut s: S = std::mem::zeroed();
                    checked(blake2s_init_param(&mut s, p.as_ptr()))?;
                    s.last_node = last.truth() as u8;
                    Self::S(s)
                }
            };
            if !key.is_empty() {
                let mut block = [0u8; 128];
                block[..key.len()].copy_from_slice(&key);
                hash.update(&block[..max * 2])?;
            }
            hash.update(&bytes(data)?)?;
            Ok(hash)
        }
    }
    pub(super) fn operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
        let [Value::Instance(obj), Value::Str(method), rest @ ..] = args.pos.as_slice() else {
            return Err("TypeError: expected a BLAKE2 hash".into());
        };
        if matches!(method.as_ref(), "blake2b" | "blake2s") {
            let h = Hash::init(state, method.as_ref() == "blake2b", rest)?;
            *obj.5.borrow_mut() = Some(Box::new(h));
            return Ok(Value::None);
        }
        let mut slot = obj.5.borrow_mut();
        let h = slot
            .as_deref_mut()
            .and_then(|s| s.downcast_mut::<Hash>())
            .ok_or("TypeError: uninitialized BLAKE2 hash")?;
        match method.as_ref() {
            "copy" => {
                let v = obj.0.clone().new_instance(state)?;
                let Value::Instance(other) = &v else {
                    unreachable!()
                };
                *other.5.borrow_mut() = Some(Box::new(h.clone()));
                Ok(v)
            }
            "update" => {
                h.update(&bytes(&rest[0])?)?;
                Ok(Value::None)
            }
            "digest_size" => Ok(Value::Int(h.size().to_string())),
            "digest" => Ok(Value::Bytes(h.digest()?)),
            "hexdigest" => Ok(Value::text(
                h.digest()?
                    .into_iter()
                    .map(|b| format!("{b:02x}"))
                    .collect(),
            )),
            _ => Err("TypeError: invalid BLAKE2 operation".into()),
        }
    }
}
