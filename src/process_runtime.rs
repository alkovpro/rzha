// Owned by the single execution thread of a generated program.
#[derive(Default)]
struct ForkHooks {
    before: std::cell::RefCell<Vec<Value>>,
    parent: std::cell::RefCell<Vec<Value>>,
    child: std::cell::RefCell<Vec<Value>>,
}

impl Value {
    fn process_int(self, state: &State) -> Result<i32, PyError> {
        let indexed;
        let number = if let Some(n) = self.number() {
            n
        } else {
            indexed = self
                .integer_method("__index__", state)?
                .ok_or("TypeError: expected an integer")?;
            indexed
                .number()
                .ok_or("TypeError: __index__ must return an integer")?
        };
        Ok(number
            .parse()
            .map_err(|_| "OverflowError: integer exceeds the range of a C int")?)
    }
}
impl ForkHooks {
    fn register(&self, args: CallArgs) -> Result<Value, PyError> {
        if !args.pos.is_empty() || args.keywords.is_empty() {
            return Err(
                "TypeError: register_at_fork requires one or more keyword arguments".into(),
            );
        }
        // Validate the entire registration before publishing any callbacks.
        let mut registrations = Vec::new();
        for (name, value) in args.keywords {
            let hooks = match name.as_str() {
                "before" => &self.before,
                "after_in_parent" => &self.parent,
                "after_in_child" => &self.child,
                _ => return Err(format!("TypeError: unexpected keyword argument '{name}'").into()),
            };
            if !value.callable() {
                return Err(format!(
                    "TypeError: '{name}' must be callable, not {}",
                    value.type_name()
                )
                .into());
            }
            registrations.push((hooks, value));
        }
        for (hooks, value) in registrations {
            hooks.borrow_mut().push(value);
        }
        Ok(Value::None)
    }

    fn run(state: &State, hooks: &std::cell::RefCell<Vec<Value>>, reverse: bool) {
        // A callback may register another callback. CPython snapshots each phase.
        let mut current = hooks.borrow().clone();
        if reverse {
            current.reverse();
        }
        for callback in current {
            if let Err(error) = callback.user_call(state, vec![]) {
                eprintln!("Exception ignored in fork callback: {error}");
            }
        }
    }
}
impl State {
    fn posix_environ(&self) -> Value {
        self.process_env
            .get_or_init(|| {
                #[cfg(unix)]
                {
                    use std::os::unix::ffi::OsStringExt;
                    Value::from_map_rows(
                        std::env::vars_os()
                            .map(|(k, v)| (Value::Bytes(k.into_vec()), Value::Bytes(v.into_vec())))
                            .collect(),
                    )
                }
                #[cfg(not(unix))]
                {
                    Value::dictionary(vec![])
                }
            })
            .clone()
    }

    fn process_call(&self, slot: &str, args: CallArgs) -> Result<Value, PyError> {
        if slot == "@posix.register_at_fork" {
            return self.fork_hooks.register(args);
        }
        #[cfg(unix)]
        {
            extern "C" {
                fn fork() -> i32;
                fn _exit(status: i32) -> !;
                fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
            }
            match slot {
                "@posix.fork" if args.pos.is_empty() && args.keywords.is_empty() => {
                    self.audit_event("os.fork", vec![])?;
                    ForkHooks::run(self, &self.fork_hooks.before, true);
                    // Only generated single-threaded programs call this entry point.
                    // No Rust borrow or held runtime lock crosses the fork.
                    let pid = unsafe { fork() };
                    let error = (pid < 0).then(std::io::Error::last_os_error);
                    ForkHooks::run(
                        self,
                        if pid == 0 {
                            &self.fork_hooks.child
                        } else {
                            &self.fork_hooks.parent
                        },
                        false,
                    );
                    if let Some(error) = error {
                        return Err(file_error(error).into());
                    }
                    Ok(Value::Int(pid.to_string()))
                }
                "@posix.waitpid" if args.keywords.is_empty() && args.pos.len() == 2 => {
                    let mut values = args.pos.into_iter();
                    let pid = values.next().unwrap().process_int(self)?;
                    let options = values.next().unwrap().process_int(self)?;
                    let mut status = 0;
                    loop {
                        let result = unsafe { waitpid(pid, &mut status, options) };
                        if result >= 0 {
                            return Ok(Value::Tuple(vec![
                                Value::Int(result.to_string()),
                                Value::Int(status.to_string()),
                            ]));
                        }
                        let error = std::io::Error::last_os_error();
                        if let Some(code) = error.raw_os_error() {
                            if Some(i64::from(code)) == ERRNO_ECHILD {
                                return Err(format!("ChildProcessError: {error}").into());
                            }
                        }
                        if error.kind() != std::io::ErrorKind::Interrupted {
                            return Err(file_error(error).into());
                        }
                    }
                }
                "@posix._exit" => {
                    let bound = args.bind(&["status"], 1, 0, vec![None], false, false)?;
                    let status = bound.into_iter().next().unwrap().process_int(self)?;
                    unsafe { _exit(status) }
                }
                _ => Err("TypeError: invalid arguments to POSIX process function".into()),
            }
        }
        #[cfg(not(unix))]
        Err("UnsupportedOperation: POSIX processes require Unix".into())
    }
}
