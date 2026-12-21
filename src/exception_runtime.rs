#[derive(PartialEq)]
struct ExceptionData {
    class: Value,
    attributes: std::cell::OnceCell<Value>,
    args: Vec<Value>,
    trace: std::cell::RefCell<ErrorTrace>,
    exit_code: std::cell::RefCell<Option<Value>>,
    cause: std::cell::RefCell<Option<Value>>,
    context: std::cell::RefCell<Option<Value>>,
    suppress_context: std::cell::Cell<bool>,
}
impl Value {
    fn exception_with_trace(class: Self, args: Vec<Self>, trace: ErrorTrace) -> Self {
        let exit_code = if class.subclass(&Self::BuiltinType("SystemExit")) == Ok(true) {
            Some(match args.as_slice() {
                [] => Self::None,
                [value] => value.clone(),
                _ => Self::Tuple(args.clone()),
            })
        } else {
            None
        };
        Self::Exception(std::rc::Rc::new(ExceptionData {
            class,
            attributes: Default::default(),
            args,
            trace: trace.into(),
            exit_code: exit_code.into(),
            cause: Default::default(),
            context: Default::default(),
            suppress_context: Default::default(),
        }))
    }
}
// Preserve Python exceptions across native function calls. Leaf operations can
// still return a diagnostic when no structured Python value is available.
#[derive(Clone)]
enum PyError {
    Raised(Value, ErrorTrace),
    Native(String, ErrorTrace),
}
impl From<String> for PyError {
    fn from(message: String) -> Self {
        Self::Native(message, capture_trace(None))
    }
}
impl From<&str> for PyError {
    fn from(message: &str) -> Self {
        Self::Native(message.into(), capture_trace(None))
    }
}
impl PyError {
    fn raised(value: Value) -> Self {
        let tail = match &value {
            Value::Exception(e) => e.trace.borrow().clone(),
            _ => None,
        };
        Self::Raised(value, capture_trace(tail))
    }
    fn exit_status(&self, state: &State) -> i32 {
        if let Self::Raised(Value::Exception(exc), _) = self {
            if let Some(code) = exc.exit_code.borrow().clone() {
                if matches!(code, Value::None) {
                    return 0;
                }
                if let Value::Int(_) | Value::Bool(_) = &code {
                    return code.number().unwrap().parse::<i64>().unwrap_or(-1) as i32;
                }
                if let Ok(text) = code.python_str(state) {
                    eprintln!("{text}");
                }
                return 1;
            }
        }
        if let Self::Raised(value, _) = self {
            if let Some(Value::Str(module)) = value.runtime_type().class_member("__module__") {
                if !matches!(module.as_ref(), "__main__" | "builtins") {
                    eprintln!("{module}.{self}");
                    return 1;
                }
            }
        }
        eprintln!("{self}");
        1
    }
    fn attach_trace(&self) {
        if let Self::Raised(Value::Exception(e), head) = self {
            if head.is_some() {
                *e.trace.borrow_mut() = caught_trace(head);
            }
        }
    }
    fn kind(&self) -> &str {
        match self {
            Self::Raised(value, _) => value.type_name(),
            Self::Native(s, _) => s.split(':').next().unwrap_or(s),
        }
    }
    fn matches_class(&self, state: &State, slot: &str) -> Result<bool, PyError> {
        let class = state
            .get(slot)
            .ok_or("NameError: exception class is unbound")?;
        match self {
            Self::Raised(value, _) => Ok(value.runtime_type().subclass(&class)?),
            Self::Native(..) => Ok(false),
        }
    }
    fn matches_kind(&self, kind: &'static str) -> bool {
        match self {
            Self::Raised(value, _) => value
                .runtime_type()
                .subclass(&Value::BuiltinType(kind))
                .unwrap_or(false),
            Self::Native(..) => {
                self.kind() == kind
                    || (matches!(kind, "Exception" | "BaseException")
                        && matches!(
                            self.kind(),
                            "KeyError"
                                | "LookupError"
                                | "IndexError"
                                | "TypeError"
                                | "ValueError"
                                | "OSError"
                                | "FileNotFoundError"
                                | "PermissionError"
                                | "IsADirectoryError"
                                | "InterruptedError"
                                | "ChildProcessError"
                                | "AttributeError"
                                | "NameError"
                                | "UnboundLocalError"
                                | "ZeroDivisionError"
                                | "AssertionError"
                                | "UnicodeDecodeError"
                                | "StopAsyncIteration"
                                | "StopIteration"
                                | "EOFError"
                                | "ModuleNotFoundError"
                                | "ImportError"
                                | "OverflowError"
                                | "RuntimeError"
                        ))
                    || (kind == "OSError"
                        && matches!(
                            self.kind(),
                            "FileNotFoundError"
                                | "PermissionError"
                                | "IsADirectoryError"
                                | "InterruptedError"
                                | "ChildProcessError"
                        ))
                    || (matches!(kind, "UnicodeError" | "ValueError")
                        && self.kind() == "UnicodeDecodeError")
                    || (kind == "ArithmeticError"
                        && matches!(self.kind(), "OverflowError" | "ZeroDivisionError"))
                    || (kind == "ImportError" && self.kind() == "ModuleNotFoundError")
                    || (kind == "LookupError" && matches!(self.kind(), "IndexError" | "KeyError"))
            }
        }
    }
    fn into_value(self) -> Result<Value, Self> {
        match self {
            Self::Raised(value, _) => Ok(value),
            Self::Native(s, head) => {
                let (kind, msg) = s.split_once(": ").unwrap_or((&s, ""));
                let Some(&name) = [
                    "ValueError",
                    "TypeError",
                    "IndexError",
                    "AttributeError",
                    "LookupError",
                    "KeyError",
                    "NameError",
                    "UnboundLocalError",
                    "AssertionError",
                    "RuntimeError",
                    "OverflowError",
                    "ZeroDivisionError",
                    "EOFError",
                    "ModuleNotFoundError",
                    "ImportError",
                    "OSError",
                    "ChildProcessError",
                    "StopIteration",
                ]
                .iter()
                .find(|n| **n == kind) else {
                    return Err(Self::Native(s, head));
                };
                let args = if msg.is_empty() {
                    vec![]
                } else {
                    vec![Value::text(msg.into())]
                };
                Ok(Value::exception_with_trace(
                    Value::BuiltinType(name),
                    args,
                    caught_trace(&head),
                ))
            }
        }
    }
}
impl std::fmt::Display for PyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Raised(v, _) => write!(f, "{}: {}", v.type_name(), v),
            Self::Native(s, _) => f.write_str(s),
        }
    }
}

// Ordinary functions own their slots directly. Only programs that expose
// frames need retained locals and the insertion order visible to f_locals.
enum Locals {
    Plain(std::cell::RefCell<std::collections::BTreeMap<String, FrameBinding>>),
    Tracked(std::rc::Rc<FrameLocals>),
}
impl Default for Locals {
    fn default() -> Self {
        if EXEC_FRAMES {
            Self::Tracked(Default::default())
        } else {
            Self::Plain(Default::default())
        }
    }
}
impl Locals {
    fn slots(&self) -> &std::cell::RefCell<std::collections::BTreeMap<String, FrameBinding>> {
        match self {
            Self::Plain(slots) => slots,
            Self::Tracked(frame) => &frame.slots,
        }
    }
    fn bind_cell(&self, name: &str, cell: ClosureCell) {
        if let Self::Tracked(frame) = self {
            if !frame.names.borrow().iter().any(|n| n == name) {
                frame.names.borrow_mut().push(name.into());
            }
        }
        self.slots()
            .borrow_mut()
            .insert(name.into(), FrameBinding::Shared(cell));
    }
    fn capture(&self, name: &str) -> ClosureCell {
        if let Some(FrameBinding::Shared(cell)) = self.slots().borrow().get(name) {
            return cell.clone();
        }
        let cell = std::rc::Rc::new(std::cell::RefCell::new(self.get(name)));
        self.bind_cell(name, cell.clone());
        cell
    }
    fn get(&self, name: &str) -> Option<Value> {
        self.slots()
            .borrow()
            .get(name)
            .and_then(FrameBinding::value)
    }
    fn insert(&self, name: String, v: Value) {
        if let Some(FrameBinding::Shared(cell)) = self.slots().borrow().get(&name) {
            *cell.borrow_mut() = Some(v);
            return;
        }
        match self {
            Self::Plain(slots) => {
                slots.borrow_mut().insert(name, FrameBinding::Value(v));
            }
            Self::Tracked(slots) => slots.insert(name, v),
        }
    }
    fn remove(&self, name: &str) -> Option<Value> {
        if let Some(FrameBinding::Shared(cell)) = self.slots().borrow().get(name) {
            return cell.borrow_mut().take();
        }
        self.slots()
            .borrow_mut()
            .remove(name)
            .and_then(|v| v.value())
    }
    fn catch<'a>(&'a self, name: &'static str, value: Value) -> CaughtLocal<'a> {
        self.insert(name.into(), value);
        CaughtLocal(self, name)
    }
}
struct CaughtLocal<'a>(&'a Locals, &'static str);
impl Drop for CaughtLocal<'_> {
    fn drop(&mut self) {
        self.0.remove(self.1);
    }
}

struct CaughtGlobal<'a>(&'a State, &'static str);
impl State {
    fn catch(&self, name: &'static str, value: Value) -> CaughtGlobal<'_> {
        self.insert(name.into(), value);
        CaughtGlobal(self, name)
    }
}
impl Drop for CaughtGlobal<'_> {
    fn drop(&mut self) {
        self.0.remove(self.1);
    }
}

fn display_bytes(f: &mut std::fmt::Formatter<'_>, bytes: &[u8]) -> std::fmt::Result {
    let quote = if bytes.contains(&b'\'') && !bytes.contains(&b'"') {
        b'"'
    } else {
        b'\''
    };
    write!(f, "b{}", quote as char)?;
    for &byte in bytes {
        match byte {
            b'\\' => f.write_str("\\\\")?,
            b'\t' => f.write_str("\\t")?,
            b'\n' => f.write_str("\\n")?,
            b'\r' => f.write_str("\\r")?,
            c if c == quote => write!(f, "\\{}", c as char)?,
            32..=126 => write!(f, "{}", byte as char)?,
            _ => write!(f, "\\x{byte:02x}")?,
        }
    }
    write!(f, "{}", quote as char)
}
fn display_decode_error(f: &mut std::fmt::Formatter<'_>, args: &[Value]) -> std::fmt::Result {
    let [encoding, Value::Bytes(bytes), Value::Int(start), Value::Int(end), reason] = args else {
        return Err(std::fmt::Error);
    };
    let (start, end) = (
        start.parse::<usize>().map_err(|_| std::fmt::Error)?,
        end.parse::<usize>().map_err(|_| std::fmt::Error)?,
    );
    if end == start + 1 {
        write!(
            f,
            "'{encoding}' codec can't decode byte 0x{:02x} in position {start}: {reason}",
            bytes[start]
        )
    } else {
        write!(
            f,
            "'{encoding}' codec can't decode bytes in position {start}-{}: {reason}",
            end - 1
        )
    }
}
impl Value {
    fn call_method(self, name: &str, args: Vec<Self>) -> Result<Self, PyError> {
        if name == "index" {
            if let Some(items) = self.sequence() {
                if !(1..=3).contains(&args.len()) {
                    return Err("TypeError: index expects one to three arguments".into());
                }
                let bound = |arg: Option<&Self>, default| -> Result<usize, String> {
                    Ok(match arg {
                        Some(value) => {
                            value.offset(items.len())?.clamp(0, items.len() as i128) as usize
                        }
                        None => default,
                    })
                };
                let start = bound(args.get(1), 0)?;
                let stop = bound(args.get(2), items.len())?.max(start);
                return items[start..stop]
                    .iter()
                    .position(|v| equal(v, &args[0]))
                    .map(|i| Self::Int((i + start).to_string()))
                    .ok_or_else(|| "ValueError: tuple.index(x): x not in tuple".into());
            }
        }
        if let (Self::Bytes(bytes), "decode") = (&self, name) {
            let mut params = args.iter();
            let encoding = match params.next() {
                None => "utf-8",
                Some(Self::Str(s)) => s,
                _ => return Err("TypeError: encoding must be str".into()),
            };
            let errors = match params.next() {
                None => "strict",
                Some(Self::Str(s)) => s,
                _ => return Err("TypeError: errors must be str".into()),
            };
            if params.next().is_some() {
                return Err("TypeError: too many arguments for decode".into());
            }
            let enc = encoding.to_ascii_lowercase().replace('_', "-");
            if matches!(errors, "strict" | "replace") {
                match enc.as_str() {
                    "iso-8859-1" | "latin-1" | "latin1" | "iso8859-1" => {
                        return Ok(Self::text(bytes.iter().copied().map(char::from).collect()))
                    }
                    "ascii" | "us-ascii" if errors == "replace" || bytes.is_ascii() => {
                        return Ok(Self::text(
                            bytes
                                .iter()
                                .map(|&b| {
                                    if b.is_ascii() {
                                        char::from(b)
                                    } else {
                                        '\u{fffd}'
                                    }
                                })
                                .collect(),
                        ))
                    }
                    "ascii" | "us-ascii" => {
                        let i = bytes.iter().position(|b| !b.is_ascii()).unwrap();
                        return Err(PyError::raised(Self::exception_with_trace(
                            Self::BuiltinType("UnicodeDecodeError"),
                            vec![
                                Self::text("ascii".into()),
                                self,
                                Self::Int(i.to_string()),
                                Self::Int((i + 1).to_string()),
                                Self::text("ordinal not in range(128)".into()),
                            ],
                            None,
                        )));
                    }
                    "utf8" | "utf-8" if errors == "replace" => {
                        return Ok(Self::text(String::from_utf8_lossy(bytes).into_owned()))
                    }
                    _ => (),
                }
            }
            if !matches!(
                encoding.to_ascii_lowercase().replace('_', "-").as_str(),
                "utf-8" | "utf8"
            ) || errors != "strict"
            {
                return Err(
                    "UnsupportedOperation: native bytes.decode requires strict UTF-8".into(),
                );
            }
            return match std::str::from_utf8(bytes) {
                Ok(s) => Ok(Self::text(s.into())),
                Err(error) => {
                    let start = error.valid_up_to();
                    let (end, reason) = match error.error_len() {
                        None => (bytes.len(), "unexpected end of data"),
                        Some(n) if !(0xc2..=0xf4).contains(&bytes[start]) => {
                            (start + n, "invalid start byte")
                        }
                        Some(n) => (start + n, "invalid continuation byte"),
                    };
                    let args = vec![
                        Self::text("utf-8".into()),
                        self,
                        Self::Int(start.to_string()),
                        Self::Int(end.to_string()),
                        Self::text(reason.into()),
                    ];
                    Err(PyError::raised(Self::exception_with_trace(
                        Self::BuiltinType("UnicodeDecodeError"),
                        args,
                        None,
                    )))
                }
            };
        }
        Ok(self.method(name, args)?)
    }
}

struct HandledException<'a>(&'a State);
impl Drop for HandledException<'_> {
    fn drop(&mut self) {
        self.0.handled.borrow_mut().pop();
    }
}
impl State {
    fn enter_handler(&self, error: &PyError) -> HandledException<'_> {
        error.attach_trace();
        // Materialize native errors at the catching frame. A helper called
        // by the handler must see the same exception and the same traceback.
        let active = match error {
            PyError::Native(_, head) => match error.clone().into_value() {
                Ok(value) => PyError::Raised(value, head.clone()),
                Err(_) => error.clone(),
            },
            _ => error.clone(),
        };
        self.handled.borrow_mut().push(active);
        HandledException(self)
    }
    fn handled_error(&self) -> PyError {
        self.handled
            .borrow()
            .last()
            .cloned()
            .unwrap_or_else(|| "RuntimeError: No active exception to reraise".into())
    }
    fn exception_call(&self, slot: &str, args: CallArgs) -> Result<Value, PyError> {
        if !args.keywords.is_empty() {
            return Err("TypeError: expected positional arguments".into());
        }
        if slot == "@sys.exit" {
            if args.pos.len() > 1 {
                return Err("TypeError: exit expected at most 1 argument".into());
            }
            let values = match args.pos.into_iter().next() {
                None | Some(Value::None) => Vec::new(),
                Some(Value::Tuple(values)) => values,
                Some(v)
                    if v.runtime_type()
                        .subclass(&Value::BuiltinType("SystemExit"))? =>
                {
                    return Err(PyError::raised(v))
                }
                Some(v) => vec![v],
            };
            return Err(PyError::raised(
                Value::BuiltinType("SystemExit").new_exception(values)?,
            ));
        }
        if slot == "@sys.exc_info" {
            if !args.pos.is_empty() {
                return Err("TypeError: exc_info takes no arguments".into());
            }
            let Some(error) = self.handled.borrow().last().cloned() else {
                return Ok(Value::Tuple(vec![Value::None; 3]));
            };
            let value = error.into_value()?;
            let tb = value.clone().load_attr("__traceback__", self)?;
            return Ok(Value::Tuple(vec![value.runtime_type(), value, tb]));
        }
        let [_, value, trace] = args.pos.as_slice() else {
            return Err("TypeError: excepthook requires three arguments".into());
        };
        let Value::Exception(exc) = value else {
            return Err("TypeError: expected an exception".into());
        };
        let mut node = match trace {
            Value::None => None,
            Value::ExceptionTrace(n) => Some(n.clone()),
            _ => return Err("TypeError: expected traceback or None".into()),
        };
        if node.is_some() {
            eprintln!("Traceback (most recent call last):");
        }
        while let Some(n) = node {
            let code = n.frame.code;
            eprintln!(
                "  File \"{}\", line {}, in {}",
                self.code_filename(code),
                n.line,
                code.name
            );
            if let Ok(Value::List(lines, _)) = source_lines(self.code_filename(code), false) {
                if let Some(Value::Str(line)) = lines.borrow().get(n.line.saturating_sub(1)) {
                    if !line.trim().is_empty() {
                        eprintln!("    {}", line.trim());
                    }
                }
            }
            node = n.next.clone();
        }
        let kind = match &exc.class {
            Value::Class(name, ..) => name.strip_prefix("__main__.").unwrap_or(name),
            _ => value.type_name(),
        };
        let message = value.clone().python_str(self)?;
        if message.is_empty() {
            eprintln!("{kind}");
        } else {
            eprintln!("{kind}: {message}");
        }
        Ok(Value::None)
    }
}

// Public traceback.print_exception accepts either an exception or the older
// (type, value, traceback) triplet still used by logging.Formatter.
fn render_exception(state: &State, args: CallArgs, print: bool) -> Result<Value, PyError> {
    let supplied =
        |index, name| args.pos.len() > index || args.keywords.iter().any(|(key, _)| key == name);
    let has_value = supplied(1, "value");
    let has_trace = supplied(2, "tb");
    let names: &[&str] = if print {
        &["exc", "value", "tb", "limit", "file", "chain"]
    } else {
        &["exc", "value", "tb", "limit", "chain"]
    };
    let mut defaults = vec![Some(Value::None); names.len()];
    defaults[0] = None;
    *defaults.last_mut().unwrap() = Some(Value::Bool(true));
    let a = args.bind(names, names.len(), 1, defaults, false, false)?;
    if has_value != has_trace {
        return Err("ValueError: Both or neither of value and tb must be given".into());
    }
    let value = &a[if has_value { 1 } else { 0 }];
    let trace = if has_trace {
        a[2].clone()
    } else if matches!(value, Value::None) {
        Value::None
    } else {
        if !matches!(value, Value::Exception(_)) {
            return Err(format!(
                "TypeError: Exception expected for value, {} found",
                value.type_name()
            )
            .into());
        }
        value.clone().load_attr("__traceback__", state)?
    };
    let mut pending = vec![(value.clone(), trace, None)];
    let mut seen = std::collections::HashSet::new();
    if a.last().unwrap().truth() {
        while let Some((Value::Exception(error), _, _)) = pending.last() {
            seen.insert(std::rc::Rc::as_ptr(error));
            let cause = error.cause.borrow().clone();
            let context = error.context.borrow().clone();
            let (previous, separator) = match (cause, context) {
                (Some(v @ Value::Exception(_)), _) => (
                    v,
                    "\nThe above exception was the direct cause of the following exception:\n\n",
                ),
                (_, Some(v @ Value::Exception(_))) if !error.suppress_context.get() => (
                    v,
                    "\nDuring handling of the above exception, another exception occurred:\n\n",
                ),
                _ => break,
            };
            if matches!(&previous, Value::Exception(e) if seen.contains(&std::rc::Rc::as_ptr(e))) {
                break;
            }
            let tb = previous.clone().load_attr("__traceback__", state)?;
            pending.push((previous, tb, Some(separator)));
        }
    }
    let mut lines = Vec::new();
    for (exc, trace, separator) in pending.into_iter().rev() {
        let mut node = match trace {
            Value::None => None,
            Value::ExceptionTrace(t) => Some(t),
            _ => return Err("TypeError: expected a traceback".into()),
        };
        let mut rows = Vec::new();
        while let Some(t) = node {
            rows.push(trace_row(state, &t.frame, t.line));
            node = t.next.clone();
        }
        limit_trace(&mut rows, &a[3])?;
        if !rows.is_empty() {
            lines.push(Value::text("Traceback (most recent call last):\n".into()));
            let formatted = dispatch_method(FORMAT_TRACE_LIST, state, vec![Value::list(rows)])?;
            for line in formatted.checked_iter()? {
                lines.push(line?);
            }
        }
        lines.push(exception_message_line(state, &exc)?);
        if let Some(separator) = separator {
            lines.push(Value::text(separator.into()));
        }
    }
    if print {
        for line in lines {
            trace_write(state, &a[4], line)?;
        }
        Ok(Value::None)
    } else {
        Ok(Value::list(lines))
    }
}

fn exception_message_line(state: &State, value: &Value) -> Result<Value, PyError> {
    let kind = match value {
        Value::Exception(e) => match &e.class {
            Value::Class(name, ..) => name.strip_prefix("__main__.").unwrap_or(name),
            _ => value.type_name(),
        },
        _ => value.type_name(),
    };
    let message = value.clone().python_str(state)?;
    Ok(Value::text(if message.is_empty() {
        format!("{kind}\n")
    } else {
        format!("{kind}: {message}\n")
    }))
}

fn format_exception_only(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let has_value = args.pos.len() > 1 || args.keywords.iter().any(|(k, _)| k == "value");
    let a = args.bind(
        &["exc", "value"],
        2,
        1,
        vec![None, Some(Value::None)],
        false,
        false,
    )?;
    let value = &a[usize::from(has_value)];
    if !matches!(value, Value::Exception(_) | Value::None) {
        return Err(format!(
            "AttributeError: '{}' object has no attribute '__suppress_context__'",
            value.type_name()
        )
        .into());
    }
    Ok(Value::list(vec![exception_message_line(state, value)?]))
}

fn trace_row(state: &State, frame: &PythonFrame, line: usize) -> Value {
    Value::Tuple(vec![
        state.code_filename(frame.code),
        Value::Int(line.to_string()),
        Value::text(frame.code.name.into()),
        Value::None,
    ])
}

fn limit_trace(rows: &mut Vec<Value>, limit: &Value) -> Result<(), PyError> {
    if matches!(limit, Value::None) {
        return Ok(());
    }
    let n = limit
        .number()
        .ok_or("TypeError: limit must be an integer")?;
    let count = n
        .trim_start_matches('-')
        .parse::<usize>()
        .unwrap_or(usize::MAX);
    if n.starts_with('-') {
        rows.drain(..rows.len().saturating_sub(count));
    } else {
        rows.truncate(count);
    }
    Ok(())
}

fn stream_call(
    state: &State,
    writer: &Value,
    method: &'static str,
    args: Vec<Value>,
) -> Result<Value, PyError> {
    if matches!(
        writer,
        Value::Instance(_) | Value::Class(..) | Value::Module(_)
    ) {
        writer
            .clone()
            .load_attr(method, state)?
            .user_call(state, args)
    } else {
        writer.clone().call_method(method, args)
    }
}

fn displayhook(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [value] = args.pos.as_slice() else {
        return Err("TypeError: displayhook takes exactly one argument".into());
    };
    if !args.keywords.is_empty() {
        return Err("TypeError: displayhook takes no keyword arguments".into());
    }
    if matches!(value, Value::None) {
        return Ok(Value::None);
    }
    let builtins = Value::Module("builtins");
    builtins.set_attr("_", Value::None, state)?;
    let writer = module_field("sys", "stdout", state)?;
    let text = value.clone().python_repr(state)?;
    stream_call(state, &writer, "write", vec![Value::text(text)])?;
    stream_call(state, &writer, "write", vec![Value::text("\n".into())])?;
    builtins.set_attr("_", value.clone(), state)?;
    Ok(Value::None)
}

fn builtin_print(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let a = args.bind(
        &["sep", "end", "file", "flush"],
        0,
        0,
        vec![Some(Value::None); 4],
        true,
        false,
    )?;
    let delimiter = |value: &Value, default: &str, name: &str| -> Result<Value, PyError> {
        match value {
            Value::None => Ok(Value::text(default.into())),
            Value::Str(_) => Ok(value.clone()),
            _ => Err(format!(
                "TypeError: {name} must be None or a string, not {}",
                value.type_name()
            )
            .into()),
        }
    };
    let sep = delimiter(&a[0], " ", "sep")?;
    let end = delimiter(&a[1], "\n", "end")?;
    let writer = if matches!(a[2], Value::None) {
        Value::OutputStream(false, false)
    } else {
        a[2].clone()
    };
    let Value::Tuple(values) = &a[4] else {
        unreachable!()
    };
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            stream_call(state, &writer, "write", vec![sep.clone()])?;
        }
        stream_call(
            state,
            &writer,
            "write",
            vec![Value::text(value.clone().python_str(state)?)],
        )?;
    }
    stream_call(state, &writer, "write", vec![end])?;
    if a[3].truth() {
        stream_call(state, &writer, "flush", vec![])?;
    }
    Ok(Value::None)
}

fn trace_write(state: &State, file: &Value, line: Value) -> Result<(), PyError> {
    let writer = if matches!(file, Value::None) {
        Value::OutputStream(true, false)
    } else {
        file.clone()
    };
    // print(line, end="") makes two calls even when the second string is empty.
    stream_call(state, &writer, "write", vec![line])?;
    stream_call(state, &writer, "write", vec![Value::text(String::new())])?;
    Ok(())
}

fn print_trace_rows(state: &State, rows: Vec<Value>, file: &Value) -> Result<(), PyError> {
    let lines = dispatch_method(FORMAT_TRACE_LIST, state, vec![Value::list(rows)])?;
    for line in lines.checked_iter()? {
        trace_write(state, file, line?)?;
    }
    Ok(())
}

fn print_stack(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let a = args.bind(
        &["f", "limit", "file"],
        3,
        0,
        vec![Some(Value::None); 3],
        false,
        false,
    )?;
    let mut frame = match &a[0] {
        Value::None => PythonFrame::current(),
        Value::Frame(f) => Some(f.clone()),
        _ => return Err("AttributeError: expected a frame".into()),
    };
    let mut rows = Vec::new();
    while let Some(f) = frame {
        rows.push(trace_row(state, &f, f.line.get()));
        frame = f.caller.borrow().clone();
    }
    limit_trace(&mut rows, &a[1])?;
    rows.reverse();
    print_trace_rows(state, rows, &a[2])?;
    Ok(Value::None)
}
