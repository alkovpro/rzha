// Resolve against the module registry first, including during circular imports.
fn import_linked_module(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [name, package] = args.pos.as_slice() else {
        return Err("TypeError: expected name and package".into());
    };
    let name = string_value(name)?;
    let absolute;
    let level = name.bytes().take_while(|b| *b == b'.').count();
    let requested = if level == 0 {
        name
    } else {
        if !package.truth() {
            return Err(format!("TypeError: the 'package' argument is required to perform a relative import for '{name}'").into());
        }
        let mut base = string_value(package)?;
        for _ in 1..level {
            base = base
                .rsplit_once('.')
                .ok_or("ImportError: attempted relative import beyond top-level package")?
                .0;
        }
        let tail = &name[level..];
        absolute = if tail.is_empty() {
            base.to_owned()
        } else {
            format!("{base}.{tail}")
        };
        &absolute
    };
    if requested.is_empty() {
        return Err("ValueError: Empty module name".into());
    }
    let Value::Mapping(_, entries) = state.module_registry() else {
        unreachable!()
    };
    let cached = |key: &str| {
        entries
            .borrow()
            .iter()
            .find(|(k, _)| k.named(key))
            .map(|(_, v)| v.clone())
    };
    let read = |key: &str| match cached(key) {
        Some(Value::None) => Err(format!(
            "ModuleNotFoundError: import of {key} halted; None in sys.modules"
        )),
        value => Ok(value),
    };
    if let Some(module) = read(requested)? {
        return Ok(module);
    }
    if let Some(&(_, target)) = BOOTSTRAP_ALIASES
        .iter()
        .find(|(alias, _)| *alias == requested)
    {
        if LINKED_MODULES.binary_search(&target).is_ok() {
            initialize(target, state)?;
            return read(requested)?
                .ok_or_else(|| "ImportError: frozen bootstrap alias was not registered".into());
        }
    }
    for end in requested
        .match_indices('.')
        .map(|(i, _)| i)
        .chain(std::iter::once(requested.len()))
    {
        let prefix = &requested[..end];
        if read(prefix)?.is_none() {
            let parent = prefix
                .rsplit_once('.')
                .and_then(|(p, child)| cached(p).map(|m| (p, child, m)));
            let path = if let Some((p, _, module)) = &parent {
                if let Some(path) = inspect_attribute(module, "__path__", state)? {
                    path
                } else if let Some(dir) =
                    linked_file(p).and_then(|p| p.strip_suffix("/__init__.py"))
                {
                    Value::list(vec![Value::text(dir.into())])
                } else {
                    return Err(format!(
                        "ModuleNotFoundError: No module named '{prefix}'; '{p}' is not a package"
                    )
                    .into());
                }
            } else {
                Value::None
            };
            let find = module_field("importlib", "_find_and_load", state)?;
            let module = find.user_call(state, vec![Value::text(prefix.into()), path])?;
            if let Some((_, child, parent)) = parent {
                parent.set_attr(child, module, state)?;
            }
        }
    }
    read(requested)?.ok_or_else(|| "ImportError: linked module did not initialize".into())
}

fn source_cache_path(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [path, tag, optimization, prefix] = args.pos.as_slice() else {
        return Err("TypeError: invalid cache path arguments".into());
    };
    let path = filesystem_path(path.clone(), state)?;
    let path = string_value(&path)?;
    let (head, tail) = path.rsplit_once('/').unwrap_or(("", path));
    let (base, sep) = match tail.rsplit_once('.') {
        Some(("", rest)) => (rest, "."),
        Some((base, _)) => (base, "."),
        None => (tail, ""),
    };
    if matches!(tag, Value::None) {
        return Err("NotImplementedError: sys.implementation.cache_tag is None".into());
    }
    let mut filename = format!("{base}{sep}{}", string_value(tag)?);
    let opt = string_value(optimization)?;
    if !opt.is_empty() {
        if !opt.chars().all(char::is_alphanumeric) {
            return Err(format!(
                "ValueError: {} is not alphanumeric",
                optimization.clone().python_repr(state)?
            )
            .into());
        }
        filename.push_str(".opt-");
        filename.push_str(opt);
    }
    filename.push_str(".pyc");
    // importlib's POSIX _path_join drops empty components before stripping
    // trailing separators. This also determines its behavior for root paths.
    let join = |parts: &[&str]| {
        parts
            .iter()
            .filter(|p| !p.is_empty())
            .map(|p| p.trim_end_matches('/'))
            .collect::<Vec<_>>()
            .join("/")
    };
    let cache = if matches!(prefix, Value::None) {
        join(&[head, "__pycache__", &filename])
    } else {
        let absolute = if head.starts_with('/') {
            head.to_owned()
        } else {
            let cwd = std::env::current_dir().map_err(file_error)?;
            join(&[cwd.to_str().ok_or("ValueError: cwd is not UTF-8")?, head])
        };
        join(&[
            string_value(prefix)?,
            absolute.trim_start_matches('/'),
            &filename,
        ])
    };
    Ok(Value::text(cache))
}
