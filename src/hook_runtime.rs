// The generated program state and its source frames are confined to one thread.
#[derive(Default)]
struct ExecutionHooks {
    generator_hooks: std::cell::RefCell<[Option<Value>; 2]>,
    trace: std::cell::RefCell<Option<Value>>,
    profile: std::cell::RefCell<Option<Value>>,
    busy: std::cell::Cell<bool>,
}
impl State {
    fn asyncgen_hooks(&self, slot: &str, args: CallArgs) -> Result<Value, PyError> {
        if slot == "@sys.get_asyncgen_hooks" {
            args.bind(&[], 0, 0, vec![], false, false)?;
            let snapshot = self
                .hooks
                .generator_hooks
                .borrow()
                .iter()
                .map(|hook| hook.clone().unwrap_or(Value::None))
                .collect();
            return Ok(Value::Record("asyncgen_hooks", snapshot));
        }
        let names = ["firstiter", "finalizer"];
        let supplied = names.map(|name| args.keywords.iter().any(|(key, _)| key == name));
        let positional = args.pos.len();
        let values = args.bind(&names, 2, 0, vec![Some(Value::None); 2], false, false)?;
        for index in [1, 0] {
            let value = &values[index];
            if !matches!(value, Value::None) && !value.callable() {
                return Err(format!(
                    "TypeError: callable {} expected, got {}",
                    names[index],
                    value.type_name()
                )
                .into());
            }
        }
        for index in [1, 0] {
            if index < positional || supplied[index] {
                self.audit_event(&format!("sys.set_asyncgen_hook_{}", names[index]), vec![])?;
                self.hooks.generator_hooks.borrow_mut()[index] = Some(values[index].clone());
            }
        }
        Ok(Value::None)
    }
    fn hook_call(&self, slot: &str, mut args: CallArgs) -> Result<Value, PyError> {
        if slot == "@sys.call_tracing" {
            let [function, Value::Tuple(values)] = args.pos.as_slice() else {
                return Err(
                    "TypeError: call_tracing requires a callable and argument tuple".into(),
                );
            };
            if !args.keywords.is_empty() {
                return Err("TypeError: call_tracing takes no keyword arguments".into());
            }
            return function.clone().call_packed(
                self,
                CallArgs {
                    pos: values.clone(),
                    keywords: vec![],
                },
            );
        }
        let (hook, setter, audit) = match slot {
            "@sys.gettrace" => (&self.hooks.trace, false, ""),
            "@sys.settrace" => (&self.hooks.trace, true, "sys.settrace"),
            "@sys.getprofile" => (&self.hooks.profile, false, ""),
            "@sys.setprofile" => (&self.hooks.profile, true, "sys.setprofile"),
            _ => unreachable!(),
        };
        if !args.keywords.is_empty() || args.pos.len() != usize::from(setter) {
            return Err(format!("TypeError: invalid arguments to {}", &slot[1..]).into());
        }
        if setter {
            self.audit_event(audit, vec![])?;
            *hook.borrow_mut() = args.pos.pop().filter(|v| !matches!(v, Value::None));
            Ok(Value::None)
        } else {
            Ok(hook.borrow().clone().unwrap_or(Value::None))
        }
    }
    fn invoke_hook(
        &self,
        callback: Value,
        frame: &std::rc::Rc<PythonFrame>,
        event: &str,
        arg: Value,
    ) -> Result<Value, PyError> {
        self.hooks.busy.set(true);
        let result = callback.user_call(
            self,
            vec![Value::Frame(frame.clone()), Value::text(event.into()), arg],
        );
        self.hooks.busy.set(false);
        result
    }
    fn invoke_profile(
        &self,
        frame: &std::rc::Rc<PythonFrame>,
        event: &str,
        arg: Value,
    ) -> Result<(), PyError> {
        let callback = self.hooks.profile.borrow().clone();
        if let Some(callback) = callback {
            if let Err(err) = self.invoke_hook(callback, frame, event, arg) {
                self.hooks.profile.borrow_mut().take();
                let _ = self.audit_event("sys.setprofile", vec![]);
                return Err(err);
            }
        }
        Ok(())
    }
    fn text_method(
        &self,
        receiver: Value,
        name: &'static str,
        args: Vec<Value>,
    ) -> Result<Value, PyError> {
        if !HOOKS
            || self.hooks.busy.get()
            || self.hooks.profile.borrow().is_none()
            || !matches!(receiver, Value::Str(_))
        {
            return receiver.call_method(name, args);
        }
        let Some(frame) = PythonFrame::current() else {
            return receiver.call_method(name, args);
        };
        let method = Value::UserCallable(
            "@text_method",
            name,
            Some(Receiver::Strong(Box::new(receiver.clone()))),
        );
        self.invoke_profile(&frame, "c_call", method.clone())?;
        let result = receiver.call_method(name, args);
        self.invoke_profile(
            &frame,
            if result.is_ok() {
                "c_return"
            } else {
                "c_exception"
            },
            method,
        )?;
        result
    }
    fn frame_event(
        &self,
        frame: &std::rc::Rc<PythonFrame>,
        event: &str,
        arg: Value,
    ) -> Result<(), PyError> {
        if !HOOKS || self.hooks.busy.get() {
            return Ok(());
        }
        let trace = if event == "call" {
            self.hooks.trace.borrow().clone()
        } else if self.hooks.trace.borrow().is_some()
            && (event != "line" || frame.trace_lines.get())
        {
            frame.tracer.borrow().clone()
        } else {
            None
        };
        if let Some(callback) = trace {
            match self.invoke_hook(callback, frame, event, arg.clone()) {
                Ok(Value::None) => (),
                Ok(next) => *frame.tracer.borrow_mut() = Some(next),
                Err(err) => {
                    self.hooks.trace.borrow_mut().take();
                    let _ = self.audit_event("sys.settrace", vec![]);
                    frame.tracer.borrow_mut().take();
                    return Err(err);
                }
            }
        }
        if matches!(event, "call" | "return") {
            self.invoke_profile(frame, event, arg)?;
        }
        Ok(())
    }
    fn statement_line(&self, line: usize) -> Result<(), PyError> {
        if !HOOKS || self.hooks.busy.get() || self.hooks.trace.borrow().is_none() {
            PythonFrame::at(line);
            return Ok(());
        }
        if let Some(frame) = PythonFrame::current() {
            frame.line.set(line);
            self.frame_event(&frame, "line", Value::None)?;
        }
        Ok(())
    }
    fn trace_error(&self, err: &PyError) -> Result<(), PyError> {
        if !HOOKS || self.hooks.busy.get() || self.hooks.trace.borrow().is_none() {
            return Ok(());
        }
        let Some(frame) = PythonFrame::current() else {
            return Ok(());
        };
        if frame.tracer.borrow().is_none() {
            return Ok(());
        }
        let trace = match err {
            PyError::Raised(_, t) | PyError::Native(_, t) => caught_trace(t),
        };
        let Some(tb) = trace else { return Ok(()) };
        if frame
            .last_error
            .borrow()
            .ptr_eq(&std::rc::Rc::downgrade(&tb))
        {
            return Ok(());
        }
        *frame.last_error.borrow_mut() = std::rc::Rc::downgrade(&tb);
        frame.line.set(tb.line);
        let value = err.clone().into_value()?;
        self.frame_event(
            &frame,
            "exception",
            Value::Tuple(vec![value.runtime_type(), value, Value::ExceptionTrace(tb)]),
        )
    }
}
impl PythonFrame {
    fn current() -> Option<std::rc::Rc<Self>> {
        PY_FRAMES.with_borrow(|stack| stack.last().cloned())
    }
    fn execute<T>(
        self: &std::rc::Rc<Self>,
        state: &State,
        body: impl FnOnce() -> Result<T, PyError>,
        returned: impl FnOnce(&T) -> Value,
    ) -> Result<T, PyError> {
        if !HOOKS {
            return body();
        }
        state.frame_event(self, "call", Value::None)?;
        let result = body();
        let arg = match &result {
            Ok(v) => returned(v),
            Err(e) => {
                state.trace_error(e)?;
                Value::None
            }
        };
        state.frame_event(self, "return", arg)?;
        result
    }
}
