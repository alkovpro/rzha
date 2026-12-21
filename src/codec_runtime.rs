// Per-program search functions registered with the target's _codecs API.
#[derive(Default)]
struct CodecRegistry {
    search: Vec<Value>,
    cache: std::collections::BTreeMap<String, Value>,
}
fn encoding_key(text: &str) -> String {
    // CPython normalizes bytes outside ASCII letters, digits and dots to
    // separators, collapses runs, and removes leading/trailing separators.
    let mut key = String::new();
    let mut space = false;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || c == '.' {
            if space && !key.is_empty() {
                key.push('_');
            }
            space = false;
            key.push(c.to_ascii_lowercase());
        } else {
            space = true;
        }
    }
    key
}
fn codec_operation(op: &str, value: Value, state: &State) -> Result<Value, PyError> {
    match op {
        "register" => {
            match value {
                Value::UserCallable(_, _, None) => state.codecs.borrow_mut().search.push(value),
                Value::UserCallable(..) | Value::Class(..) | Value::BuiltinType(_) => return Err(
                    "UnsupportedOperation: codec registration requires a compiled module function"
                        .into(),
                ),
                _ => return Err("TypeError: argument must be callable".into()),
            }
            Ok(Value::None)
        }
        "unregister" => {
            let mut registry = state.codecs.borrow_mut();
            if let Some(i) = registry.search.iter().position(|v| equal(v, &value)) {
                registry.search.remove(i);
                registry.cache.clear();
            }
            Ok(Value::None)
        }
        "lookup" => {
            let Value::Str(label) = value else {
                return Err("TypeError: encoding must be str".into());
            };
            if label.contains('\0') {
                return Err("ValueError: embedded null character".into());
            }
            let key = encoding_key(&label);
            if let Some(v) = state.codecs.borrow().cache.get(&key) {
                return Ok(v.clone());
            }
            // The interpreter's standard search function precedes application callbacks.
            // Do not allow an application handler to silently override a target codec
            // whose CodecInfo/stream interfaces aren't compiled yet.
            if STANDARD_ENCODING_NAMES.binary_search(&key.as_str()).is_ok() {
                return Err(
                    format!("UnsupportedOperation: standard CodecInfo lookup for {label}").into(),
                );
            }
            // A lookup visits at most the original number of callbacks. Drop
            // the registry borrow before invoking any user code.
            let limit = state.codecs.borrow().search.len();
            for i in 0..limit {
                let handler = state.codecs.borrow().search.get(i).cloned();
                let Some(handler) = handler else {
                    return Err(format!("LookupError: unknown encoding: {label}").into());
                };
                let result = handler.user_call(state, vec![Value::text(key.clone())])?;
                if result != Value::None {
                    if !matches!(&result,Value::Tuple(parts) if parts.len()==4) {
                        return Err("TypeError: codec search functions must return 4-tuples".into());
                    }
                    state.codecs.borrow_mut().cache.insert(key, result.clone());
                    return Ok(result);
                }
            }
            Err(format!("LookupError: unknown encoding: {label}").into())
        }
        _ => unreachable!(),
    }
}
