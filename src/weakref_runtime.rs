// Targets hold only weak back-edges to their references. Dropping the target
// invalidates every reference before callbacks enter compiled Python code.
#[derive(Default)]
struct WeakLinks(std::cell::RefCell<Vec<std::rc::Weak<WeakReference>>>);
impl PartialEq for WeakLinks {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl WeakLinks {
    fn references(&self) -> Vec<std::rc::Rc<WeakReference>> {
        let mut refs = Vec::new();
        self.0.borrow_mut().retain(|w| {
            if let Some(r) = w.upgrade() {
                refs.push(r);
                true
            } else {
                false
            }
        });
        refs
    }
}
impl Drop for WeakLinks {
    fn drop(&mut self) {
        for r in self
            .0
            .get_mut()
            .iter()
            .rev()
            .filter_map(std::rc::Weak::upgrade)
        {
            let callback = r.callback.borrow_mut().take();
            if let (Some(cb), Some(state)) = (callback, r.state.upgrade()) {
                state.pending_weak_callbacks.set(true);
                state
                    .weak_callbacks
                    .borrow_mut()
                    .push((cb, Value::WeakRef(r)));
            }
        }
    }
}
enum WeakTarget {
    Instance(std::rc::Weak<InstanceData>),
    Nested(std::rc::Weak<NestedFunction>),
}
impl WeakTarget {
    fn upgrade(&self) -> Option<Value> {
        match self {
            Self::Instance(w) => w.upgrade().map(Value::Instance),
            Self::Nested(w) => w.upgrade().map(Value::Nested),
        }
    }
}
struct WeakReference {
    target: WeakTarget,
    hashed: std::cell::Cell<bool>,
    callback: std::cell::RefCell<Option<Value>>,
    state: std::rc::Weak<StateData>,
}
impl PartialEq for WeakReference {
    fn eq(&self, r: &Self) -> bool {
        std::ptr::eq(self, r)
            || matches!((self.target.upgrade(),r.target.upgrade()),(Some(a),Some(b)) if equal(&a,&b))
    }
}
impl WeakReference {
    fn create(state: &State, args: CallArgs) -> Result<Value, PyError> {
        if !(1..=2).contains(&args.pos.len()) || !args.keywords.is_empty() {
            return Err("TypeError: ref expects a target and optional callback".into());
        }
        let value = &args.pos[0];
        let (target, links) = match value {
            Value::Instance(e) if e.0.class_member("__weakref__").is_some() => {
                (WeakTarget::Instance(std::rc::Rc::downgrade(e)), &e.3)
            }
            Value::Nested(f) => (WeakTarget::Nested(std::rc::Rc::downgrade(f)), &f.weak_links),
            _ => {
                return Err(format!(
                    "TypeError: cannot create weak reference to '{}' object",
                    value.type_name()
                )
                .into())
            }
        };
        let callback = args
            .pos
            .get(1)
            .filter(|v| !matches!(v, Value::None))
            .cloned();
        let existing = links.references();
        if callback.is_none() {
            if let Some(r) = existing.into_iter().find(|r| r.callback.borrow().is_none()) {
                return Ok(Value::WeakRef(r));
            }
        }
        let reference = std::rc::Rc::new(Self {
            target,
            hashed: Default::default(),
            callback: std::cell::RefCell::new(callback),
            state: std::rc::Rc::downgrade(&state.0),
        });
        links
            .0
            .borrow_mut()
            .push(std::rc::Rc::downgrade(&reference));
        Ok(Value::WeakRef(reference))
    }
    fn is_hashable(&self) -> bool {
        if !self.hashed.get()
            && self
                .target
                .upgrade()
                .is_some_and(|target| target.hashable())
        {
            self.hashed.set(true);
        }
        self.hashed.get()
    }
    fn display(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.target.upgrade() {
            Some(obj) => write!(
                f,
                "<weakref at {:p}; to '{}' at {:p}>",
                self,
                obj.type_name(),
                match &self.target {
                    WeakTarget::Instance(w) => w.as_ptr().cast::<()>(),
                    WeakTarget::Nested(w) => w.as_ptr().cast::<()>(),
                }
            ),
            None => write!(f, "<weakref at {:p}; dead>", self),
        }
    }
}
impl State {
    fn drain_weak_callbacks(&self) {
        while self.pending_weak_callbacks.replace(false) {
            let pending = std::mem::take(&mut *self.weak_callbacks.borrow_mut());
            for (cb, reference) in pending {
                if let Err(err) = cb.user_call(self, vec![reference]) {
                    eprintln!("Exception ignored in weakref callback: {err}");
                }
            }
        }
    }
}
fn weakref_operation(slot: &str, args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() {
        return Err("TypeError: expected positional arguments".into());
    }
    if slot == "@weakref._remove_dead_weakref" {
        let [Value::Mapping("dict", dict), key] = args.pos.as_slice() else {
            return Err("TypeError: expected a dictionary and key".into());
        };
        let mut entries = dict.borrow_mut();
        if let Some(i) = entries.iter().position(|(k, _)| equal(k, key)) {
            match &entries[i].1 {
                Value::WeakRef(r) if r.target.upgrade().is_none() => {
                    entries.remove(i);
                }
                Value::WeakRef(_) => (),
                _ => return Err("TypeError: not a weakref".into()),
            }
        }
        return Ok(Value::None);
    }
    let [value] = args.pos.as_slice() else {
        return Err("TypeError: expected one argument".into());
    };
    let mut refs = match value {
        Value::Instance(e) => e.3.references(),
        Value::Nested(f) => f.weak_links.references(),
        _ => Vec::new(),
    };
    if slot == "@weakref.getweakrefcount" {
        Ok(Value::Int(refs.len().to_string()))
    } else {
        // CPython lists the cached callback-free reference first, then newest first.
        refs.reverse();
        refs.sort_by_key(|r| r.callback.borrow().is_some());
        Ok(Value::list(refs.into_iter().map(Value::WeakRef).collect()))
    }
}
