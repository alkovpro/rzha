// A suspended coroutine retains its compiled continuation and Python locals.
enum CoroutineStep {
    Yield(Value),
    Item(Value),
    Return(Value),
}
type ResumeInput = Result<Value, PyError>;
type CoroutineBody = Box<dyn FnMut(&State, ResumeInput) -> Result<CoroutineStep, PyError>>;
struct NativeCoroutine {
    body: std::cell::RefCell<Option<CoroutineBody>>,
    started: std::cell::Cell<bool>,
    running: std::cell::Cell<bool>,
    name: &'static str,
    kind: &'static str,
    in_use: std::cell::Cell<bool>,
    code: SourceCode,
}
impl PartialEq for NativeCoroutine {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl NativeCoroutine {
    fn create(
        name: &'static str,
        code: SourceCode,
        body: Box<dyn FnOnce(&State) -> Result<Value, PyError>>,
    ) -> Value {
        let mut body = Some(body);
        Self::resumable(
            name,
            code,
            Box::new(move |state, input| {
                input?;
                body.take().unwrap()(state).map(CoroutineStep::Return)
            }),
        )
    }
    fn resumable(name: &'static str, code: SourceCode, body: CoroutineBody) -> Value {
        Self::with_kind(
            name,
            code,
            body,
            if code.flags & 512 != 0 {
                "async_generator"
            } else {
                "coroutine"
            },
        )
    }
    fn with_kind(
        name: &'static str,
        code: SourceCode,
        body: CoroutineBody,
        kind: &'static str,
    ) -> Value {
        Value::Coroutine(std::rc::Rc::new(Self {
            body: Some(body).into(),
            started: false.into(),
            running: false.into(),
            in_use: false.into(),
            kind,
            name,
            code,
        }))
    }
    fn resume(&self, state: &State, input: ResumeInput) -> Result<CoroutineStep, PyError> {
        if self.running.get() {
            return Err("ValueError: coroutine already executing".into());
        }
        let mut slot = self.body.borrow_mut();
        if !self.started.get() && input.is_err() {
            slot.take();
            if let Err(err) = input {
                return Err(err);
            }
        }
        let body = slot
            .as_mut()
            .ok_or("RuntimeError: cannot reuse already awaited coroutine")?;
        if !self.started.get() && matches!(&input, Ok(v) if !matches!(v,Value::None)) {
            return Err("TypeError: can't send non-None value to a just-started coroutine".into());
        }
        self.started.set(true);
        self.running.set(true);
        let result = body(state, input);
        self.running.set(false);
        if !matches!(result, Ok(CoroutineStep::Yield(_) | CoroutineStep::Item(_))) {
            slot.take();
        }
        match result {
            Err(e) if e.matches_kind("StopIteration") => {
                Err("RuntimeError: coroutine raised StopIteration".into())
            }
            other => other,
        }
    }
    fn method(
        self: &std::rc::Rc<Self>,
        method: &str,
        state: &State,
        args: CallArgs,
    ) -> Result<Value, PyError> {
        if !args.keywords.is_empty() {
            return Err("TypeError: coroutine method takes no keywords".into());
        }
        if self.kind == "async_generator" {
            let sent = match (method, args.pos.as_slice()) {
                ("__aiter__", []) => return Ok(Value::Coroutine(self.clone())),
                ("__anext__", []) => Value::None,
                ("asend", [v]) => v.clone(),
                _ => return Err("TypeError: invalid async generator method arguments".into()),
            };
            let generator = self.clone();
            let mut first = Some(sent);
            let body: CoroutineBody = Box::new(move |state, input| {
                let input = if let Some(sent) = first.take() {
                    if generator.in_use.replace(true) {
                        return Err(
                            "RuntimeError: anext(): asynchronous generator is already running"
                                .into(),
                        );
                    }
                    input.map(|_| sent)
                } else {
                    input
                };
                let result = if generator.body.borrow().is_none() {
                    Ok(CoroutineStep::Return(Value::None))
                } else {
                    generator.resume(state, input)
                };
                if !matches!(result, Ok(CoroutineStep::Yield(_))) {
                    generator.in_use.set(false);
                }
                match result? {
                    CoroutineStep::Item(v) => Ok(CoroutineStep::Return(v)),
                    CoroutineStep::Return(_) => Err(PyError::raised(
                        Value::BuiltinType("StopAsyncIteration").new_exception(vec![])?,
                    )),
                    yielded => Ok(yielded),
                }
            });
            return Ok(Self::with_kind(
                self.name,
                self.code,
                body,
                "async_generator_asend",
            ));
        }
        let input = match (method, args.pos.as_slice()) {
            ("close", []) => {
                if self.running.get() {
                    return Err("ValueError: coroutine already executing".into());
                }
                self.body.borrow_mut().take();
                return Ok(Value::None);
            }
            ("send", [v]) => Ok(v.clone()),
            ("throw", [err]) => Err(err.clone().exception_error()?),
            _ => return Err("TypeError: invalid coroutine method arguments".into()),
        };
        match self.resume(state, input)? {
            CoroutineStep::Item(_) => unreachable!(),
            CoroutineStep::Yield(v) => Ok(v),
            CoroutineStep::Return(v) => Err(PyError::raised(Value::exception_with_trace(
                Value::BuiltinType("StopIteration"),
                if matches!(v, Value::None) {
                    vec![]
                } else {
                    vec![v]
                },
                None,
            ))),
        }
    }
}
fn await_iterator(value: Value, state: &State) -> Result<Value, PyError> {
    if matches!(&value, Value::Coroutine(c) if c.kind != "async_generator") {
        return Ok(value);
    }
    if value.runtime_type().class_member("__await__").is_some() {
        return value.item_method("__await__", state, vec![]);
    }
    Err(format!(
        "TypeError: object {} can't be used in 'await' expression",
        value.type_name()
    )
    .into())
}
fn resume_await(it: &Value, state: &State, input: ResumeInput) -> Result<CoroutineStep, PyError> {
    if let Value::Coroutine(coro) = it {
        return coro.resume(state, input);
    }
    let result = match input {
        Ok(Value::None) => it.clone().next_in(state, None),
        Ok(sent) => it
            .clone()
            .load_attr("send", state)?
            .user_call(state, vec![sent]),
        Err(e) => match it.clone().load_attr("throw", state) {
            Ok(method) => method.user_call(state, vec![e.into_value()?]),
            Err(missing) if missing.matches_kind("AttributeError") => return Err(e),
            Err(other) => return Err(other),
        },
    };
    match result {
        Ok(v) => Ok(CoroutineStep::Yield(v)),
        Err(e) if e.matches_kind("StopIteration") => Ok(CoroutineStep::Return(
            e.into_value()?.load_attr("value", state)?,
        )),
        Err(e) => Err(e),
    }
}
fn await_native(value: Value, state: &State) -> Result<Value, PyError> {
    match resume_await(&await_iterator(value, state)?, state, Ok(Value::None))? {
        CoroutineStep::Return(value) => Ok(value),
        CoroutineStep::Item(_) => unreachable!(),
        CoroutineStep::Yield(_) => {
            Err("UnsupportedOperation: suspension in this await expression is not supported".into())
        }
    }
}

// Event loops belong to a thread; a child after fork starts without a running loop.
thread_local! {
    static RUNNING_EVENT_LOOP: std::cell::RefCell<Option<(u32, Value)>> = const {std::cell::RefCell::new(None)};
}
fn running_loop_call(name: &str, args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() {
        return Err("TypeError: running loop functions take no keywords".into());
    }
    match (name, args.pos.as_slice()) {
        ("@asyncio.task_coroutine", [value]) => Ok(Value::Bool(
            matches!(value, Value::Coroutine(c) if c.kind=="coroutine")
                || ["__await__", "send", "throw", "close"]
                    .iter()
                    .all(|name| value.runtime_type().class_member(name).is_some()),
        )),
        ("@asyncio._get_running_loop", []) => Ok(RUNNING_EVENT_LOOP.with_borrow(|slot| {
            slot.as_ref()
                .filter(|(pid, _)| *pid == std::process::id())
                .map_or(Value::None, |(_, value)| value.clone())
        })),
        ("@asyncio._set_running_loop", [value]) => {
            RUNNING_EVENT_LOOP.with_borrow_mut(|slot| {
                *slot =
                    (!matches!(value, Value::None)).then(|| (std::process::id(), value.clone()));
            });
            Ok(Value::None)
        }
        _ => Err("TypeError: invalid running loop arguments".into()),
    }
}
