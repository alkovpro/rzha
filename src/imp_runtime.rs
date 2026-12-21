fn detached_module(
    name: &str,
    doc: Value,
    builtin: Option<&'static str>,
) -> Result<Value, PyError> {
    let Value::Mapping(_, fields) = Value::dictionary(vec![
        ("__name__".into(), Value::text(name.into())),
        ("__doc__".into(), doc),
        ("__package__".into(), Value::None),
        ("__loader__".into(), Value::None),
        ("__spec__".into(), Value::None),
    ]) else {
        unreachable!()
    };
    Ok(Value::DetachedModule(std::rc::Rc::new(DetachedModule {
        fields,
        builtin,
        executed: std::cell::Cell::new(false),
    })))
}

fn builtin_factory(slot: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
    if slot == "@imp.fix_filename" {
        let values = args.bind(&["code", "path"], 2, 2, vec![None, None], false, false)?;
        let Value::Code(code) = values[0] else {
            return Err(format!(
                "TypeError: _fix_co_filename() argument 1 must be code, not {}",
                values[0].type_name()
            )
            .into());
        };
        let Value::Str(path) = &values[1] else {
            return Err(format!(
                "TypeError: _fix_co_filename() argument 2 must be str, not {}",
                values[1].type_name()
            )
            .into());
        };
        let Value::Str(old) = state.code_filename(code) else {
            unreachable!()
        };
        if old != *path {
            let mut names = state.code_paths.borrow_mut();
            let mut todo = vec![code.slot];
            while let Some(slot) = todo.pop() {
                let key = (code.filename, slot);
                let current = names.get(&key).map_or(code.filename, |p| p.as_ref());
                if current == old.as_ref() {
                    names.insert(key, path.clone());
                    todo.extend(code_children(code.filename, slot));
                }
            }
        }
        return Ok(Value::None);
    }
    match (slot, args.pos.as_slice()) {
        ("@imp.new_module", [Value::Str(name)]) => detached_module(name, Value::None, None),
        ("@imp.search_path", []) => Ok(Value::list(
            SOURCE_ROOTS
                .iter()
                .map(|p| Value::text((*p).into()))
                .collect(),
        )),
        ("@imp.linked_directory", [Value::Str(path)]) => Ok(Value::Bool(
            LINKED_DIRECTORIES.binary_search(&path.as_ref()).is_ok(),
        )),
        ("@imp.linked_info", [Value::Str(name)]) => {
            if LINKED_MODULES.binary_search(&name.as_ref()).is_err() {
                return Ok(Value::None);
            }
            let path = linked_file(name);
            let origin = path.unwrap_or_else(|| {
                if TARGET_BUILTINS.contains(&name.as_ref()) {
                    "built-in"
                } else {
                    "linked"
                }
            });
            let package_dir = path.and_then(|p| p.strip_suffix("/__init__.py"));
            Ok(Value::Tuple(vec![
                Value::text(origin.into()),
                package_dir.map_or(Value::None, |p| Value::text(p.into())),
                package_dir
                    .or(path)
                    .and_then(|p| p.rsplit_once('/'))
                    .map_or(Value::None, |(dir, _)| Value::text(dir.into())),
            ]))
        }
        ("@imp.linked_module", [Value::Str(name)]) => LINKED_MODULES
            .binary_search(&name.as_ref())
            .map(|i| Value::Module(LINKED_MODULES[i]))
            .map_err(|_| format!("ImportError: no linked module named {name}").into()),
        ("@imp.run_module", [Value::Module(name)]) => {
            initialize(name, state)?;
            Ok(Value::None)
        }
        ("@imp.frozen_code", [Value::Str(name)]) => frozen_module_code(name)
            .map(Value::Code)
            .ok_or_else(|| format!("ImportError: No such frozen object named '{}'", name).into()),
        ("@imp.create_dynamic", [Value::Str(name), origin, file]) => {
            let path = filesystem_path(origin.clone(), state)?;
            // The native Context types are shared between module instances on this target.
            // Only accept the extension image for which the binary contains a replacement.
            if name.as_ref() != "_contextvars"
                || TARGET_BUILTINS.contains(&"_contextvars")
                || !linked_file("_contextvars").is_some_and(|p| path.named(p))
            {
                return Err(format!(
                    "ImportError: no linked native extension for {name} at {path}"
                )
                .into());
            }
            if !matches!(file, Value::None) {
                return Err("UnsupportedOperation: loading an extension from an open file".into());
            }
            let module = detached_module(
                name,
                Value::text("Context Variables".into()),
                Some("_contextvars"),
            )?;
            let Value::DetachedModule(owner) = &module else {
                unreachable!()
            };
            let receiver = Receiver::InModule(std::rc::Rc::downgrade(owner));
            module.set_attr(
                "copy_context",
                Value::UserCallable("@contextvars.copy_context", "copy_context", Some(receiver)),
                state,
            )?;
            Ok(module)
        }
        ("@imp.exec_dynamic", [module]) => {
            if let Value::DetachedModule(m) = module {
                if m.builtin == Some("_contextvars") && !m.executed.get() {
                    for key in ["Context", "ContextVar", "Token"] {
                        module.set_attr(key, module_field("_contextvars", key, state)?, state)?;
                    }
                    m.executed.set(true);
                }
            }
            Ok(Value::Int("0".into()))
        }
        ("@imp.create", [name, doc]) => {
            let Value::Str(name) = name else {
                return Ok(Value::None);
            };
            let name = name.as_ref();
            if !TARGET_BUILTINS.contains(&name) {
                return Ok(Value::None);
            }
            if matches!(name, "sys" | "builtins") {
                let m = if name == "sys" { "sys" } else { "builtins" };
                let registry = state.module_registry();
                return Ok(registry
                    .index(Value::text(m.into()))
                    .unwrap_or(Value::Module(m)));
            }
            if name != "errno" {
                return Err(
                    format!("UnsupportedOperation: detached creation for built-in {name}").into(),
                );
            }
            detached_module(name, doc.clone(), Some("errno"))
        }
        ("@imp.execute", [module, constants, codes]) => {
            if let Value::DetachedModule(m) = module {
                if m.builtin == Some("errno") && !m.executed.get() {
                    let Value::Mapping(_, rows) = constants else {
                        return Err("TypeError: expected errno constants".into());
                    };
                    let mut target = m.fields.borrow_mut();
                    for (key, v) in rows.borrow().iter() {
                        Value::map_put(&mut target, key.clone(), v.clone());
                    }
                    Value::map_put(
                        &mut target,
                        Value::text("errorcode".into()),
                        codes.clone().method("copy", vec![])?,
                    );
                    m.executed.set(true);
                }
            }
            Ok(Value::Int("0".into()))
        }
        _ => Err("TypeError: invalid native module factory arguments".into()),
    }
}

// PEP 552 uses SipHash-1-3 with the target magic number as the first key word.
fn source_hash_word(key: u64, bytes: &[u8]) -> u64 {
    fn round(v: &mut [u64; 4]) {
        v[0] = v[0].wrapping_add(v[1]);
        v[1] = v[1].rotate_left(13) ^ v[0];
        v[0] = v[0].rotate_left(32);
        v[2] = v[2].wrapping_add(v[3]);
        v[3] = v[3].rotate_left(16) ^ v[2];
        v[0] = v[0].wrapping_add(v[3]);
        v[3] = v[3].rotate_left(21) ^ v[0];
        v[2] = v[2].wrapping_add(v[1]);
        v[1] = v[1].rotate_left(17) ^ v[2];
        v[2] = v[2].rotate_left(32);
    }
    let mut v = [
        0x736f6d6570736575 ^ key,
        0x646f72616e646f6d,
        0x6c7967656e657261 ^ key,
        0x7465646279746573,
    ];
    let chunks = bytes.chunks_exact(8);
    let mut last = [0; 8];
    let tail = chunks.remainder();
    last[..tail.len()].copy_from_slice(tail);
    last[7] = bytes.len() as u8;
    for word in chunks
        .map(|chunk| u64::from_le_bytes(chunk.try_into().unwrap()))
        .chain(std::iter::once(u64::from_le_bytes(last)))
    {
        v[3] ^= word;
        round(&mut v);
        v[0] ^= word;
    }
    v[2] ^= 255;
    for _ in 0..3 {
        round(&mut v);
    }
    v[0] ^ v[1] ^ v[2] ^ v[3]
}

fn import_source_hash(args: CallArgs) -> Result<Value, PyError> {
    let a = args.bind(&["key", "source"], 2, 0, vec![None, None], false, false)?;
    let key = a[0]
        .clone()
        .index_int()?
        .number()
        .unwrap()
        .parse::<i64>()
        .map_err(|_| "OverflowError: Python int too large to convert to C long")?;
    let bytes = a[1].clone().into_buffer()?;
    Ok(Value::Bytes(
        source_hash_word(key as u64, &bytes).to_le_bytes().to_vec(),
    ))
}
