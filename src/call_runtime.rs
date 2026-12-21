// Arguments are evaluated at the call site, before binding to the Python signature.
#[derive(Default, Clone)]
struct CallArgs {
    pos: Vec<Value>,
    keywords: Vec<(String, Value)>,
}
impl CallArgs {
    fn extend(&mut self, source: Value) -> Result<(), String> {
        for value in source.checked_iter()? {
            self.pos.push(value?);
        }
        Ok(())
    }
    fn keyword(&mut self, key: String, value: Value) -> Result<(), String> {
        if self.keywords.iter().any(|(name, _)| name == &key) {
            return Err(format!(
                "TypeError: multiple values for keyword argument '{key}'"
            ));
        }
        self.keywords.push((key, value));
        Ok(())
    }
    fn merge(&mut self, source: Value) -> Result<(), String> {
        let Value::Mapping("dict" | "mappingproxy", items) = source else {
            return Err("TypeError: argument after ** must be a mapping".into());
        };
        for (key, value) in items.borrow().iter() {
            let Value::Str(name) = key else {
                return Err("TypeError: keywords must be strings".into());
            };
            self.keyword(name.to_string(), value.clone())?;
        }
        Ok(())
    }
    fn apply_prefix(self, prefix: &[Value], saved: &Value) -> Result<Self, String> {
        let mut bound = Self {
            pos: prefix.to_vec(),
            keywords: Vec::new(),
        };
        bound.pos.extend(self.pos);
        bound.merge(saved.clone())?;
        for (name, value) in self.keywords {
            if let Some((_, old)) = bound.keywords.iter_mut().find(|(k, _)| k == &name) {
                *old = value;
            } else {
                bound.keywords.push((name, value));
            }
        }
        Ok(bound)
    }
    fn bind(
        self,
        names: &[&str],
        positional: usize,
        positional_only: usize,
        defaults: Vec<Option<Value>>,
        varargs: bool,
        kwargs: bool,
    ) -> Result<Vec<Value>, String> {
        let mut slots = vec![None; names.len()];
        let mut args = self.pos.into_iter();
        for slot in &mut slots[..positional] {
            *slot = args.next();
        }
        if !varargs && args.len() > 0 {
            return Err("TypeError: too many positional arguments".into());
        }
        let mut extra = Vec::new();
        for (name, value) in self.keywords {
            if let Some(index) = names[positional_only..].iter().position(|s| *s == name) {
                if slots[positional_only + index].replace(value).is_some() {
                    return Err(format!("TypeError: multiple values for argument '{name}'"));
                }
            } else if kwargs {
                extra.push((name, value));
            } else {
                return Err(format!("TypeError: unexpected keyword argument '{name}'"));
            }
        }
        let mut bound = Vec::with_capacity(names.len() + 2);
        for ((slot, default), name) in slots.into_iter().zip(defaults).zip(names) {
            bound.push(
                slot.or(default)
                    .ok_or_else(|| format!("TypeError: missing argument '{name}'"))?,
            );
        }
        if varargs {
            bound.push(Value::Tuple(args.collect()));
        }
        if kwargs {
            bound.push(Value::dictionary(extra));
        }
        Ok(bound)
    }
}
impl Value {
    fn call_packed(self, state: &State, mut args: CallArgs) -> Result<Value, PyError> {
        match self {
            Self::UserCallable(op @ ("@property_set" | "@property_get"), _, Some(receiver)) => {
                let Self::MethodDescriptor(
                    getter,
                    name,
                    kind @ ("property" | "readwrite_property"),
                ) = receiver.value()
                else {
                    unreachable!()
                };
                if !args.keywords.is_empty() {
                    return Err("TypeError: property descriptor takes positional arguments".into());
                }
                match (op, args.pos.as_slice()) {
                    ("@property_set", [obj, value]) => {
                        let setter = property_setter(getter, kind).ok_or_else(|| {
                            format!("AttributeError: property {name} has no setter")
                        })?;
                        dispatch_method(setter, state, vec![obj.clone(), value.clone()])?;
                        Ok(Self::None)
                    }
                    ("@property_get", [Self::None, _]) => Ok(receiver.value()),
                    ("@property_get", [obj] | [obj, _]) => {
                        dispatch_method(getter, state, vec![obj.clone()])
                    }
                    _ => Err("TypeError: invalid property arguments".into()),
                }
            }
            Self::MethodDescriptor("int", "__add__", _)
            | Self::MethodDescriptor("list", "append", _) => {
                let [receiver, other] = args.pos.as_slice() else {
                    return Err("TypeError: descriptor requires two arguments".into());
                };
                if !args.keywords.is_empty() {
                    return Err("TypeError: descriptor takes no keyword arguments".into());
                }
                if matches!(self, Self::MethodDescriptor("list", ..)) {
                    if !matches!(receiver, Self::List(..)) {
                        return Err("TypeError: append requires a list".into());
                    }
                    return Ok(receiver.append(other.clone())?);
                }
                let a = receiver
                    .number()
                    .ok_or("TypeError: __add__ requires an int")?;
                return Ok(other
                    .number()
                    .map_or(Self::NotImplemented, |b| Self::Int(integer_add(a, b))));
            }
            Self::MethodDescriptor(owner, "__repr__", "wrapper_descriptor") => {
                let [receiver] = args.pos.as_slice() else {
                    return Err("TypeError: __repr__ requires one argument".into());
                };
                if !args.keywords.is_empty()
                    || !receiver
                        .runtime_type()
                        .subclass(&Self::BuiltinType(owner))?
                {
                    return Err(format!("TypeError: descriptor '__repr__' requires a '{owner}' object but received a '{}'", receiver.type_name()).into());
                }
                let text = match (owner, receiver) {
                    ("int", v) => v
                        .number()
                        .ok_or("TypeError: expected an integer")?
                        .to_owned(),
                    ("dict", Self::Mapping(_, rows)) => {
                        Self::Mapping("dict", rows.clone()).format_field(true)
                    }
                    _ => receiver.format_field(true),
                };
                Ok(Self::text(text))
            }
            Self::MethodDescriptor("@object_compare", name, _) => {
                let [left, right]: [Value; 2] = args
                    .pos
                    .try_into()
                    .map_err(|_| "TypeError: comparison requires two arguments")?;
                if !args.keywords.is_empty() {
                    return Err("TypeError: comparison takes no keywords".into());
                }
                if name == "__eq__" && compare(left.clone(), "is", right.clone())? {
                    return Ok(Self::Bool(true));
                }
                if name == "__ne__" {
                    if let Some(method) = left.runtime_type().class_member("__eq__") {
                        let result = left
                            .bind_member(method, state)?
                            .user_call(state, vec![right])?;
                        if !matches!(result, Self::NotImplemented) {
                            return Ok(Self::Bool(!result.truth()));
                        }
                    } else if compare(left, "is", right)? {
                        return Ok(Self::Bool(false));
                    }
                }
                Ok(Self::NotImplemented)
            }
            Self::UserCallable("@dict_fromkeys", _, _) => {
                if !args.keywords.is_empty() || !(1..=2).contains(&args.pos.len()) {
                    return Err(
                        "TypeError: fromkeys expects one or two positional arguments".into(),
                    );
                }
                let mut values = args.pos.into_iter();
                let source = values.next().unwrap().checked_iter()?;
                let default = values.next().unwrap_or(Self::None);
                let result = Self::dictionary(vec![]);
                for key in source {
                    result.clone().store_item(key?, default.clone())?;
                }
                Ok(result)
            }
            Self::MethodDescriptor(
                slot @ ("@bytearray_copy" | "@list_copy" | "@set_copy" | "@dict_copy"),
                _,
                _,
            )
            | Self::UserCallable(
                slot @ ("@bytearray_copy" | "@list_copy" | "@set_copy" | "@dict_copy"),
                _,
                _,
            ) => {
                let receiver = match self {
                    Self::UserCallable(_, _, Some(r)) if args.pos.is_empty() => r.value(),
                    Self::MethodDescriptor(..) if args.pos.len() == 1 => args.pos.remove(0),
                    _ => return Err("TypeError: invalid number of arguments to copy".into()),
                };
                if !args.keywords.is_empty()
                    || !matches!(
                        (slot, &receiver),
                        ("@bytearray_copy", Self::ByteArray(_))
                            | ("@list_copy", Self::List(_, _))
                            | ("@set_copy", Self::Set(false, _))
                            | ("@dict_copy", Self::Mapping("dict", _))
                    )
                {
                    return Err("TypeError: invalid arguments to copy descriptor".into());
                }
                Ok(receiver.method("copy", vec![])?)
            }
            Self::MethodDescriptor("@object_getattribute", _, _) => {
                let [receiver, key] = args.pos.as_slice() else {
                    return Err("TypeError: object.__getattribute__ requires two arguments".into());
                };
                if !args.keywords.is_empty() {
                    return Err(
                        "TypeError: wrapper __getattribute__() takes no keyword arguments".into(),
                    );
                }
                let Self::Str(key) = key else {
                    return Err(format!(
                        "TypeError: attribute name must be string, not '{}'",
                        key.type_name()
                    )
                    .into());
                };
                if let Self::Module(name) = receiver {
                    if key.as_ref() != "__class__" {
                        return lookup_module_field(name, key, state, false);
                    }
                }
                receiver.clone().object_getattribute(key, state)
            }
            Self::MethodDescriptor("@object_setattr", _, _) => {
                let [receiver, key, value] = args.pos.as_slice() else {
                    return Err(
                        "TypeError: object.__setattr__ requires three positional arguments".into(),
                    );
                };
                if !args.keywords.is_empty() {
                    return Err(
                        "TypeError: wrapper __setattr__() takes no keyword arguments".into(),
                    );
                }
                let Self::Str(key) = key else {
                    return Err(format!(
                        "TypeError: attribute name must be string, not '{}'",
                        key.type_name()
                    )
                    .into());
                };
                if matches!(receiver, Self::Class(..) | Self::BuiltinType(_)) {
                    return Err("TypeError: can't apply this __setattr__ to type object".into());
                }
                receiver.object_setattr(key, value.clone(), state)?;
                Ok(Self::None)
            }
            Self::MethodDescriptor("@object_new", _, _) => {
                if args.pos.is_empty() {
                    return Err("TypeError: object.__new__ requires a type".into());
                }
                let class = args.pos.remove(0);
                if (!args.pos.is_empty() || !args.keywords.is_empty())
                    && class.class_member("__init__").is_none()
                {
                    return Err("TypeError: object.__new__ takes exactly one argument".into());
                }
                return match class {
                    Self::BuiltinType("object") => class.call_packed(state, CallArgs::default()),
                    Self::Class(..) => Ok(class.new_instance(state)?),
                    _ => Err("TypeError: object.__new__ requires an ordinary class".into()),
                };
            }
            Self::MethodDescriptor("@object_getstate", _, _)
            | Self::UserCallable("@object_getstate", _, _) => {
                let receiver = match self {
                    Self::UserCallable(_, _, Some(r)) if args.pos.is_empty() => r.value(),
                    Self::MethodDescriptor(..) if args.pos.len() == 1 => args.pos.remove(0),
                    _ => {
                        return Err("TypeError: invalid number of arguments to __getstate__".into())
                    }
                };
                if !args.keywords.is_empty() {
                    return Err("TypeError: __getstate__ takes no keywords".into());
                }
                match receiver {
                    Self::Instance(obj) if !obj.4.borrow().is_empty() => {
                        let dict = if obj.1.borrow().is_empty() {
                            Self::None
                        } else {
                            Self::Mapping("dict", MapHandle::owned_by(&obj))
                        };
                        let slots = Self::dictionary(
                            obj.4
                                .borrow()
                                .iter()
                                .map(|(key, v)| (key.rsplit_once(':').unwrap().1.into(), v.clone()))
                                .collect(),
                        );
                        Ok(Self::Tuple(vec![dict, slots]))
                    }
                    Self::Instance(obj) if !obj.1.borrow().is_empty() => {
                        Ok(Self::Mapping("dict", MapHandle::owned_by(&obj)))
                    }
                    Self::Instance(_) | Self::Object(_) => Ok(Self::None),
                    _ => Err("UnsupportedOperation: default state for this receiver".into()),
                }
            }
            Self::MethodDescriptor("@int_new", _, _) => {
                if !matches!(args.pos.first(), Some(Self::BuiltinType("int")))
                    || !args.keywords.is_empty()
                {
                    return Err("TypeError: expected int as the first argument".into());
                }
                match args.pos.len() {
                    1 => Ok(Self::Int("0".into())),
                    2 => Ok(args.pos.pop().unwrap().decimal_int(state)?),
                    _ => Err("UnsupportedOperation: explicit integer base".into()),
                }
            }
            Self::MethodDescriptor("@object_init", _, _) => {
                if args.pos.len() != 1 || !args.keywords.is_empty() {
                    return Err("TypeError: object.__init__ requires a receiver".into());
                }
                Ok(Self::None)
            }
            Self::MethodDescriptor("@list_sort", _, _)
            | Self::UserCallable("@list_sort", _, Some(_)) => {
                let receiver = match self {
                    Self::UserCallable(_, _, Some(r)) => r.value(),
                    _ if !args.pos.is_empty() => args.pos.remove(0),
                    _ => return Err("TypeError: list.sort needs a list".into()),
                };
                let options = args.bind(
                    &["key", "reverse"],
                    0,
                    0,
                    vec![Some(Self::None), Some(Self::Bool(false))],
                    false,
                    false,
                )?;
                sort_list(receiver, &options[0], &options[1], state)
            }
            Self::UserCallable("@text_method", name, Some(receiver)) => {
                if !args.keywords.is_empty() {
                    return Err("TypeError: text method takes no keywords".into());
                }
                state.text_method(receiver.value(), name, args.pos)
            }
            Self::UserCallable("@poll_method", name, Some(receiver)) => {
                let Self::Poll(p) = receiver.value() else {
                    unreachable!()
                };
                p.call(name, state, args)
            }
            Self::UserCallable("@lock_method", name, Some(receiver)) => {
                let Self::Lock(lock) = receiver.value() else {
                    unreachable!()
                };
                lock.call(name, args)
            }
            Self::UserCallable(
                "@deque_method" | "@stream_method" | "@stringio_method",
                name,
                Some(receiver),
            ) => {
                if !args.keywords.is_empty() {
                    return Err("TypeError: method takes no keywords".into());
                }
                Ok(receiver.value().method(name, args.pos)?)
            }
            Self::BuiltinType(
                kind @ ("_contextvars.Context" | "_contextvars.ContextVar" | "_contextvars.Token"),
            ) => context_factory(&kind[13..], state, args),
            Self::UserCallable("@context_method", method, Some(receiver)) => {
                let Self::Contextual(c) = receiver.value() else {
                    unreachable!()
                };
                c.method(state, method, args)
            }
            Self::UserCallable("@frame.clear", _, Some(receiver)) => {
                args.bind(&[], 0, 0, vec![], false, false)?;
                let Self::Frame(frame) = receiver.value() else {
                    unreachable!()
                };
                frame.clear()
            }
            Self::UserCallable("@coroutine_method", name, Some(receiver)) => {
                let Self::Coroutine(coro) = receiver.value() else {
                    unreachable!()
                };
                coro.method(name, state, args)
            }
            Self::UserCallable("@iter_next", _, Some(receiver)) => {
                if !args.pos.is_empty() || !args.keywords.is_empty() {
                    return Err("TypeError: __next__ takes no arguments".into());
                }
                receiver.value().next_python_item(None)
            }
            Self::UserCallable("@object_str", _, Some(receiver)) => {
                if !args.pos.is_empty() || !args.keywords.is_empty() {
                    return Err("TypeError: __str__ takes no arguments".into());
                }
                Ok(Self::text(receiver.value().python_repr(state)?))
            }
            Self::BuiltinType(kind @ ("map" | "filter")) => transform_iter(state, kind, args),
            Self::MethodDescriptor("@subclasses", _, _)
            | Self::UserCallable("@subclasses", _, _) => {
                if let Self::UserCallable(_, _, Some(receiver)) = self {
                    args.pos.insert(0, receiver.value());
                }
                let [owner] = args.pos.as_slice() else {
                    return Err("TypeError: __subclasses__ requires a type".into());
                };
                if !args.keywords.is_empty() || !owner.is_class() {
                    return Err("TypeError: invalid __subclasses__ receiver or arguments".into());
                }
                let mut result = vec![];
                if let Value::BuiltinType(name) = owner {
                    result.extend(
                        intrinsic_subclasses(name)
                            .iter()
                            .map(|name| Value::BuiltinType(name)),
                    );
                }
                for entry in state.subclasses.borrow().iter() {
                    if let (Some(fields), Some(bases)) =
                        (entry.fields.upgrade(), entry.bases.upgrade())
                    {
                        let cls = Value::Class(entry.name.clone(), fields, bases);
                        if cls.direct_bases().iter().any(|base| equal(base, owner)) {
                            result.push(cls);
                        }
                    }
                }
                Ok(Value::list(result))
            }
            Self::MethodDescriptor("@str_method", name, _) => {
                if !args.keywords.is_empty()
                    || args.pos.is_empty()
                    || !matches!(args.pos.first(), Some(Value::Str(_)))
                {
                    return Err(format!("TypeError: {name} requires a string receiver").into());
                }
                let text = args.pos.remove(0);
                state.text_method(text, name, args.pos)
            }
            Self::MethodDescriptor("@str_capitalize", _, _) => {
                if args.pos.len() != 1 || !args.keywords.is_empty() {
                    return Err("TypeError: capitalize requires a string receiver".into());
                }
                Ok(args.pos.pop().unwrap().capitalize_string()?)
            }
            Self::MethodDescriptor("@str_join", _, _) => {
                let [sep, values]: [Value; 2] = args
                    .pos
                    .try_into()
                    .map_err(|_| "TypeError: str.join requires two arguments")?;
                if !matches!(sep, Self::Str(_)) || !args.keywords.is_empty() {
                    return Err("TypeError: invalid arguments to str.join".into());
                }
                Ok(sep.method("join", vec![values])?)
            }
            Self::Instance(ref obj) => {
                let method = obj.0.class_member("__call__").ok_or_else(|| {
                    format!("TypeError: '{}' object is not callable", self.type_name())
                })?;
                self.bind_member(method, state)?.call_packed(state, args)
            }
            Self::UserCallable("@type_prepare", _, Some(_)) => Ok(Self::dictionary(Vec::new())),
            Self::BuiltinType("_tokenize.TokenizerIter") => native_tokenizer::create(args),
            Self::BuiltinType("itertools.product") => cartesian_product(state, args),
            Self::BuiltinType("itertools.permutations") => permutations(state, args),
            Self::BuiltinType("itertools.zip_longest") => zip_longest(state, args),
            Self::BuiltinType("itertools.accumulate") => accumulate(state, args),
            Self::BuiltinType("itertools.filterfalse") => filter_false(state, args),
            Self::BuiltinType("itertools.islice") => islice(state, args),
            Self::BuiltinType("itertools.count") => {
                let bound = args.bind(
                    &["start", "step"],
                    2,
                    0,
                    vec![Some(Self::Int("0".into())), Some(Self::Int("1".into()))],
                    false,
                    false,
                )?;
                let [mut current, step]: [Value; 2] =
                    bound.try_into().unwrap_or_else(|_| unreachable!());
                if [&current, &step]
                    .iter()
                    .any(|v| v.number().is_none() && !matches!(v, Value::Float(_)))
                {
                    return Err("TypeError: a number is required".into());
                }
                if let Self::Bool(start) = current {
                    if step.number() == Some("1") {
                        current = Self::Int(i32::from(start).to_string());
                    }
                }
                Ok(Self::lazy_iterator(
                    "count",
                    Box::new(std::iter::from_fn(move || {
                        let result = current.clone();
                        match current.clone().add(step.clone()) {
                            Ok(next) => {
                                current = next;
                                Some(Ok(result))
                            }
                            Err(error) => Some(Err(error)),
                        }
                    })),
                ))
            }
            Self::BuiltinType("weakref.ReferenceType") => WeakReference::create(state, args),
            Self::WeakRef(r) => {
                if !args.pos.is_empty() || !args.keywords.is_empty() {
                    return Err("TypeError: weakref expected no arguments".into());
                }
                Ok(r.target.upgrade().unwrap_or(Value::None))
            }
            Self::Nested(f) => (f.code)(state, &f, args),
            Self::BuiltinType(kind @ ("bytes" | "bytearray")) => {
                if !args.keywords.is_empty() || args.pos.len() > 1 {
                    return Err(format!("UnsupportedOperation: {kind} encoding arguments").into());
                }
                let mut bytes = Vec::new();
                if let Some(value) = args.pos.pop() {
                    if let Some(n) = value.number() {
                        if n.starts_with('-') {
                            return Err("ValueError: negative count".into());
                        }
                        let size = n
                            .parse::<usize>()
                            .map_err(|_| "OverflowError: bytearray length too large")?;
                        bytes
                            .try_reserve_exact(size)
                            .map_err(|_| "MemoryError: bytearray allocation failed")?;
                        bytes.resize(size, 0);
                    } else {
                        if kind == "bytes"
                            && value.runtime_type().class_member("__bytes__").is_some()
                        {
                            let converted = value.item_method("__bytes__", state, vec![])?;
                            return if matches!(converted, Self::Bytes(_)) {
                                Ok(converted)
                            } else {
                                Err("TypeError: __bytes__ returned non-bytes".into())
                            };
                        }
                        if matches!(value, Self::Str(_)) {
                            return Err("TypeError: string argument without an encoding".into());
                        }
                        for item in value.iter_values()? {
                            bytes.push(item.byte_value()?);
                        }
                    }
                }
                if kind == "bytes" {
                    return Ok(Self::Bytes(bytes));
                }
                Ok(Self::ByteArray(std::rc::Rc::new(std::cell::RefCell::new(
                    bytes,
                ))))
            }
            Self::BuiltinType("cell") => {
                if !args.keywords.is_empty() || args.pos.len() > 1 {
                    return Err("TypeError: cell accepts at most one positional argument".into());
                }
                Ok(Self::Cell(std::rc::Rc::new(std::cell::RefCell::new(
                    args.pos.pop(),
                ))))
            }
            Self::BuiltinType("types.SimpleNamespace") => {
                if args.pos.len() > usize::from(NAMESPACE_POSITIONAL) {
                    return Err(
                        "TypeError: invalid positional arguments for SimpleNamespace".into(),
                    );
                }
                let values = Self::BuiltinType("dict").call_packed(state, args)?;
                let Self::Mapping(_, entries) = values else {
                    unreachable!()
                };
                if entries
                    .borrow()
                    .iter()
                    .any(|(key, _)| !matches!(key, Self::Str(_)))
                {
                    return Err("TypeError: namespace keys must be strings".into());
                }
                Ok(Self::Namespace(entries))
            }
            Self::BuiltinType("enumerate") => {
                let values = args.bind(
                    &["iterable", "start"],
                    2,
                    0,
                    vec![None, Some(Self::Int("0".into()))],
                    false,
                    false,
                )?;
                let iter = Self::pair_iter(true, values)?;
                Ok(Self::lazy_iterator("enumerate", iter))
            }
            Self::Inspect(ref v)
                if matches!(
                    v.as_ref(),
                    InspectValue::LruDecorator(..)
                        | InspectValue::LruWrapper(..)
                        | InspectValue::LruMethod(..)
                ) =>
            {
                match v.as_ref() {
                    InspectValue::LruDecorator(limit, typed) => {
                        let [f] = args.pos.as_slice() else {
                            return Err("TypeError: expected a callable".into());
                        };
                        if !args.keywords.is_empty() || !f.callable() {
                            return Err("TypeError: expected a callable".into());
                        }
                        Ok(inspected(InspectValue::LruWrapper(
                            f.clone(),
                            *limit,
                            *typed,
                            Default::default(),
                        )))
                    }
                    InspectValue::LruWrapper(target, limit, typed, cache) => {
                        cached_call(cache, *limit, *typed, args, |args| {
                            target.clone().call_packed(state, args)
                        })
                    }
                    InspectValue::LruMethod(cache, limit, name) => {
                        if !args.pos.is_empty() || !args.keywords.is_empty() {
                            return Err("TypeError: cache method takes no arguments".into());
                        }
                        Ok(cache.method(name, *limit))
                    }
                    _ => unreachable!(),
                }
            }
            Self::Inspect(ref v) if matches!(v.as_ref(), InspectValue::BoundFunction(..)) => {
                let InspectValue::BoundFunction(func, receiver) = v.as_ref() else {
                    unreachable!()
                };
                args.pos.insert(0, receiver.clone());
                func.clone().call_packed(state, args)
            }
            Self::BuiltinType(kind @ ("operator.itemgetter" | "operator.attrgetter")) => {
                if args.pos.is_empty() || !args.keywords.is_empty() {
                    return Err(format!(
                        "TypeError: {} requires one or more positional arguments",
                        &kind[9..]
                    )
                    .into());
                }
                if kind == "operator.attrgetter"
                    && args.pos.iter().any(|key| !matches!(key, Self::Str(_)))
                {
                    return Err("TypeError: attribute name must be a string".into());
                }
                Ok(inspected(InspectValue::Getter(kind, args.pos)))
            }
            Self::Inspect(ref v) if matches!(v.as_ref(), InspectValue::KeyWrapper(..)) => {
                let InspectValue::KeyWrapper(cmp, _) = v.as_ref() else {
                    unreachable!()
                };
                let mut values = args.bind(&["obj"], 1, 0, vec![None], false, false)?;
                Ok(inspected(InspectValue::KeyWrapper(
                    cmp.clone(),
                    values.pop().into(),
                )))
            }
            Self::Inspect(ref v) if matches!(v.as_ref(), InspectValue::Getter(..)) => {
                let InspectValue::Getter(kind, keys) = v.as_ref() else {
                    unreachable!()
                };
                let [object] = args.pos.as_slice() else {
                    return Err(format!("TypeError: {} expects one operand", &kind[9..]).into());
                };
                if !args.keywords.is_empty() {
                    return Err(
                        format!("TypeError: {} takes no keyword arguments", &kind[9..]).into(),
                    );
                }
                let get = |key: &Self| {
                    if *kind == "operator.itemgetter" {
                        return object.clone().load_item(key.clone(), state);
                    }
                    string_value(key)?
                        .split('.')
                        .try_fold(object.clone(), |value, name| value.load_attr(name, state))
                };
                if let [key] = keys.as_slice() {
                    return get(key);
                }
                Ok(Value::Tuple(
                    keys.iter().map(get).collect::<Result<_, _>>()?,
                ))
            }
            Self::BuiltinType(kind @ ("functools.partial" | "functools.partialmethod")) => {
                if args.pos.is_empty() {
                    return Err(format!("TypeError: {kind} requires a callable").into());
                }
                let mut target = args.pos.remove(0);
                let descriptor = kind == "functools.partialmethod";
                if descriptor {
                    if let Self::Inspect(inner) = &target {
                        if let InspectValue::Partial(
                            PartialBinding::Descriptor,
                            func,
                            Self::Tuple(prefix),
                            kw,
                        ) = inner.as_ref()
                        {
                            args = args.apply_prefix(prefix, kw)?;
                            target = func.clone();
                        }
                    }
                }
                if !target.callable()
                    && !(descriptor && inspect_attribute(&target, "__get__", state)?.is_some())
                {
                    return Err("TypeError: expected a callable or descriptor".into());
                }
                Ok(inspected(InspectValue::Partial(
                    if descriptor {
                        PartialBinding::Descriptor
                    } else {
                        PartialBinding::Plain
                    },
                    target,
                    Self::Tuple(args.pos),
                    Self::dictionary(args.keywords),
                )))
            }
            Self::Inspect(ref value) if matches!(value.as_ref(), InspectValue::Partial(..)) => {
                let InspectValue::Partial(binding, target, Self::Tuple(prefix), saved) =
                    value.as_ref()
                else {
                    unreachable!()
                };
                let receiver = match binding {
                    PartialBinding::Descriptor => {
                        return Err("TypeError: partialmethod object is not callable".into())
                    }
                    PartialBinding::Method(Some(v)) => Some(v.clone()),
                    PartialBinding::Method(None) => {
                        if args.pos.is_empty() {
                            return Err("TypeError: missing partialmethod receiver".into());
                        }
                        Some(args.pos.remove(0))
                    }
                    _ => None,
                };
                let mut bound = args.apply_prefix(prefix, saved)?;
                if let Some(receiver) = receiver {
                    bound.pos.insert(0, receiver);
                }
                target.clone().call_packed(state, bound)
            }
            Self::Inspect(ref v) if matches!(v.as_ref(), InspectValue::Unwrapped(..)) => {
                let InspectValue::Unwrapped(slot, _) = v.as_ref() else {
                    unreachable!()
                };
                uncached_dispatch(slot, state, args)
            }
            Self::UserCallable("@object_init", _, _)
                if args.pos.is_empty() && args.keywords.is_empty() =>
            {
                Ok(Self::None)
            }
            Self::MethodDescriptor(slot, _, "function" | "staticmethod") => {
                dispatch_callable(slot, state, args)
            }
            Self::UserCallable("@contextvars.copy_context", _, Some(_)) => {
                context_factory("copy_context", state, args)
            }
            Self::UserCallable(slot, _, receiver) => {
                if let Some(receiver) = receiver {
                    args.pos.insert(0, receiver.value());
                }
                dispatch_callable(slot, state, args)
            }
            Self::Class(..) | Self::BuiltinType(_)
                if self.subclass(&Self::BuiltinType("BaseException"))?
                    && args.keywords.is_empty() =>
            {
                Ok(self.new_exception(args.pos)?)
            }
            Self::Class(..) => {
                let init = self.class_member("__init__");
                let instance = self.new_instance(state)?;
                if let Some(member) = init {
                    let result = instance
                        .clone()
                        .bind_member(member, state)?
                        .call_packed(state, args)?;
                    if !matches!(result, Self::None) {
                        return Err("TypeError: __init__ must return None".into());
                    }
                } else if let Self::List(items, _) = &instance {
                    if args.pos.len() > 1 || !args.keywords.is_empty() {
                        return Err("TypeError: list expects at most one iterable".into());
                    }
                    if let Some(iterable) = args.pos.pop() {
                        *items.borrow_mut() =
                            iterable.checked_iter()?.collect::<Result<Vec<_>, _>>()?;
                    }
                } else if !args.pos.is_empty() || !args.keywords.is_empty() {
                    return Err("TypeError: class takes no arguments".into());
                }
                Ok(instance)
            }
            Self::BuiltinType(kind @ ("list" | "tuple" | "bool" | "set" | "frozenset"))
                if args.keywords.is_empty() =>
            {
                Self::type_operation(kind, state, args.pos)
            }
            Self::BuiltinType("int") if args.pos.len() == 1 && args.keywords.is_empty() => {
                args.pos.remove(0).decimal_int(state)
            }
            Self::BuiltinType("int") if args.pos.is_empty() && args.keywords.is_empty() => {
                Ok(Self::Int("0".into()))
            }
            Self::BuiltinType("str") => {
                let decode = args.pos.len() > 1
                    || args
                        .keywords
                        .iter()
                        .any(|(k, _)| k == "encoding" || k == "errors");
                let default = if decode {
                    Self::Bytes(Vec::new())
                } else {
                    Self::text(String::new())
                };
                let bound = args.bind(
                    &["object", "encoding", "errors"],
                    3,
                    0,
                    vec![
                        Some(default),
                        Some(Self::text("utf-8".into())),
                        Some(Self::text("strict".into())),
                    ],
                    false,
                    false,
                )?;
                if decode {
                    decode_bytes(bound)
                } else {
                    bound.into_iter().next().unwrap().as_string_value(state)
                }
            }
            Self::BuiltinType("object") => {
                if args.pos.is_empty() && args.keywords.is_empty() {
                    Ok(Self::Object(PlainObject(std::rc::Rc::new(
                        AllocationStamp::capture(),
                    ))))
                } else {
                    Err("TypeError: object() takes no arguments".into())
                }
            }
            Self::BuiltinType("_io.StringIO") => StringBuffer::construct(args),
            Self::BuiltinType("_io.FileIO") => io_fileio(state, args),
            Self::BuiltinType("_io.TextIOWrapper") => io_text_wrapper(args),
            Self::BuiltinType("collections.deque") => PyDeque::construct(args),
            Self::BuiltinType(kind @ ("re.Pattern" | "re.Match")) => {
                Err(format!("TypeError: cannot create '{kind}' instances").into())
            }
            Self::BuiltinType("types.GenericAlias") => {
                if !args.keywords.is_empty() {
                    return Err("TypeError: GenericAlias takes no keyword arguments".into());
                }
                let [origin, params]: [Value; 2] = args
                    .pos
                    .try_into()
                    .map_err(|_| "TypeError: GenericAlias expects 2 arguments")?;
                Ok(generic_alias(origin, params))
            }
            Self::Inspect(ref v) if matches!(v.as_ref(), InspectValue::GenericAlias { .. }) => {
                let InspectValue::GenericAlias { origin, .. } = v.as_ref() else {
                    unreachable!()
                };
                origin.clone().call_packed(state, args)
            }
            Self::BuiltinType("dict" | "collections.defaultdict" | "collections.OrderedDict") => {
                let factory = if matches!(self, Self::BuiltinType("collections.defaultdict")) {
                    let factory = if args.pos.is_empty() {
                        Self::None
                    } else {
                        args.pos.remove(0)
                    };
                    if !matches!(factory, Self::None) && !factory.callable() {
                        return Err("TypeError: first argument must be callable or None".into());
                    }
                    Some(factory)
                } else {
                    None
                };
                if args.pos.len() > 1 {
                    return Err("TypeError: dict takes at most one positional argument".into());
                }
                let result = Self::map_with_options(
                    Vec::new(),
                    factory,
                    matches!(self, Self::BuiltinType("collections.OrderedDict")),
                );
                if let Some(source) = args.pos.pop() {
                    result.clone().method("update", vec![source])?;
                }
                for (key, value) in args.keywords {
                    result.clone().store_item(Self::text(key), value)?;
                }
                Ok(result)
            }
            value if args.keywords.is_empty() => value.user_call(state, args.pos),
            _ => Err("TypeError: callable does not accept keywords".into()),
        }
    }
}
fn dispatch_method(slot: &'static str, state: &State, pos: Vec<Value>) -> Result<Value, PyError> {
    dispatch_callable(
        slot,
        state,
        CallArgs {
            pos,
            keywords: Vec::new(),
        },
    )
}

impl State {
    fn atexit_call(&self, slot: &str, mut args: CallArgs) -> Result<Value, PyError> {
        match slot {
            "@atexit.register" => {
                if args.pos.is_empty() {
                    return Err("TypeError: register requires a callable".into());
                }
                let f = args.pos.remove(0);
                if !f.callable() {
                    return Err("TypeError: the first argument must be callable".into());
                }
                self.exit_funcs.borrow_mut().push((f.clone(), args));
                Ok(f)
            }
            "@atexit.unregister" if args.pos.len() == 1 && args.keywords.is_empty() => {
                self.exit_funcs
                    .borrow_mut()
                    .retain(|(f, _)| !equal(f, &args.pos[0]));
                Ok(Value::None)
            }
            "@atexit._run_exitfuncs" if args.pos.is_empty() && args.keywords.is_empty() => {
                self.run_exit_funcs();
                Ok(Value::None)
            }
            _ => Err("TypeError: invalid atexit arguments".into()),
        }
    }
    fn run_exit_funcs(&self) {
        while let Some((f, args)) = {
            let mut pending = self.exit_funcs.borrow_mut();
            pending.pop()
        } {
            if let Err(error) = f.call_packed(self, args) {
                eprintln!("Exception ignored in atexit callback: {error}");
            }
        }
    }
}

fn sum_values(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let mut bound = args.bind(
        &["iterable", "start"],
        2,
        1,
        vec![None, Some(Value::Int("0".into()))],
        false,
        false,
    )?;
    let mut total = bound.pop().unwrap();
    let items = bound.pop().unwrap().iter_in(state)?;
    match total {
        Value::Str(_) => {
            return Err("TypeError: sum() can't sum strings [use ''.join(seq) instead]".into())
        }
        Value::Bytes(_) => {
            return Err("TypeError: sum() can't sum bytes [use b''.join(seq) instead]".into())
        }
        Value::ByteArray(_) => {
            return Err("TypeError: sum() can't sum bytearray [use b''.join(seq) instead]".into())
        }
        _ => {}
    }
    loop {
        match items.clone().next_in(state, None) {
            Ok(item) => total = total.add(item)?,
            Err(end) if end.matches_kind("StopIteration") => return Ok(total),
            Err(error) => return Err(error),
        }
    }
}

fn reduce_values(state: &State, args: CallArgs) -> Result<Value, PyError> {
    if !(2..=3).contains(&args.pos.len()) || !args.keywords.is_empty() {
        return Err("TypeError: reduce expects two or three positional arguments".into());
    }
    let mut args = args.pos.into_iter();
    let function = args.next().unwrap();
    let mut items = args.next().unwrap().checked_iter()?;
    let mut acc = match args.next() {
        Some(start) => start,
        None => items
            .next()
            .ok_or("TypeError: reduce() of empty iterable with no initial value")??,
    };
    for item in items {
        acc = function.clone().user_call(state, vec![acc, item?])?;
    }
    Ok(acc)
}

fn accumulate(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let mut bound = args.bind(
        &["iterable", "func", "initial"],
        2,
        0,
        vec![None, Some(Value::None), Some(Value::None)],
        false,
        false,
    )?;
    let initial = bound.pop().unwrap();
    let func = bound.pop().unwrap();
    let mut items = bound.pop().unwrap().checked_iter_in(state)?;
    let mut first = (!matches!(initial, Value::None)).then_some(initial);
    let mut total: Option<Value> = None;
    let owner = std::rc::Rc::downgrade(&state.0);
    Ok(Value::lazy_iterator(
        "accumulate",
        Box::new(std::iter::from_fn(move || {
            let value = match first.take().map(Ok).or_else(|| items.next())? {
                Ok(value) => value,
                Err(err) => return Some(Err(err)),
            };
            let next = match &total {
                None => Ok(value),
                Some(old) if matches!(func, Value::None) => old.clone().add(value),
                Some(old) => func
                    .clone()
                    .user_call(&State(owner.upgrade()?), vec![old.clone(), value])
                    .map_err(|e| e.to_string()),
            };
            if let Ok(result) = &next {
                total = Some(result.clone());
            }
            Some(next)
        })),
    ))
}
fn filter_false(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let mut bound = args.bind(
        &["predicate", "iterable"],
        2,
        2,
        vec![None, None],
        false,
        false,
    )?;
    let mut items = bound.pop().unwrap().checked_iter_in(state)?;
    let pred = bound.pop().unwrap();
    let owner = std::rc::Rc::downgrade(&state.0);
    Ok(Value::lazy_iterator(
        "filterfalse",
        Box::new(std::iter::from_fn(move || {
            let state = State(owner.upgrade()?);
            loop {
                let value = match items.next()? {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                let truth = if matches!(pred, Value::None | Value::BuiltinType("bool")) {
                    value.truth()
                } else {
                    match pred.clone().user_call(&state, vec![value.clone()]) {
                        Ok(v) => v.truth(),
                        Err(e) => return Some(Err(e.to_string())),
                    }
                };
                if !truth {
                    return Some(Ok(value));
                }
            }
        })),
    ))
}
fn permutations(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let a = args.bind(
        &["iterable", "r"],
        2,
        0,
        vec![None, Some(Value::None)],
        false,
        false,
    )?;
    let pool = a[0]
        .clone()
        .checked_iter_in(state)?
        .collect::<Result<Vec<_>, _>>()?;
    let length = pool.len();
    let width = match &a[1] {
        Value::None => length,
        v => {
            let n: isize = v
                .number()
                .ok_or("TypeError: Expected int as r")?
                .parse()
                .map_err(|_| "OverflowError: Python int too large to convert to C ssize_t")?;
            usize::try_from(n).map_err(|_| "ValueError: r must be non-negative")?
        }
    };
    let mut indices: Vec<_> = (0..length).collect();
    let mut cycles: Vec<_> = (0..width.min(length)).map(|i| length - i).collect();
    let mut ready = width <= length;
    Ok(Value::lazy_iterator(
        "permutations",
        Box::new(std::iter::from_fn(move || {
            if !ready {
                return None;
            }
            let row = indices[..width].iter().map(|i| pool[*i].clone()).collect();
            ready = false;
            for i in (0..width).rev() {
                cycles[i] -= 1;
                if cycles[i] == 0 {
                    indices[i..].rotate_left(1);
                    cycles[i] = length - i;
                } else {
                    indices.swap(i, length - cycles[i]);
                    ready = true;
                    break;
                }
            }
            Some(Ok(Value::Tuple(row)))
        })),
    ))
}

fn cartesian_product(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let repeat = match args.keywords.as_slice() {
        [] => 1,
        [(key, v)] if key == "repeat" => usize::try_from(bytesio_index(v, state)?)
            .map_err(|_| "ValueError: repeat argument cannot be negative")?,
        _ => return Err("TypeError: product() takes at most 1 keyword argument".into()),
    };
    let width = repeat
        .checked_mul(args.pos.len())
        .ok_or("OverflowError: repeat argument too large")?;
    let mut indices = Vec::new();
    indices
        .try_reserve_exact(width)
        .map_err(|_| "MemoryError: product indices too large")?;
    indices.resize(width, 0);
    let mut pools = Vec::new();
    if repeat > 0 {
        for v in args.pos {
            pools.push(v.checked_iter_in(state)?.collect::<Result<Vec<_>, _>>()?);
        }
    }
    let mut ready = pools.iter().all(|p| !p.is_empty());
    Ok(Value::lazy_iterator(
        "product",
        Box::new(std::iter::from_fn(move || {
            if !ready {
                return None;
            }
            let row = indices
                .iter()
                .enumerate()
                .map(|(k, i)| pools[k % pools.len()][*i].clone())
                .collect();
            ready = false;
            for (k, i) in indices.iter_mut().enumerate().rev() {
                *i += 1;
                if *i < pools[k % pools.len()].len() {
                    ready = true;
                    break;
                }
                *i = 0;
            }
            Some(Ok(Value::Tuple(row)))
        })),
    ))
}

fn zip_longest(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let fill = match args.keywords.as_slice() {
        [] => Value::None,
        [(key, value)] if key == "fillvalue" => value.clone(),
        _ => return Err("TypeError: zip_longest() got an unexpected keyword argument".into()),
    };
    let mut sources = args
        .pos
        .into_iter()
        .map(|v| v.checked_iter_in(state).map(Some))
        .collect::<Result<Vec<_>, _>>()?;
    let mut active = sources.len();
    Ok(Value::lazy_iterator(
        "zip_longest",
        Box::new(std::iter::from_fn(move || {
            if active == 0 {
                return None;
            }
            let mut row = Vec::with_capacity(sources.len());
            for source in &mut sources {
                let value = match source {
                    None => fill.clone(),
                    Some(it) => match it.next() {
                        Some(Ok(item)) => item,
                        Some(Err(error)) => {
                            active = 0;
                            return Some(Err(error));
                        }
                        None => {
                            *source = None;
                            active -= 1;
                            if active == 0 {
                                return None;
                            }
                            fill.clone()
                        }
                    },
                };
                row.push(value);
            }
            Some(Ok(Value::Tuple(row)))
        })),
    ))
}

fn islice(state: &State, args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() || !(2..=4).contains(&args.pos.len()) {
        return Err("TypeError: islice expects two to four positional arguments".into());
    }
    const START: &str =
        "ValueError: Indices for islice() must be None or an integer: 0 <= x <= sys.maxsize.";
    const STOP: &str =
        "ValueError: Stop argument for islice() must be None or an integer: 0 <= x <= sys.maxsize.";
    const STEP: &str = "ValueError: Step for islice() must be a positive integer or None.";
    let bound = |v: &Value, error: &'static str| -> Result<Option<usize>, PyError> {
        if matches!(v, Value::None) {
            return Ok(None);
        }
        let converted;
        let number = if let Some(n) = v.number() {
            Some(n)
        } else {
            converted = v.integer_method("__index__", state).ok().flatten();
            converted.as_ref().and_then(Value::number)
        };
        number
            .and_then(|n| n.parse::<isize>().ok())
            .and_then(|n| usize::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| error.into())
    };
    let (start, stop, step) = match &args.pos[1..] {
        [stop] => (0, bound(stop, STOP)?, 1),
        [start, stop, rest @ ..] => (
            bound(start, START)?.unwrap_or(0),
            bound(stop, STOP)?,
            rest.first()
                .map(|v| bound(v, STEP))
                .transpose()?
                .flatten()
                .unwrap_or(1),
        ),
        _ => unreachable!(),
    };
    if step == 0 {
        return Err(STEP.into());
    }
    let mut source = Some(
        args.pos
            .into_iter()
            .next()
            .unwrap()
            .checked_iter_in(state)?,
    );
    let mut position = 0usize;
    let mut next = start;
    Ok(Value::lazy_iterator(
        "islice",
        Box::new(std::iter::from_fn(move || {
            let iter = source.as_mut()?;
            while position < next {
                match iter.next() {
                    Some(Ok(_)) => position += 1,
                    result => {
                        source = None;
                        return result;
                    }
                }
            }
            if stop.is_some_and(|end| position >= end) {
                source = None;
                return None;
            }
            let result = iter.next();
            if matches!(result, Some(Ok(_))) {
                position += 1;
                next = next.saturating_add(step).min(stop.unwrap_or(usize::MAX));
            } else {
                source = None;
            }
            result
        })),
    ))
}

fn math_float(value: &Value, state: &State) -> Result<f64, PyError> {
    if value.number().is_some() || matches!(value, Value::Float(_)) {
        return Ok(value.as_float()?);
    }
    if value.runtime_type().class_member("__float__").is_some() {
        return match value.clone().item_method("__float__", state, vec![])? {
            Value::Float(x) => Ok(x),
            _ => Err("TypeError: __float__ returned non-float".into()),
        };
    }
    let indexed = value
        .integer_method("__index__", state)?
        .ok_or("TypeError: must be real number")?;
    Ok(indexed.as_float()?)
}
fn math_log(value: &Value, state: &State) -> Result<f64, PyError> {
    if let Some(digits) = value.number() {
        if digits.starts_with('-') || digits == "0" {
            return Err("ValueError: math domain error".into());
        }
        if let Ok(x) = value.as_float() {
            return Ok(x.ln());
        }
        // Match CPython's frexp fallback when converting a positive int overflows.
        let bytes = integer_to_octets(digits, digits.len().div_ceil(2), false, false)?;
        let start = bytes.iter().position(|b| *b != 0).unwrap();
        let data = &bytes[start..];
        let leading = data[0].leading_zeros() as usize;
        let mut exponent = data.len() * 8 - leading;
        let word = u64::from_be_bytes(data[..8].try_into().unwrap()) << leading;
        let mut top = word >> 11;
        let guard = word & 1024 != 0;
        let sticky = word & 1023 != 0 || data[8..].iter().any(|b| *b != 0);
        if guard && (sticky || top % 2 != 0) {
            top += 1;
        }
        if top == 1u64 << 53 {
            top >>= 1;
            exponent += 1;
        }
        let fraction = top as f64 / ((1u64 << 53) as f64);
        return Ok(fraction.ln() + exponent as f64 * std::f64::consts::LN_2);
    }
    let x = math_float(value, state)?;
    if x <= 0.0 {
        return Err("ValueError: math domain error".into());
    }
    Ok(x.ln())
}
fn math_call(op: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() {
        return Err(format!("TypeError: {op} takes no keywords").into());
    }
    if op == "log" {
        let [value, rest @ ..] = args.pos.as_slice() else {
            return Err("TypeError: missing log argument".into());
        };
        let x = math_log(value, state)?;
        return match rest {
            [] => Ok(Value::Float(x)),
            [base] => {
                let b = math_log(base, state)?;
                if b == 0.0 {
                    Err("ZeroDivisionError: float division by zero".into())
                } else {
                    Ok(Value::Float(x / b))
                }
            }
            _ => Err("TypeError: log expects one or two arguments".into()),
        };
    }
    let [value]: [Value; 1] = args
        .pos
        .try_into()
        .map_err(|_| format!("TypeError: {op} expects one argument"))?;
    if matches!(op, "ceil" | "floor") {
        if let Some(n) = value.number() {
            return Ok(Value::Int(n.into()));
        }
        let method = if op == "ceil" {
            "__ceil__"
        } else {
            "__floor__"
        };
        if value.runtime_type().class_member(method).is_some() {
            return value.item_method(method, state, vec![]);
        }
        let x = math_float(&value, state)?;
        if x.is_nan() {
            return Err("ValueError: cannot convert float NaN to integer".into());
        }
        if x.is_infinite() {
            return Err("OverflowError: cannot convert float infinity to integer".into());
        }
        let rounded = if op == "ceil" { x.ceil() } else { x.floor() };
        return Ok(Value::Int(if rounded == 0.0 {
            "0".into()
        } else {
            format!("{rounded:.0}")
        }));
    }
    let x = math_float(&value, state)?;
    let result = match op {
        "modf" => return Ok(Value::Float(x).modf()?),
        "isfinite" => return Ok(Value::Bool(x.is_finite())),
        "exp" => x.exp(),
        "sqrt" => x.sqrt(),
        "acos" => x.acos(),
        "cos" => x.cos(),
        "sin" => x.sin(),
        _ => return Err("UnsupportedOperation: unknown math function".into()),
    };
    if result.is_nan() && !x.is_nan() {
        return Err("ValueError: math domain error".into());
    }
    if result.is_infinite() && x.is_finite() {
        return Err("OverflowError: math range error".into());
    }
    Ok(Value::Float(result))
}

fn register_dispatch_type(slot: &str, args: CallArgs) -> Result<Value, PyError> {
    match (slot, args.pos.as_slice()) {
        ("@singledispatch.valid", [key]) => Ok(Value::Bool(
            key.is_class()
                || matches!(key,Value::Union(types) if types.iter().all(Value::is_class)),
        )),
        ("@singledispatch.view", [Value::Mapping("dict", fields)]) => {
            Ok(Value::Mapping("mappingproxy", fields.clone()))
        }
        ("@singledispatch.install", [registry, key, func]) => {
            let keys = match key {
                Value::Union(types) => types.as_slice(),
                key => std::slice::from_ref(key),
            };
            if !keys.iter().all(Value::is_class) {
                return Err("TypeError: registration requires a class or union of classes".into());
            }
            for k in keys {
                registry.clone().store_item(k.clone(), func.clone())?;
            }
            Ok(func.clone())
        }
        _ => Err("TypeError: invalid generic function registration".into()),
    }
}

fn transform_iter(state: &State, kind: &'static str, mut args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() || args.pos.len() < 2 || (kind == "filter" && args.pos.len() != 2)
    {
        return Err(format!("TypeError: invalid arguments for {kind}").into());
    }
    let callback = args.pos.remove(0);
    let state = State(state.0.clone());
    let mut sources = args
        .pos
        .into_iter()
        .map(|v| v.python_iter(&state))
        .collect::<Result<Vec<_>, _>>()?;
    let transformed = std::iter::from_fn(move || loop {
        let mut row = Vec::with_capacity(sources.len());
        for iter in &mut sources {
            match iter.next()? {
                Ok(value) => row.push(value),
                Err(err) => return Some(Err(err)),
            }
        }
        if kind == "map" {
            return Some(callback.clone().call_packed(
                &state,
                CallArgs {
                    pos: row,
                    keywords: vec![],
                },
            ));
        }
        let item = row.pop().unwrap();
        let keep = if matches!(callback, Value::None | Value::BuiltinType("bool")) {
            item.truth()
        } else {
            match callback.clone().call_packed(
                &state,
                CallArgs {
                    pos: vec![item.clone()],
                    keywords: vec![],
                },
            ) {
                Ok(value) => value.truth(),
                Err(err) => return Some(Err(err)),
            }
        };
        if keep {
            return Some(Ok(item));
        }
    });
    Ok(Value::python_iterator(kind, Box::new(transformed)))
}
