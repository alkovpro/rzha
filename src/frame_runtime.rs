// Source frames retain Python-visible locations and locals for introspection and callbacks.
#[derive(Clone, Copy, PartialEq)]
struct SourceCode {
    first_line: usize,
    flags: u32,
    freevars: &'static [&'static str],
    filename: &'static str,
    name: &'static str,
    slot: &'static str,
}
enum FrameBinding {
    Shared(ClosureCell),
    Value(Value),
    OwnFrame(std::rc::Weak<PythonFrame>),
}
impl FrameBinding {
    fn value(&self) -> Option<Value> {
        match self {
            Self::Shared(cell) => cell.borrow().clone(),
            Self::Value(v) => Some(v.clone()),
            Self::OwnFrame(f) => f.upgrade().map(Value::Frame),
        }
    }
}
#[derive(Default)]
struct FrameLocals {
    slots: std::cell::RefCell<std::collections::BTreeMap<String, FrameBinding>>,
    names: std::cell::RefCell<Vec<String>>,
}
impl FrameLocals {
    fn insert(self: &std::rc::Rc<Self>, name: String, value: Value) {
        let binding = match value {
            Value::Frame(f)
                if f.locals
                    .as_ref()
                    .is_some_and(|slots| std::rc::Rc::ptr_eq(self, slots)) =>
            {
                FrameBinding::OwnFrame(std::rc::Rc::downgrade(&f))
            }
            other => FrameBinding::Value(other),
        };
        let mut slots = self.slots.borrow_mut();
        if !name.starts_with('@')
            && !slots.contains_key(&name)
            && !self.names.borrow().contains(&name)
        {
            self.names.borrow_mut().push(name.clone());
        }
        slots.insert(name, binding);
    }
    fn get(&self, name: &str) -> Option<Value> {
        self.slots.borrow().get(name).and_then(FrameBinding::value)
    }
    fn remove(&self, name: &str) -> Option<Value> {
        self.slots.borrow_mut().remove(name).and_then(|v| v.value())
    }
}
struct PythonFrame {
    code: SourceCode,
    module: &'static str,
    tracer: std::cell::RefCell<Option<Value>>,
    trace_lines: std::cell::Cell<bool>,
    last_error: std::cell::RefCell<std::rc::Weak<TraceNode>>,
    line: std::cell::Cell<usize>,
    position: std::cell::Cell<Option<[usize; 4]>>,
    caller: std::cell::RefCell<Option<std::rc::Rc<Self>>>,
    locals: Option<std::rc::Rc<FrameLocals>>,
    exposed: std::cell::OnceCell<Value>,
}
impl PartialEq for PythonFrame {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
thread_local! { static PY_FRAMES: std::cell::RefCell<Vec<std::rc::Rc<PythonFrame>>> = const { std::cell::RefCell::new(Vec::new()) }; }
// Snapshot the executing source lines before Rust unwinds. An except block
// sees the portion starting at its own frame and bare re-raise reuses the tail.
struct TraceNode {
    frame: std::rc::Rc<PythonFrame>,
    line: usize,
    next: Option<std::rc::Rc<TraceNode>>,
}
impl PartialEq for TraceNode {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
type ErrorTrace = Option<std::rc::Rc<TraceNode>>;
fn capture_trace(mut tail: ErrorTrace) -> ErrorTrace {
    if EXEC_FRAMES {
        PY_FRAMES.with_borrow(|stack| {
            for f in stack.iter().rev() {
                tail = Some(std::rc::Rc::new(TraceNode {
                    frame: f.clone(),
                    line: f.line.get(),
                    next: tail.take(),
                }));
            }
        });
    }
    tail
}
fn caught_trace(head: &ErrorTrace) -> ErrorTrace {
    PY_FRAMES.with_borrow(|stack| {
        let mut node = head.clone();
        if let Some(frame) = stack.last() {
            while let Some(n) = &node {
                if std::rc::Rc::ptr_eq(frame, &n.frame) {
                    break;
                }
                node = n.next.clone();
            }
        }
        node
    })
}
struct ActiveFrame(bool);
impl PythonFrame {
    fn new(
        module: &'static str,
        filename: &'static str,
        name: &'static str,
        slot: &'static str,
        locals: Option<&Locals>,
    ) -> std::rc::Rc<Self> {
        let code = compiled_code(slot).unwrap_or(SourceCode {
            filename,
            name,
            slot,
            first_line: 1,
            flags: 0,
            freevars: &[],
        });
        Self::from_code(module, code, locals)
    }
    fn from_code(
        module: &'static str,
        code: SourceCode,
        locals: Option<&Locals>,
    ) -> std::rc::Rc<Self> {
        std::rc::Rc::new(Self {
            code,
            module,
            tracer: Default::default(),
            trace_lines: true.into(),
            last_error: Default::default(),
            line: code.first_line.into(),
            position: Default::default(),
            caller: Default::default(),
            locals: match locals {
                Some(Locals::Tracked(slots)) => Some(slots.clone()),
                _ => None,
            },
            exposed: Default::default(),
        })
    }
    fn enter(self: &std::rc::Rc<Self>, generator: bool) -> ActiveFrame {
        PY_FRAMES.with_borrow_mut(|stack| {
            *self.caller.borrow_mut() = stack.last().cloned();
            stack.push(self.clone());
        });
        ActiveFrame(generator)
    }
    fn swap_position(
        line: usize,
        position: Option<[usize; 4]>,
    ) -> Option<(usize, Option<[usize; 4]>)> {
        PY_FRAMES.with_borrow(|stack| {
            stack
                .last()
                .map(|f| (f.line.replace(line), f.position.replace(position)))
        })
    }
    fn at(line: usize) {
        PY_FRAMES.with_borrow(|stack| {
            if let Some(f) = stack.last() {
                f.line.set(line);
            }
        });
    }
    fn clear(&self) -> Result<Value, PyError> {
        if PY_FRAMES.with_borrow(|stack| stack.iter().any(|f| std::ptr::eq(f.as_ref(), self))) {
            return Err("RuntimeError: cannot clear an executing frame".into());
        }
        self.tracer.borrow_mut().take();
        if let Some(locals) = &self.locals {
            locals.slots.borrow_mut().clear();
            if let Some(Value::Mapping(_, map)) = self.exposed.get() {
                map.borrow_mut()
                    .retain(|(k, _)| !locals.names.borrow().iter().any(|n| k.named(n)));
            }
            locals.names.borrow_mut().clear();
        }
        Ok(Value::None)
    }
    fn local_dict(&self, state: &State) -> Value {
        let Some(locals) = &self.locals else {
            return state.frame_globals(self.module);
        };
        let dict = self.exposed.get_or_init(|| Value::dictionary(Vec::new()));
        let Value::Mapping(_, m) = dict else {
            unreachable!()
        };
        let mut rows = m.borrow_mut();
        for key in locals.names.borrow().iter() {
            if let Some(v) = locals.get(key) {
                Value::map_put(&mut rows, Value::text(key.clone()), v);
            } else {
                rows.retain(|(k, _)| !k.named(key));
            }
        }
        dict.clone()
    }
}
impl Drop for ActiveFrame {
    fn drop(&mut self) {
        PY_FRAMES.with_borrow_mut(|stack| {
            let frame = stack.pop().expect("active source frame");
            if self.0 {
                frame.caller.borrow_mut().take();
            }
        });
    }
}
fn get_frame(depth: Value) -> Result<Value, String> {
    let depth = depth
        .number()
        .ok_or("TypeError: frame depth requires an integer")?
        .parse::<i32>()
        .map_err(|_| "OverflowError: frame depth exceeds C int")?
        .max(0) as usize;
    PY_FRAMES.with_borrow(|stack| {
        stack
            .iter()
            .rev()
            .nth(depth)
            .cloned()
            .map(Value::Frame)
            .ok_or_else(|| "ValueError: call stack is not deep enough".into())
    })
}
