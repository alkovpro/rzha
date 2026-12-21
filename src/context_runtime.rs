// Contexts share immutable snapshots. A write replaces only the active
// context's snapshot, so copy_context() never clones its contents.
use std::rc::Rc as ContextRc;
struct ContextVariable {
    name: String,
    default: Option<Value>,
}
type ContextEntries = ContextRc<Vec<(ContextRc<ContextVariable>, Value)>>;
#[derive(Default)]
struct NativeContext {
    entries: std::cell::RefCell<ContextEntries>,
    entered: std::cell::Cell<bool>,
}
impl NativeContext {
    fn snapshot(&self) -> ContextRc<Self> {
        ContextRc::new(Self {
            entries: self.entries.borrow().clone().into(),
            entered: false.into(),
        })
    }
    fn lookup(&self, var: &ContextRc<ContextVariable>) -> Option<Value> {
        self.entries
            .borrow()
            .iter()
            .find(|(key, _)| ContextRc::ptr_eq(key, var))
            .map(|(_, v)| v.clone())
    }
    fn put(&self, var: &ContextRc<ContextVariable>, value: Option<Value>) {
        let mut entries = self.entries.borrow_mut();
        let rows = ContextRc::make_mut(&mut entries);
        if let Some(i) = rows.iter().position(|(key, _)| ContextRc::ptr_eq(key, var)) {
            if let Some(v) = value {
                rows[i].1 = v;
            } else {
                rows.remove(i);
            }
        } else if let Some(v) = value {
            rows.push((var.clone(), v));
        }
    }
    fn values(&self, name: &str) -> Value {
        let snapshot = self.entries.borrow().clone();
        let mut index = 0;
        let kind = match name {
            "items" => "items",
            "values" => "values",
            _ => "keys",
        };
        Value::lazy_iterator(
            kind,
            Box::new(std::iter::from_fn(move || {
                let (var, value) = snapshot.get(index)?;
                index += 1;
                let key = Value::Contextual(ContextValue::Var(var.clone()));
                Some(Ok(match kind {
                    "items" => Value::Tuple(vec![key, value.clone()]),
                    "values" => value.clone(),
                    _ => key,
                }))
            })),
        )
    }
}
struct ContextToken {
    var: ContextRc<ContextVariable>,
    context: ContextRc<NativeContext>,
    old: Option<Value>,
    used: std::cell::Cell<bool>,
}
#[derive(Clone)]
enum ContextValue {
    Var(ContextRc<ContextVariable>),
    Map(ContextRc<NativeContext>),
    Token(ContextRc<ContextToken>),
    Missing,
}
impl PartialEq for ContextValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Var(a), Self::Var(b)) => ContextRc::ptr_eq(a, b),
            (Self::Token(a), Self::Token(b)) => ContextRc::ptr_eq(a, b),
            (Self::Map(a), Self::Map(b)) => ContextRc::ptr_eq(a, b),
            (Self::Missing, Self::Missing) => true,
            _ => false,
        }
    }
}
fn context_variable(key: &Value) -> Result<&ContextRc<ContextVariable>, String> {
    match key {
        Value::Contextual(ContextValue::Var(v)) => Ok(v),
        _ => Err("TypeError: a ContextVar key was expected".into()),
    }
}
impl ContextValue {
    fn type_name(&self) -> &'static str {
        match self {
            Self::Var(_) => "ContextVar",
            Self::Token(_) => "Token",
            Self::Map(_) => "Context",
            Self::Missing => "MISSING",
        }
    }
    fn attr(&self, name: &str) -> Option<Value> {
        let method = match (self, name) {
            (Self::Var(var), "name") => return Some(Value::text(var.name.clone())),
            (Self::Token(t), "var") => return Some(Value::Contextual(Self::Var(t.var.clone()))),
            (Self::Token(t), "old_value") => {
                return Some(t.old.clone().unwrap_or(Value::Contextual(Self::Missing)))
            }
            (Self::Var(_) | Self::Map(_), "get") => "get",
            (Self::Var(_), "set") => "set",
            (Self::Var(_), "reset") => "reset",
            (Self::Map(_), "run") => "run",
            (Self::Map(_), "copy") => "copy",
            (Self::Map(_), "keys") => "keys",
            (Self::Map(_), "values") => "values",
            (Self::Map(_), "items") => "items",
            _ => return None,
        };
        Some(Value::UserCallable(
            "@context_method",
            method,
            Some(Receiver::Strong(Box::new(Value::Contextual(self.clone())))),
        ))
    }
    fn method(&self, state: &State, name: &str, mut args: CallArgs) -> Result<Value, PyError> {
        if let (Self::Map(ctx), "run") = (self, name) {
            if args.pos.is_empty() {
                return Err("TypeError: run requires a callable".into());
            }
            let callable = args.pos.remove(0);
            if ctx.entered.replace(true) {
                return Err("RuntimeError: context is already entered".into());
            }
            let previous = state.current_context.replace(ctx.clone());
            let result = callable.call_packed(state, args);
            state.current_context.replace(previous);
            ctx.entered.set(false);
            return result;
        }
        if !args.keywords.is_empty() {
            return Err("TypeError: context method takes no keyword arguments".into());
        }
        match (self, name, args.pos.as_slice()) {
            (Self::Var(v), "get", [] | [_]) => state
                .current_context
                .borrow()
                .lookup(v)
                .or_else(|| args.pos.first().cloned())
                .or_else(|| v.default.clone())
                .ok_or_else(|| {
                    PyError::raised(Value::exception_with_trace(
                        Value::BuiltinType("LookupError"),
                        vec![Value::Contextual(self.clone())],
                        None,
                    ))
                }),
            (Self::Var(v), "set", [value]) => {
                let ctx = state.current_context.borrow().clone();
                let old = ctx.lookup(v);
                ctx.put(v, Some(value.clone()));
                Ok(Value::Contextual(Self::Token(ContextRc::new(
                    ContextToken {
                        var: v.clone(),
                        context: ctx,
                        old,
                        used: false.into(),
                    },
                ))))
            }
            (Self::Var(v), "reset", [Value::Contextual(Self::Token(t))]) => {
                if t.used.get() {
                    return Err("RuntimeError: token has already been used".into());
                }
                if !ContextRc::ptr_eq(&t.var, v) {
                    return Err("ValueError: token was created by a different ContextVar".into());
                }
                if !ContextRc::ptr_eq(&t.context, &state.current_context.borrow()) {
                    return Err("ValueError: token was created in a different Context".into());
                }
                t.context.put(v, t.old.clone());
                t.used.set(true);
                Ok(Value::None)
            }
            (Self::Map(ctx), "get", [key] | [key, _]) => Ok(ctx
                .lookup(context_variable(key)?)
                .or_else(|| args.pos.get(1).cloned())
                .unwrap_or(Value::None)),
            (Self::Map(ctx), "copy", []) => Ok(Value::Contextual(Self::Map(ctx.snapshot()))),
            (Self::Map(ctx), "keys" | "values" | "items", []) => Ok(ctx.values(name)),
            _ => Err("TypeError: invalid context method arguments".into()),
        }
    }
}
impl std::fmt::Display for ContextValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => f.write_str("<Token.MISSING>"),
            Self::Var(v) => {
                write!(f, "<ContextVar name=")?;
                write_repr(f, &Value::text(v.name.clone()))?;
                if let Some(d) = &v.default {
                    f.write_str(" default=")?;
                    write_repr(f, d)?;
                }
                write!(f, " at {:p}>", ContextRc::as_ptr(v))
            }
            Self::Map(c) => write!(
                f,
                "<_contextvars.Context object at {:p}>",
                ContextRc::as_ptr(c)
            ),
            Self::Token(t) => write!(
                f,
                "<Token{} var={} at {:p}>",
                if t.used.get() { " used" } else { "" },
                Self::Var(t.var.clone()),
                ContextRc::as_ptr(t)
            ),
        }
    }
}
fn context_factory(name: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
    let value = match name {
        "ContextVar" => {
            let [Value::Str(var)] = args.pos.as_slice() else {
                return Err("TypeError: ContextVar requires a positional string name".into());
            };
            let default = match args.keywords.as_slice() {
                [] => None,
                [(k, v)] if k == "default" => Some(v.clone()),
                _ => return Err("TypeError: invalid ContextVar keyword".into()),
            };
            ContextValue::Var(ContextRc::new(ContextVariable {
                name: var.to_string(),
                default,
            }))
        }
        "Token" => return Err("RuntimeError: Tokens can only be created by ContextVars".into()),
        _ if !args.pos.is_empty() || !args.keywords.is_empty() => {
            return Err("TypeError: expected no arguments".into())
        }
        "Context" => ContextValue::Map(Default::default()),
        "copy_context" => ContextValue::Map(state.current_context.borrow().snapshot()),
        _ => unreachable!(),
    };
    Ok(Value::Contextual(value))
}
