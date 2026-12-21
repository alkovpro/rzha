// Inspection uses the same compiled declarations as the native argument binder.
const PARAMETER_KINDS: [&str; 5] = [
    "POSITIONAL_ONLY",
    "POSITIONAL_OR_KEYWORD",
    "VAR_POSITIONAL",
    "KEYWORD_ONLY",
    "VAR_KEYWORD",
];
fn empty_parameter() -> Value {
    Value::BuiltinType("inspect._empty")
}

#[derive(Clone, PartialEq)]
struct Parameter {
    name: &'static str,
    kind: usize,
    default: Value,
    annotation: Value,
}

#[derive(Clone, PartialEq)]
enum PartialBinding {
    Plain,
    Descriptor,
    BoundPartial(Option<Value>),
    Method(Option<Value>),
}

#[derive(Clone, PartialEq)]
enum InspectValue {
    GenericAlias {
        origin: Value,
        args: Vec<Value>,
        unpacked: bool,
    },
    Partial(PartialBinding, Value, Value, Value),
    BoundFunction(Value, Value),
    Getter(&'static str, Vec<Value>),
    KeyWrapper(Value, std::cell::RefCell<Option<Value>>),
    Parameter(Parameter),
    Kind(usize),
    Signature(Vec<Parameter>, Value),
    Unwrapped(&'static str, &'static str),
    LruDecorator(usize, bool),
    LruWrapper(Value, usize, bool, CacheHandle),
    LruMethod(CacheHandle, usize, &'static str),
    CacheMethod(&'static str, &'static str),
}
fn inspected(v: InspectValue) -> Value {
    Value::Inspect(std::rc::Rc::new(v))
}
fn generic_alias(origin: Value, args: Value) -> Value {
    let args = match args {
        Value::Tuple(items) => items,
        single => vec![single],
    };
    inspected(InspectValue::GenericAlias {
        origin,
        args,
        unpacked: false,
    })
}
impl InspectValue {
    fn class(&self) -> &'static str {
        match self {
            Self::GenericAlias { .. } => "types.GenericAlias",
            Self::Partial(PartialBinding::Descriptor, ..) => "functools.partialmethod",
            Self::Partial(PartialBinding::Method(None), ..) => "function",
            Self::Partial(PartialBinding::Method(Some(_)), ..) => "method",
            Self::Partial(..) => "functools.partial",
            Self::BoundFunction(..) => "method",
            Self::Getter(kind, _) => kind,
            Self::KeyWrapper(..) => "functools.KeyWrapper",
            Self::Parameter(_) => "inspect.Parameter",
            Self::Kind(_) => "inspect._ParameterKind",
            Self::Signature(..) => "inspect.Signature",
            Self::Unwrapped(..) => "function",
            Self::LruDecorator(..) => "function",
            Self::LruWrapper(..) => "functools._lru_cache_wrapper",
            Self::LruMethod(..) | Self::CacheMethod(..) => "builtin_function_or_method",
        }
    }
    fn field(&self, key: &str) -> Option<Value> {
        match (self, key) {
            (Self::KeyWrapper(_, obj), "obj") => Some(obj.borrow().clone().unwrap_or(Value::None)),
            (Self::GenericAlias { origin, .. }, "__origin__") => Some(origin.clone()),
            (Self::GenericAlias { args, .. }, "__args__") => Some(Value::Tuple(args.clone())),
            (Self::GenericAlias { unpacked, .. }, "__unpacked__") => Some(Value::Bool(*unpacked)),
            (
                Self::Partial(
                    PartialBinding::BoundPartial(Some(v)) | PartialBinding::Method(Some(v)),
                    ..,
                ),
                "__self__",
            ) => Some(v.clone()),
            (Self::Partial(PartialBinding::Method(_), ..), "func" | "args" | "keywords") => None,
            (Self::Partial(_, func, _, _), "func") => Some(func.clone()),
            (Self::Partial(_, _, args, _), "args") => Some(args.clone()),
            (Self::Partial(_, _, _, kw), "keywords") => Some(kw.clone()),
            (Self::Parameter(_), "empty") => Some(empty_parameter()),
            (Self::Parameter(_), name) if PARAMETER_KINDS.contains(&name) => PARAMETER_KINDS
                .iter()
                .position(|k| *k == name)
                .map(|i| inspected(Self::Kind(i))),
            (Self::Parameter(p), "name") => Some(Value::text(p.name.into())),
            (Self::Parameter(p), "kind") => Some(inspected(Self::Kind(p.kind))),
            (Self::Parameter(p), "default") => Some(p.default.clone()),
            (Self::Parameter(p), "annotation") => Some(p.annotation.clone()),
            (Self::Kind(i), "name") => Some(Value::text(PARAMETER_KINDS[*i].into())),
            (Self::Kind(i), "value") => Some(Value::Int(i.to_string())),
            (Self::Signature(_, ret), "return_annotation") => Some(ret.clone()),
            (Self::Signature(params, _), "parameters") => {
                let Value::Mapping(_, map) = Value::dictionary(
                    params
                        .iter()
                        .map(|p| (p.name.into(), inspected(Self::Parameter(p.clone()))))
                        .collect(),
                ) else {
                    unreachable!()
                };
                Some(Value::Mapping("mappingproxy", map))
            }
            _ => None,
        }
    }
}
fn annotation_name(value: &Value) -> String {
    match value {
        Value::BuiltinType(name) => name.to_string(),
        _ => value.to_string(),
    }
}
impl std::fmt::Display for Parameter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let prefix = match self.kind {
            2 => "*",
            4 => "**",
            _ => "",
        };
        write!(f, "{prefix}{}", self.name)?;
        if self.annotation != empty_parameter() {
            write!(f, ": {}", annotation_name(&self.annotation))?;
        }
        if self.default != empty_parameter() {
            let separator = if self.annotation == empty_parameter() {
                "="
            } else {
                " = "
            };
            write!(f, "{separator}{}", self.default.format_field(true))?;
        }
        Ok(())
    }
}
impl std::fmt::Display for InspectValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GenericAlias {
                origin,
                args,
                unpacked,
            } => {
                fn name(f: &mut std::fmt::Formatter<'_>, v: &Value) -> std::fmt::Result {
                    match v {
                        Value::BuiltinType(kind) => f.write_str(kind),
                        _ => write_repr(f, v),
                    }
                }
                if *unpacked {
                    f.write_str("*")?;
                }
                name(f, origin)?;
                f.write_str("[")?;
                if args.is_empty() {
                    f.write_str("()")?;
                }
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    name(f, arg)?;
                }
                f.write_str("]")
            }
            Self::Getter(kind, keys) => {
                write!(f, "{kind}(")?;
                for (index, key) in keys.iter().enumerate() {
                    if index != 0 {
                        f.write_str(", ")?;
                    }
                    write_repr(f, key)?;
                }
                f.write_str(")")
            }
            Self::BoundFunction(..) => f.write_str("<bound method>"),
            Self::Partial(..) | Self::KeyWrapper(..) => write!(f, "<{}>", self.class()),
            Self::Parameter(p) => write!(f, "{p}"),
            Self::Kind(i) => f.write_str(PARAMETER_KINDS[*i]),
            Self::Unwrapped(_, name) => write!(f, "<function {name}>"),
            Self::LruDecorator(..) | Self::LruWrapper(..) => write!(f, "<{}>", self.class()),
            Self::LruMethod(_, _, name) | Self::CacheMethod(_, name) => {
                write!(f, "<built-in method {name}>")
            }
            Self::Signature(params, ret) => {
                let mut parts = Vec::new();
                let mut star = false;
                for (i, p) in params.iter().enumerate() {
                    if p.kind == 3 && !star {
                        parts.push("*".into());
                        star = true;
                    }
                    if p.kind == 2 {
                        star = true;
                    }
                    parts.push(p.to_string());
                    if p.kind == 0 && params.get(i + 1).is_none_or(|p| p.kind != 0) {
                        parts.push("/".into());
                    }
                }
                write!(f, "({})", parts.join(", "))?;
                if *ret != empty_parameter() {
                    write!(f, " -> {}", annotation_name(ret))?;
                }
                Ok(())
            }
        }
    }
}
impl State {
    fn coroutine_marker(&self) -> Value {
        self.coroutine_marker
            .get_or_init(|| {
                Value::Object(PlainObject(std::rc::Rc::new(AllocationStamp::capture())))
            })
            .clone()
    }
}
fn inspect_attribute(target: &Value, name: &str, state: &State) -> Result<Option<Value>, PyError> {
    match target.clone().load_attr(name, state) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == "AttributeError" => Ok(None),
        Err(e) => Err(e),
    }
}

fn inspect_unwrap(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let mut values = args
        .bind(
            &["func", "stop"],
            1,
            0,
            vec![None, Some(Value::None)],
            false,
            false,
        )?
        .into_iter();
    let mut current = values.next().unwrap();
    let stop = values.next().unwrap();
    let mut seen = vec![current.clone()];
    loop {
        if UNWRAP_STOPS_AT_CLASS && current.is_class()
            || inspect_attribute(&current, "__wrapped__", state)?.is_none()
        {
            return Ok(current);
        }
        if !matches!(stop, Value::None)
            && stop
                .clone()
                .user_call(state, vec![current.clone()])?
                .truth()
        {
            return Ok(current);
        }
        current = current.load_attr("__wrapped__", state)?;
        if seen.len() >= INSPECT_RECURSION_LIMIT
            || seen
                .iter()
                .any(|old| compare(old.clone(), "is", current.clone()).unwrap_or(false))
        {
            return Err(format!(
                "ValueError: wrapper loop when unwrapping {}",
                seen[0].clone().python_repr(state)?
            )
            .into());
        }
        seen.push(current.clone());
    }
}

// Snapshot names before invoking descriptors or predicates. Either may mutate
// the object, raise, or recursively call getmembers.
fn inspect_member_names(obj: &Value, state: &State) -> Result<Vec<String>, PyError> {
    let class = obj.runtime_type();
    let directory = match obj {
        Value::Module(name) => match lookup_module_field(name, "__dir__", state, false) {
            Ok(hook) => Some(hook),
            Err(err) if err.matches_kind("AttributeError") => None,
            Err(err) => return Err(err),
        },
        Value::DetachedModule(m) => m
            .fields
            .borrow()
            .iter()
            .find(|(key, _)| key.named("__dir__"))
            .map(|(_, value)| value.clone()),
        _ => match class.class_member("__dir__") {
            Some(hook) => Some(obj.clone().bind_member(hook, state)?),
            None => None,
        },
    };
    if let Some(hook) = directory {
        let result = hook.user_call(state, vec![])?;
        let mut names = Vec::new();
        for item in result.checked_iter_in(state)? {
            names.push(string_value(&item?)?.to_owned());
        }
        names.sort();
        return Ok(names);
    }

    let mut names = std::collections::BTreeSet::new();
    let mut keys = |map: &SharedMap| {
        names.extend(map.borrow().iter().filter_map(|(k, _)| match k {
            Value::Str(key) => Some(key.to_string()),
            _ => None,
        }));
    };
    match obj {
        Value::Module(module) => {
            if let Some(Value::Mapping(_, map)) = state.namespaces.borrow().get(module) {
                keys(&map.entries);
            }
            names.extend(frame_exports(module).iter().map(|k| (*k).to_owned()));
        }
        Value::DetachedModule(module) => keys(&module.fields.entries),
        _ => {
            if let Value::Instance(instance) | Value::List(_, Some(instance)) = obj {
                keys(&instance.1);
            }
            let owner = if obj.is_class() { obj } else { &class };
            let bases = owner.class_order()?;
            for base in &bases {
                if let Value::Class(_, fields, _) = base {
                    keys(fields);
                }
            }
            for base in &bases {
                if let Value::BuiltinType(name) = base {
                    names.extend(reflected_type_members(name).iter().map(|k| (*k).to_owned()));
                }
            }
        }
    }
    Ok(names.into_iter().collect())
}

fn inspect_members(obj: &Value, predicate: &Value, state: &State) -> Result<Value, PyError> {
    let names = inspect_member_names(obj, state)?;
    let mut results = Vec::new();
    let mut processed = std::collections::BTreeSet::new();
    for key in names {
        let result = inspect_attribute(obj, &key, state)?;
        let value = match result {
            Some(value) if !processed.contains(&key) => value,
            _ if obj.is_class() => match obj.class_member(&key) {
                Some(value) => value,
                None => continue,
            },
            _ => continue,
        };
        if !predicate.truth()
            || predicate
                .clone()
                .user_call(state, vec![value.clone()])?
                .truth()
        {
            results.push(Value::Tuple(vec![Value::text(key.clone()), value]));
        }
        processed.insert(key);
    }
    Ok(Value::list(results))
}

fn class_attribute_origin(
    order: &[Value],
    key: &str,
    state: &State,
) -> Result<Option<(Value, Value)>, PyError> {
    for base in order {
        let field = match base {
            Value::Class(_, fields, _) => fields
                .borrow()
                .iter()
                .find(|(k, _)| k.named(key))
                .map(|(_, v)| v.clone()),
            Value::BuiltinType(ty) if reflected_type_members(ty).binary_search(&key).is_ok() => {
                inspect_attribute(base, key, state)?
            }
            _ => None,
        };
        if let Some(v) = field {
            return Ok(Some((base.clone(), v)));
        }
    }
    Ok(None)
}

fn getattr_static(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let has_default = args.pos.len() >= 3 || args.keywords.iter().any(|(k, _)| k == "default");
    let values = args.bind(
        &["obj", "attr", "default"],
        3,
        0,
        vec![None, None, Some(Value::None)],
        false,
        false,
    )?;
    let key = string_value(&values[1])?;
    match static_attribute(&values[0], key, state)? {
        Some(value) => Ok(value),
        None if has_default => Ok(values[2].clone()),
        None => Err(PyError::raised(
            Value::BuiltinType("AttributeError").new_exception(vec![values[1].clone()])?,
        )),
    }
}

fn static_attribute(obj: &Value, key: &str, state: &State) -> Result<Option<Value>, PyError> {
    let ty = obj.runtime_type();
    let owner = if obj.is_class() { obj } else { &ty };
    let raw = class_attribute_origin(&owner.class_order()?, key, state)?.map(|(_, field)| field);
    let instance_field = |rows: &SharedMap| {
        rows.borrow()
            .iter()
            .find(|(k, _)| k.named(key))
            .map(|(_, v)| v.clone())
    };
    let dictionary_field = |dict: &Value| match dict {
        Value::Mapping(_, map) => instance_field(&map.entries),
        _ => None,
    };
    let instance = match obj {
        Value::Instance(data) | Value::List(_, Some(data))
            if matches!(
                ty.class_member("__dict__"),
                None | Some(Value::Descriptor(..)) | Some(Value::SlotDescriptor(..))
            ) =>
        {
            instance_field(&data.1)
        }
        Value::Module(name) => match lookup_module_field(name, key, state, false) {
            Ok(value) => Some(value),
            Err(e) if e.matches_kind("AttributeError") => None,
            Err(e) => return Err(e),
        },
        Value::DetachedModule(module) => instance_field(&module.fields.entries),
        Value::Namespace(map) => instance_field(&map.entries),
        Value::Nested(f) => dictionary_field(&f.attributes),
        Value::UserCallable(slot, _, None) => state
            .callables
            .borrow()
            .get(slot)
            .and_then(|attrs| dictionary_field(&attrs.dictionary)),
        _ => None,
    };
    if let Some(value) = instance {
        let data_descriptor = raw.as_ref().is_some_and(|field| match field {
            Value::Descriptor(..)
            | Value::SlotDescriptor(..)
            | Value::MethodDescriptor(_, _, "property" | "readwrite_property") => true,
            _ => {
                let ty = field.runtime_type();
                ty.class_member("__get__").is_some() && ty.class_member("__set__").is_some()
            }
        });
        if !data_descriptor {
            return Ok(Some(value));
        }
    }
    if raw.is_some() {
        return Ok(raw);
    }
    if obj.is_class() {
        return Ok(class_attribute_origin(&ty.class_order()?, key, state)?.map(|(_, field)| field));
    }
    Ok(None)
}

fn classify_members(cls: &Value, isroutine: &Value, state: &State) -> Result<Value, PyError> {
    if !cls.is_class() {
        return Err("AttributeError: object has no __mro__".into());
    }
    let order = cls.class_order()?;
    let mut rows = Vec::new();
    for key in inspect_member_names(cls, state)? {
        let Some((owner, raw)) = class_attribute_origin(&order, &key, state)? else {
            continue;
        };
        let (kind, value) = match &raw {
            Value::MethodDescriptor(_, _, "classmethod" | "classmethod_descriptor") => {
                ("class method", raw)
            }
            Value::MethodDescriptor(_, _, "staticmethod" | "builtin_function_or_method") => {
                ("static method", raw)
            }
            Value::MethodDescriptor(_, _, "property" | "readwrite_property") => ("property", raw),
            _ => {
                let visible = if key == "__dict__" {
                    None
                } else {
                    match cls.clone().load_attr(&key, state) {
                        Ok(v) => Some(v),
                        Err(e) if e.matches_kind("Exception") => None,
                        Err(e) => return Err(e),
                    }
                };
                let value = visible.unwrap_or(raw);
                let routine = isroutine
                    .clone()
                    .user_call(state, vec![value.clone()])?
                    .truth();
                (if routine { "method" } else { "data" }, value)
            }
        };
        rows.push(Value::Record(
            "inspect.Attribute",
            vec![Value::text(key), Value::text(kind.into()), owner, value],
        ));
    }
    Ok(Value::list(rows))
}

fn inspect_value(state: &State, op: &str, args: Vec<Value>) -> Result<Value, PyError> {
    match (op, args.as_slice()) {
        ("@inspect.frame_info", [Value::Frame(f), filename, lines, index]) => {
            let line = Value::Int(f.line.get().to_string());
            let position = f.position.get().map_or_else(
                || vec![line.clone(), Value::None, Value::None, Value::None],
                |span| span.iter().map(|v| Value::Int(v.to_string())).collect(),
            );
            Ok(Value::Record(
                "inspect.FrameInfo",
                vec![
                    Value::Frame(f.clone()),
                    filename.clone(),
                    line,
                    Value::text(f.code.name.into()),
                    lines.clone(),
                    index.clone(),
                    Value::Record("dis.Positions", position),
                ],
            ))
        }
        ("@inspect.classify", [cls, predicate]) => classify_members(cls, predicate, state),
        ("@inspect.members", [object, predicate]) => inspect_members(object, predicate, state),
        ("@inspect.isframe", [v]) => Ok(Value::Bool(matches!(v, Value::Frame(_)))),
        ("@inspect.ismodule", [v]) => Ok(Value::Bool(matches!(
            v,
            Value::Module(_) | Value::DetachedModule(_)
        ))),
        ("@inspect.source_location", [v]) => {
            let code = match v {
                Value::UserCallable(slot, _, _) | Value::MethodDescriptor(slot, _, _) => {
                    compiled_code(slot)
                }
                Value::Nested(f) => Some(f.info),
                Value::Frame(f) => Some(f.code),
                Value::ExceptionTrace(tb) => Some(tb.frame.code),
                Value::Code(c) => Some(*c),
                _ => None,
            };
            let (file, first) = if let Some(code) = code {
                (state.code_filename(code), code.first_line)
            } else if let Value::Module(m) = v {
                let file = module_field(m, "__file__", state)
                    .map_err(|_| format!("TypeError: {v} is a built-in module"))?;
                (file, 1)
            } else if let Value::Class(name, ..) = v {
                let (file, line) =
                    class_location(name).ok_or("OSError: could not find class definition")?;
                (Value::text(file.into()), line)
            } else if matches!(v, Value::BuiltinType(_)) {
                return Err(format!("TypeError: {v} is a built-in class").into());
            } else {
                return Err(format!("TypeError: module, class, method, function, traceback, frame, or code object was expected, got {}",v.type_name()).into());
            };
            Ok(Value::Tuple(vec![
                file,
                Value::Int(first.saturating_sub(1).to_string()),
            ]))
        }
        ("@inspect._is_coroutine_mark", []) => Ok(state.coroutine_marker()),
        ("@inspect.markcoroutinefunction", [value]) => {
            let func =
                inspect_attribute(value, "__func__", state)?.unwrap_or_else(|| value.clone());
            func.set_attr("_is_coroutine_marker", state.coroutine_marker(), state)?;
            Ok(func)
        }
        ("@inspect.isfunction", [v]) => Ok(Value::Bool(match v {
            Value::Nested(_) => true,
            Value::UserCallable(slot, _, None) => {
                cache_size(slot).is_none()
                    && (callable_info(slot).is_some()
                        || slot.starts_with("@inspect.")
                        || slot.starts_with("@traceback."))
            }
            Value::Inspect(inner) => matches!(inner.as_ref(), InspectValue::Unwrapped(..)),
            _ => false,
        })),
        ("@inspect.isawaitable", [value]) => Ok(Value::Bool(
            matches!(value, Value::Coroutine(c) if c.kind != "async_generator")
                || value
                    .runtime_type()
                    .class_member("__await__")
                    .is_some_and(|method| !matches!(method, Value::None)),
        )),
        ("@inspect.iscoroutine", [value]) => Ok(Value::Bool(
            matches!(value, Value::Coroutine(c) if c.kind == "coroutine"),
        )),
        ("@inspect.isasyncgenfunction" | "@inspect.iscoroutinefunction", [value]) => {
            let mut target = value;
            while let Value::Inspect(wrapper) = target {
                let InspectValue::Partial(
                    PartialBinding::Plain | PartialBinding::BoundPartial(_),
                    inner,
                    _,
                    _,
                ) = wrapper.as_ref()
                else {
                    break;
                };
                target = inner;
            }
            let code = match target {
                Value::UserCallable(slot, _, _) if cache_size(slot).is_none() => {
                    compiled_code(slot)
                }
                Value::Nested(f) => Some(f.info),
                Value::MethodDescriptor(slot, _, "function" | "classmethod" | "staticmethod") => {
                    compiled_code(slot)
                }
                Value::Instance(_) if target.callable() => {
                    let name = inspect_attribute(target, "__name__", state)?;
                    let code = inspect_attribute(target, "__code__", state)?;
                    let defaults = inspect_attribute(target, "__defaults__", state)?;
                    let kwdefaults = inspect_attribute(target, "__kwdefaults__", state)?;
                    let annotations = inspect_attribute(target, "__annotations__", state)?;
                    match code {
                        Some(Value::Code(c))
                            if matches!(name, Some(Value::Str(_)))
                                && matches!(defaults, Some(Value::None | Value::Tuple(_)))
                                && matches!(
                                    kwdefaults,
                                    Some(Value::None | Value::Mapping("dict", _))
                                )
                                && matches!(
                                    annotations,
                                    None | Some(Value::None | Value::Mapping("dict", _))
                                ) =>
                        {
                            Some(c)
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            if op == "@inspect.isasyncgenfunction" {
                return Ok(Value::Bool(code.is_some_and(|c| c.flags & 512 != 0)));
            }
            if code.is_some_and(|c| c.flags & 128 != 0) {
                return Ok(Value::Bool(true));
            }
            let marked = if HAS_TYPE_PARAMS {
                inspect_attribute(target, "_is_coroutine_marker", state)?
                    .is_some_and(|v| v == state.coroutine_marker())
            } else {
                false
            };
            Ok(Value::Bool(marked))
        }
        ("@inspect.ismethod", [v]) => {
            Ok(Value::Bool(matches!(v, Value::UserCallable(_, _, Some(_)))))
        }
        ("@inspect.signature", [Value::Inspect(v)])
            if matches!(v.as_ref(), InspectValue::Unwrapped(..)) =>
        {
            let InspectValue::Unwrapped(slot, name) = v.as_ref() else {
                unreachable!()
            };
            inspect_value(state, op, vec![Value::UserCallable(slot, name, None)])
        }
        ("@inspect.signature", [Value::UserCallable(slot, _, receiver)]) => {
            let mut original = *slot;
            let mut seen = std::collections::BTreeSet::new();
            loop {
                if !seen.insert(original) {
                    return Err("ValueError: wrapper loop when unwrapping".into());
                }
                let target = state
                    .callables
                    .borrow()
                    .get(original)
                    .map(|attrs| attrs.dictionary.clone());
                let next = target.and_then(|d| d.index(Value::text("__wrapped__".into())).ok());
                match next {
                    Some(Value::UserCallable(inner, _, None)) => original = inner,
                    Some(_) => {
                        return Err("UnsupportedOperation: signature for wrapped target".into())
                    }
                    None => break,
                }
            }
            let (mut params, mut ret) =
                signature_parts(original, state)?.ok_or("ValueError: no signature for callable")?;
            if let Some(attrs) = state.callables.borrow().get(original) {
                if let Some(annotations) = attrs.special.get("__annotations__") {
                    let annotation = |name: &str| {
                        annotations
                            .clone()
                            .index(Value::text(name.into()))
                            .unwrap_or_else(|_| empty_parameter())
                    };
                    for p in &mut params {
                        p.annotation = annotation(p.name);
                    }
                    ret = annotation("return");
                }
            }
            if receiver.is_some() {
                match params.first().map(|p| p.kind) {
                    Some(0 | 1) => {
                        params.remove(0);
                    }
                    Some(2) => (),
                    _ => return Err("ValueError: invalid method signature".into()),
                }
            }
            Ok(inspected(InspectValue::Signature(params, ret)))
        }
        ("@inspect.signature", [_]) => Err(
            "UnsupportedOperation: signature requires a compiled function or bound method".into(),
        ),
        ("@parameter.empty", []) => Ok(empty_parameter()),
        ("@inspect.Parameter", []) => Ok(Value::BuiltinType("inspect.Parameter")),
        ("@inspect.Signature", []) => Ok(Value::BuiltinType("inspect.Signature")),
        (_, []) => PARAMETER_KINDS
            .iter()
            .position(|v| Some(*v) == op.strip_prefix("@parameter."))
            .map(|i| inspected(InspectValue::Kind(i)))
            .ok_or_else(|| "TypeError: unknown parameter kind".into()),
        _ => Err("TypeError: invalid inspection arguments".into()),
    }
}

#[derive(Clone, Default)]
struct CacheHandle(std::rc::Rc<std::cell::RefCell<LruCache>>);
impl PartialEq for CacheHandle {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}
fn make_lru_cache(args: CallArgs) -> Result<Value, PyError> {
    let values = args.bind(
        &["maxsize", "typed"],
        2,
        0,
        vec![Some(Value::Int("128".into())), Some(Value::Bool(false))],
        false,
        false,
    )?;
    let typed = values[1].truth();
    let limit = match &values[0] {
        Value::None => usize::MAX,
        v if v.number().is_some() => {
            let n = v.number().unwrap();
            if n.starts_with('-') {
                0
            } else {
                n.parse::<isize>()
                    .map_err(|_| "OverflowError: maxsize is too large")? as usize
            }
        }
        f if f.callable() => {
            return Ok(inspected(InspectValue::LruWrapper(
                f.clone(),
                128,
                typed,
                Default::default(),
            )))
        }
        _ => {
            return Err(
                "TypeError: Expected first argument to be an integer, a callable, or None".into(),
            )
        }
    };
    Ok(inspected(InspectValue::LruDecorator(limit, typed)))
}

#[derive(Default)]
struct LruCache {
    entries: std::collections::VecDeque<(CallArgs, Value)>,
    hits: usize,
    misses: usize,
}
impl CallArgs {
    fn same_cache_key(&self, other: &Self, typed: bool) -> bool {
        // CPython uses the bare object for a single exact int or str argument.
        if let ([a], [b], [], []) = (
            self.pos.as_slice(),
            other.pos.as_slice(),
            self.keywords.as_slice(),
            other.keywords.as_slice(),
        ) {
            if matches!(a, Value::Int(_)) != matches!(b, Value::Int(_)) {
                return false;
            }
        }
        let same = |a: &Value, b: &Value| {
            (!typed || equal(&a.runtime_type(), &b.runtime_type())) && equal(a, b)
        };
        self.pos.len() == other.pos.len()
            && self.keywords.len() == other.keywords.len()
            && self.pos.iter().zip(&other.pos).all(|(a, b)| same(a, b))
            && self
                .keywords
                .iter()
                .zip(&other.keywords)
                .all(|((a, x), (b, y))| a == b && same(x, y))
    }
}
fn dispatch_callable(slot: &'static str, state: &State, args: CallArgs) -> Result<Value, PyError> {
    let Some(limit) = cache_size(slot) else {
        return uncached_dispatch(slot, state, args);
    };
    let cache = state.caches.borrow_mut().entry(slot).or_default().clone();
    cached_call(&cache, limit, false, args, |args| {
        uncached_dispatch(slot, state, args)
    })
}
fn cached_call(
    cache: &CacheHandle,
    limit: usize,
    typed: bool,
    args: CallArgs,
    call: impl FnOnce(CallArgs) -> Result<Value, PyError>,
) -> Result<Value, PyError> {
    if limit > 0
        && !args
            .pos
            .iter()
            .chain(args.keywords.iter().map(|(_, v)| v))
            .all(Value::hashable)
    {
        return Err("TypeError: unhashable cache argument".into());
    }
    {
        let mut cache = cache.0.borrow_mut();
        if let Some(i) = cache
            .entries
            .iter()
            .position(|(k, _)| k.same_cache_key(&args, typed))
        {
            let pair = cache.entries.remove(i).unwrap();
            let result = pair.1.clone();
            cache.entries.push_back(pair);
            cache.hits += 1;
            return Ok(result);
        }
        cache.misses += 1;
    }
    if limit == 0 {
        return call(args);
    }
    let result = call(args.clone())?;
    let mut cache = cache.0.borrow_mut();
    if !cache
        .entries
        .iter()
        .any(|(key, _)| key.same_cache_key(&args, typed))
    {
        if cache.entries.len() == limit {
            cache.entries.pop_front();
        }
        cache.entries.push_back((args, result.clone()));
    }
    Ok(result)
}

impl CacheHandle {
    fn method(&self, method: &str, limit: usize) -> Value {
        if method == "cache_clear" {
            *self.0.borrow_mut() = Default::default();
            return Value::None;
        }
        let cache = self.0.borrow();
        let integer = |n: usize| Value::Int(n.to_string());
        Value::Record(
            "CacheInfo",
            vec![
                integer(cache.hits),
                integer(cache.misses),
                if limit == usize::MAX {
                    Value::None
                } else {
                    integer(limit)
                },
                integer(cache.entries.len()),
            ],
        )
    }
}
