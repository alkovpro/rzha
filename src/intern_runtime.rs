// Source constants live with the generated program. The interning table keeps
// only weak references to dynamically interned strings.
#[derive(Default)]
struct StringPool {
    literals: std::collections::HashMap<(&'static str, &'static str), std::rc::Rc<str>>,
    interned: std::collections::HashMap<String, std::rc::Weak<str>>,
    symbols: std::collections::HashMap<&'static str, std::rc::Rc<str>>,
    sweep_at: usize,
}
impl StringPool {
    fn intern(&mut self, text: std::rc::Rc<str>) -> std::rc::Rc<str> {
        if let Some(existing) = self
            .interned
            .get(text.as_ref())
            .and_then(std::rc::Weak::upgrade)
        {
            return existing;
        }
        if self.interned.len() >= self.sweep_at {
            self.interned.retain(|_, entry| entry.strong_count() != 0);
            self.sweep_at = self.interned.len().saturating_mul(2).max(64);
        }
        self.interned
            .insert(text.to_string(), std::rc::Rc::downgrade(&text));
        text
    }
}
thread_local! {
    static STRING_POOL: std::cell::RefCell<StringPool> = Default::default();
    static SMALL_STRINGS: Vec<std::rc::Rc<str>> = std::iter::once(std::rc::Rc::from(""))
        .chain((0..=255u8).map(|v| std::rc::Rc::from(char::from(v).to_string()))).collect();
}
impl Value {
    fn small_string(s: &str) -> Option<std::rc::Rc<str>> {
        if s.len() > 2 {
            return None;
        }
        let mut chars = s.chars();
        let index = match chars.next() {
            None => 0,
            Some(c) if u32::from(c) <= 255 && chars.next().is_none() => c as usize + 1,
            _ => return None,
        };
        Some(SMALL_STRINGS.with(|pool| pool[index].clone()))
    }
    fn text(s: String) -> Self {
        Self::Str(Self::small_string(&s).unwrap_or_else(|| s.into()))
    }
    fn intern_symbol(s: &'static str) {
        STRING_POOL.with_borrow_mut(|pool| {
            if !pool.symbols.contains_key(s) {
                let text = pool.intern(Self::small_string(s).unwrap_or_else(|| s.into()));
                pool.symbols.insert(s, text);
            }
        });
    }
    fn intern_string(self) -> Result<Self, String> {
        let Self::Str(text) = self else {
            return Err("TypeError: intern requires a string".into());
        };
        Ok(Self::Str(
            STRING_POOL.with_borrow_mut(|pool| pool.intern(text)),
        ))
    }
    fn literal(module: &'static str, s: &'static str) -> Self {
        STRING_POOL.with_borrow_mut(|pool| {
            if let Some(text) = pool.literals.get(&(module, s)) {
                return Self::Str(text.clone());
            }
            let mut text = Self::small_string(s).unwrap_or_else(|| s.into());
            if s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                text = pool.intern(text);
            }
            pool.literals.insert((module, s), text.clone());
            Self::Str(text)
        })
    }
}
fn intern_call(args: CallArgs) -> Result<Value, PyError> {
    let [value]: [Value; 1] = args
        .pos
        .try_into()
        .map_err(|_| "TypeError: intern requires exactly one argument")?;
    if !args.keywords.is_empty() {
        return Err("TypeError: intern takes no keyword arguments".into());
    }
    Ok(value.intern_string()?)
}
