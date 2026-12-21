// MT19937 with the integer-array initialization and word order used by _random.
struct MtRandom {
    words: [u32; 624],
    index: usize,
}

impl MtRandom {
    fn seeded(keys: &[u32]) -> Self {
        let mut words = [0u32; 624];
        words[0] = 19650218;
        for i in 1..624 {
            let prev = words[i - 1];
            words[i] = (prev ^ (prev >> 30))
                .wrapping_mul(1812433253)
                .wrapping_add(i as u32);
        }
        let mut i = 1;
        let mut j = 0;
        for pass in 0..2 {
            let count = if pass == 0 { 624.max(keys.len()) } else { 623 };
            let factor = if pass == 0 { 1664525 } else { 1566083941 };
            for _ in 0..count {
                let prev = words[i - 1];
                let mixed = words[i] ^ (prev ^ (prev >> 30)).wrapping_mul(factor);
                words[i] = if pass == 0 {
                    let value = mixed.wrapping_add(keys[j]).wrapping_add(j as u32);
                    j = (j + 1) % keys.len();
                    value
                } else {
                    mixed.wrapping_sub(i as u32)
                };
                i += 1;
                if i == 624 {
                    words[0] = words[623];
                    i = 1;
                }
            }
        }
        words[0] = 1 << 31;
        Self { words, index: 624 }
    }

    fn next_word(&mut self) -> u32 {
        if self.index == 624 {
            for i in 0..624 {
                let joined =
                    (self.words[i] & 0x80000000) | (self.words[(i + 1) % 624] & 0x7fffffff);
                self.words[i] = self.words[(i + 397) % 624]
                    ^ (joined >> 1)
                    ^ if joined & 1 != 0 { 0x9908b0df } else { 0 };
            }
            self.index = 0;
        }
        let mut v = self.words[self.index];
        self.index += 1;
        v ^= v >> 11;
        v ^= (v << 7) & 0x9d2c5680;
        v ^= (v << 15) & 0xefc60000;
        v ^ (v >> 18)
    }

    fn from_seed(seed: &Value) -> Result<Self, PyError> {
        if matches!(seed, Value::None) {
            use std::io::Read;
            let mut bytes = [0u8; 624 * 4];
            std::fs::File::open("/dev/urandom")
                .and_then(|mut f| f.read_exact(&mut bytes))
                .map_err(|e| format!("OSError: {e}"))?;
            let keys: Vec<_> = bytes
                .chunks_exact(4)
                .map(|b| u32::from_ne_bytes(b.try_into().unwrap()))
                .collect();
            return Ok(Self::seeded(&keys));
        }
        let digits = seed
            .number()
            .ok_or("TypeError: native random seed must be an integer or None")?
            .trim_start_matches('-');
        let bytes = integer_to_octets(digits, digits.len().div_ceil(2), true, false)?;
        let len = bytes.iter().rposition(|&b| b != 0).map_or(1, |i| i + 1);
        let keys: Vec<_> = bytes[..len]
            .chunks(4)
            .map(|chunk| {
                let mut word = [0; 4];
                word[..chunk.len()].copy_from_slice(chunk);
                u32::from_le_bytes(word)
            })
            .collect();
        Ok(Self::seeded(&keys))
    }

    fn from_state(value: &Value) -> Result<Self, PyError> {
        let Value::Tuple(items) = value else {
            return Err("TypeError: state vector must be a tuple".into());
        };
        if items.len() != 625 {
            return Err("ValueError: state vector is the wrong size".into());
        }
        let mut words = [0; 624];
        for (word, item) in words.iter_mut().zip(items) {
            let n = item.number().ok_or("TypeError: an integer is required")?;
            if n.starts_with('-') {
                return Err("OverflowError: can't convert negative value to unsigned int".into());
            }
            *word = n
                .parse::<std::ffi::c_ulong>()
                .map_err(|_| "OverflowError: Python int too large to convert to C unsigned long")?
                as u32;
        }
        let index = items[624]
            .number()
            .ok_or("TypeError: an integer is required")?
            .parse::<usize>()
            .ok()
            .filter(|i| *i <= 624)
            .ok_or("ValueError: invalid state")?;
        Ok(Self { words, index })
    }
}

fn random_operation(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [Value::Instance(obj), Value::Str(op), rest @ ..] = args.pos.as_slice() else {
        return Err("TypeError: expected a Random instance".into());
    };
    let replacement = match (op.as_ref(), rest) {
        ("seed", [v]) => Some(MtRandom::from_seed(v)?),
        ("setstate", [v]) => Some(MtRandom::from_state(v)?),
        _ => None,
    };
    if let Some(generator) = replacement {
        *obj.5.borrow_mut() = Some(Box::new(generator));
        return Ok(Value::None);
    }
    // Perform conversions before borrowing the generator: __index__ may reenter it.
    let bits = if let ("bits", [v]) = (op.as_ref(), rest) {
        let k = bytesio_index(v, state)?;
        let k = i32::try_from(k)
            .map_err(|_| "OverflowError: Python int too large to convert to C int")?;
        Some(usize::try_from(k).map_err(|_| "ValueError: number of bits must be non-negative")?)
    } else {
        None
    };
    let mut slot = obj.5.borrow_mut();
    let rng = slot
        .as_deref_mut()
        .and_then(|v| v.downcast_mut::<MtRandom>())
        .ok_or("ValueError: uninitialized random generator")?;
    if let Some(bits) = bits {
        let mut data = Vec::new();
        data.try_reserve_exact(bits.div_ceil(32) * 4)
            .map_err(|_| "MemoryError: cannot allocate random bits")?;
        for offset in (0..bits).step_by(32) {
            let word = rng.next_word() >> (32 - (bits - offset).min(32));
            data.extend_from_slice(&word.to_le_bytes());
        }
        return Ok(Value::Int(integer_from_octets(&data, true, false)));
    }
    match op.as_ref() {
        "random" => {
            let hi = u64::from(rng.next_word() >> 5);
            let lo = u64::from(rng.next_word() >> 6);
            Ok(Value::Float(((hi << 26) | lo) as f64 / 9007199254740992.0))
        }
        "getstate" => {
            let mut items: Vec<_> = rng
                .words
                .iter()
                .map(|x| Value::Int(x.to_string()))
                .collect();
            items.push(Value::Int(rng.index.to_string()));
            Ok(Value::Tuple(items))
        }
        _ => Err("TypeError: unknown random operation".into()),
    }
}
