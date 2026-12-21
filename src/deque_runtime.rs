// End operations use a ring buffer. Iterators share the queue and remember the
// mutation counter so equal-length changes still invalidate a live iterator.
#[derive(Default)]
struct PyDeque {
    items: std::cell::RefCell<std::collections::VecDeque<Value>>,
    maxlen: Option<usize>,
    version: std::cell::Cell<usize>,
    formatting: std::cell::Cell<bool>,
}
impl PartialEq for PyDeque {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl PyDeque {
    fn construct(args: CallArgs) -> Result<Value, PyError> {
        let mut args = args
            .bind(
                &["iterable", "maxlen"],
                2,
                0,
                vec![Some(Value::Tuple(vec![])), Some(Value::None)],
                false,
                false,
            )?
            .into_iter();
        let source = args.next().unwrap();
        let maxlen = match args.next().unwrap() {
            Value::None => None,
            v => {
                let n = Self::integer(&v)?;
                if n < 0 {
                    return Err("ValueError: maxlen must be non-negative".into());
                }
                Some(n as usize)
            }
        };
        let queue = std::rc::Rc::new(Self {
            maxlen,
            ..Default::default()
        });
        queue.extend(source, false)?;
        Ok(Value::Deque(queue))
    }
    fn integer(v: &Value) -> Result<isize, String> {
        v.number()
            .ok_or("TypeError: integer required")?
            .parse()
            .map_err(|_| "OverflowError: integer exceeds index size".into())
    }
    fn changed(&self) {
        self.version.set(self.version.get().wrapping_add(1));
    }
    fn push(&self, value: Value, left: bool) {
        let mut items = self.items.borrow_mut();
        self.changed();
        if self.maxlen == Some(0) {
            return;
        }
        if self.maxlen == Some(items.len()) {
            if left {
                items.pop_back();
            } else {
                items.pop_front();
            }
        }
        if left {
            items.push_front(value);
        } else {
            items.push_back(value);
        }
    }
    fn extend(&self, source: Value, left: bool) -> Result<(), String> {
        let source = match source {
            Value::Deque(other) if std::ptr::eq(other.as_ref(), self) => {
                Value::Tuple(self.items.borrow().iter().cloned().collect())
            }
            v => v,
        };
        for value in source.checked_iter()? {
            let value = value?;
            if self.maxlen != Some(0) {
                self.push(value, left);
            }
        }
        Ok(())
    }
    fn iter(self: std::rc::Rc<Self>) -> FallibleIter {
        let version = self.version.get();
        let mut at = 0;
        Box::new(std::iter::from_fn(move || {
            if self.version.get() != version {
                return Some(Err("RuntimeError: deque mutated during iteration".into()));
            }
            let value = self.items.borrow().get(at)?.clone();
            at += 1;
            Some(Ok(value))
        }))
    }
    fn method_name(key: &str) -> Option<&'static str> {
        [
            "append",
            "appendleft",
            "extend",
            "extendleft",
            "pop",
            "popleft",
            "clear",
            "copy",
            "rotate",
            "reverse",
        ]
        .iter()
        .copied()
        .find(|name| *name == key)
    }
    fn call(&self, name: &str, args: Vec<Value>) -> Result<Value, String> {
        match (name, args.as_slice()) {
            ("append" | "appendleft", [v]) => self.push(v.clone(), name == "appendleft"),
            ("extend" | "extendleft", [src]) => self.extend(src.clone(), name == "extendleft")?,
            ("pop" | "popleft", []) => {
                let mut items = self.items.borrow_mut();
                let value = if name == "pop" {
                    items.pop_back()
                } else {
                    items.pop_front()
                };
                let value = value.ok_or("IndexError: pop from an empty deque")?;
                self.changed();
                return Ok(value);
            }
            ("clear", []) => {
                if !self.items.borrow().is_empty() {
                    self.items.borrow_mut().clear();
                    self.changed();
                }
            }
            ("copy", []) => {
                return Ok(Value::Deque(std::rc::Rc::new(Self {
                    maxlen: self.maxlen,
                    items: self.items.borrow().clone().into(),
                    ..Default::default()
                })))
            }
            ("rotate", [] | [_]) => {
                let amount = args.first().map(Self::integer).transpose()?.unwrap_or(1);
                let mut items = self.items.borrow_mut();
                let len = items.len();
                if len > 1 {
                    items.rotate_right(amount.rem_euclid(len as isize) as usize);
                    self.changed();
                }
            }
            ("reverse", []) => self.items.borrow_mut().make_contiguous().reverse(),
            _ if Self::method_name(name).is_some() => {
                return Err(format!("TypeError: invalid arguments to deque.{name}"))
            }
            _ => {
                return Err(format!(
                    "AttributeError: deque has no supported method {name}"
                ))
            }
        }
        Ok(Value::None)
    }
    fn same_items(&self, other: &Self) -> Result<bool, String> {
        if std::ptr::eq(self, other) {
            return Ok(true);
        }
        let a = self.items.borrow();
        let b = other.items.borrow();
        if a.len() != b.len() {
            return Ok(false);
        }
        thread_local! {
            static COMPARING: std::cell::RefCell<std::collections::HashSet<(*const PyDeque, *const PyDeque)>> = Default::default();
        }
        let pair = (self as *const _, other as *const _);
        if !COMPARING.with_borrow_mut(|pairs| pairs.insert(pair)) {
            return Err("RecursionError: maximum recursion depth exceeded in comparison".into());
        }
        let result = (|| {
            for (x, y) in a.iter().zip(b.iter()) {
                let same = match (x, y) {
                    (Value::Deque(left), Value::Deque(right)) => left.same_items(right)?,
                    _ => equal(x, y),
                };
                if !same {
                    return Ok(false);
                }
            }
            Ok(true)
        })();
        COMPARING.with_borrow_mut(|pairs| pairs.remove(&pair));
        result
    }
    fn display(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.formatting.replace(true) {
            return f.write_str("[...]");
        }
        let result = (|| {
            f.write_str("deque([")?;
            for (i, value) in self.items.borrow().iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                write_repr(f, value)?;
            }
            if let Some(n) = self.maxlen {
                write!(f, "], maxlen={n})")
            } else {
                f.write_str("])")
            }
        })();
        self.formatting.set(false);
        result
    }
}
