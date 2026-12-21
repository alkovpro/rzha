//! Static linking for unconditional source imports. No bytecode or interpreter.
use crate::{
    compiler,
    resolver::{absolute_from, Kind, Resolver},
};
use rustpython_parser::{ast, ast::Ranged, Parse};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, PartialEq)]
enum Binding {
    Name(String),
    Module(String),
}
type Bindings = BTreeMap<String, Binding>;

// Python keeps code-object names and identifier-like string constants interned
// before the first statement of an imported module runs.
#[derive(Default)]
struct CodeStrings(BTreeSet<String>, BTreeSet<String>);

impl rustpython_ast::Visitor for CodeStrings {
    fn visit_expr_name(&mut self, n: ast::ExprName) {
        self.0.insert(n.id.to_string());
    }
    fn visit_expr_attribute(&mut self, n: ast::ExprAttribute) {
        self.0.insert(n.attr.to_string());
        self.generic_visit_expr_attribute(n);
    }
    fn visit_expr_constant(&mut self, n: ast::ExprConstant) {
        if let ast::Constant::Str(value) = n.value {
            if value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                self.0.insert(value);
            }
        }
    }
    fn visit_stmt_class_def(&mut self, n: ast::StmtClassDef) {
        self.0.insert(n.name.to_string());
        self.generic_visit_stmt_class_def(n);
    }
    fn visit_stmt_function_def(&mut self, n: ast::StmtFunctionDef) {
        self.0.insert(n.name.to_string());
        let declared = declared_globals(&n);
        if !declared.is_empty() {
            let assigned = crate::closure_scope::Names::function(&n).bound;
            self.1.extend(declared.intersection(&assigned).cloned());
            self.1.extend(global_imports(&n));
        }
        self.generic_visit_stmt_function_def(n);
    }
    fn visit_arguments(&mut self, n: ast::Arguments) {
        for item in n.posonlyargs.into_iter().chain(n.args).chain(n.kwonlyargs) {
            self.visit_arg(item.def);
            if let Some(default) = item.default {
                self.visit_expr(*default);
            }
        }
        for arg in [n.vararg, n.kwarg].into_iter().flatten() {
            self.visit_arg(*arg);
        }
    }
    fn visit_arg(&mut self, n: ast::Arg) {
        self.0.insert(n.arg.to_string());
        if let Some(annotation) = n.annotation {
            self.visit_expr(*annotation);
        }
    }
    fn visit_alias(&mut self, n: ast::Alias) {
        self.0.insert(n.name.to_string());
        if let Some(alias) = n.asname {
            self.0.insert(alias.to_string());
        }
    }
    fn visit_keyword(&mut self, n: ast::Keyword) {
        if let Some(keyword) = n.arg {
            self.0.insert(keyword.to_string());
        }
        self.visit_expr(n.value);
    }
    fn visit_comprehension(&mut self, n: ast::Comprehension) {
        self.visit_expr(n.target);
        self.visit_expr(n.iter);
        for condition in n.ifs {
            self.visit_expr(condition);
        }
    }
    fn visit_excepthandler_except_handler(&mut self, n: ast::ExceptHandlerExceptHandler) {
        if let Some(name) = &n.name {
            self.0.insert(name.to_string());
        }
        self.generic_visit_excepthandler_except_handler(n);
    }
}

struct Linker<'a> {
    bootstrap_aliases: crate::bootstrap_aliases::Aliases,
    resolver: &'a Resolver,
    opcodes: Option<crate::resolver::OpcodeMetadata>,
    ssl_contexts: Vec<(i32, u64, u64, i32, i32)>,
    code_strings: BTreeMap<String, BTreeSet<String>>,
    star_exports: BTreeMap<String, Vec<String>>,
    star_sources: BTreeMap<String, Vec<String>>,
    reflected_reexports: BTreeSet<(String, String)>,
    child_publications: BTreeMap<String, String>,
    active: BTreeMap<String, Bindings>,
    declared_classes: BTreeMap<String, Bindings>,
    cycle_functions: BTreeMap<String, Bindings>,
    imported_cycle_functions: BTreeSet<(String, String)>,
    declared_fields: BTreeMap<String, BTreeSet<String>>,
    dynamic_exports: BTreeSet<String>,
    relative_import_names: BTreeSet<(String, String)>,
    late_module_aliases: BTreeSet<(String, String)>,
    late_imports: BTreeSet<(String, String)>,
    nested_sources: std::collections::VecDeque<String>,
    local_from_slots: BTreeSet<String>,
    global_import_slots: BTreeSet<String>,
    cache: BTreeMap<String, Bindings>,
    flat: Vec<ast::Stmt>,
    origins: Vec<compiler::Origin>,
    entry: PathBuf,
}

fn builtin_namespace(name: &str) -> bool {
    matches!(
        name,
        "builtins"
            | "_imp"
            | "_multiprocessing"
            | "_posixshmem"
            | "marshal"
            | "_blake2"
            | "_sha1"
            | "_md5"
            | "_sha256"
            | "_sha512"
            | "_sha3"
            | "readline"
            | "_tokenize"
            | "_opcode"
            | "_hashlib"
            | "_asyncio"
            | "_contextvars"
            | "_ssl"
            | "unicodedata"
            | "zlib"
            | "binascii"
            | "_socket"
            | "_string"
            | "posix"
            | "_locale"
            | "_weakref"
            | "_collections"
            | "atexit"
            | "gc"
            | "_thread"
            | "time"
            | "errno"
            | "_signal"
            | "fcntl"
            | "select"
            | "grp"
            | "pwd"
    )
}

pub(crate) fn symbol(module: &str, name: &str) -> String {
    format!(
        "__pyr_{}_{}",
        module
            .as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        name
    )
}
fn copy_slot(range: ast::text_size::TextRange, target: &str, source: &str) -> ast::Stmt {
    ast::Stmt::Assign(ast::StmtAssign {
        range,
        targets: vec![ast::Expr::Name(ast::ExprName {
            range,
            id: target.into(),
            ctx: ast::ExprContext::Store,
        })],
        value: Box::new(ast::Expr::Name(ast::ExprName {
            range,
            id: source.into(),
            ctx: ast::ExprContext::Load,
        })),
        type_comment: None,
    })
}
// A bare dotted import initializes the leaf but binds the root package.
fn module_binding(alias: &ast::Alias) -> (&str, &str) {
    let path = alias.name.as_str();
    match &alias.asname {
        Some(local) => (local.as_str(), path),
        None => {
            let root = path.split('.').next().unwrap();
            (root, root)
        }
    }
}
fn bind(
    bindings: &mut Bindings,
    imported: &mut BTreeMap<String, String>,
    name: &str,
    origin: &str,
    value: Binding,
) -> Result<(), String> {
    if bindings.contains_key(name)
        && (imported.get(name).map(String::as_str) != Some(origin)
            || bindings.get(name) != Some(&value))
    {
        return Err(format!(
            "import binding would shadow an existing name: {name}"
        ));
    }
    bindings.insert(name.into(), value);
    imported.insert(name.into(), origin.into());
    Ok(())
}

// The import has already executed and the linker rejects deletion/rebinding
// of imported names. A missing-name fallback with no else is unreachable.
fn redundant_import_fallback(
    stmt: &ast::Stmt,
    bindings: &Bindings,
    imported: &BTreeMap<String, String>,
) -> bool {
    let ast::Stmt::If(branch) = stmt else {
        return false;
    };
    let ast::Expr::Compare(test) = branch.test.as_ref() else {
        return false;
    };
    if let ast::Expr::Name(receiver) = test.left.as_ref() {
        let key = receiver.id.as_str();
        return branch.orelse.is_empty()
            && matches!(test.ops.as_slice(), [ast::CmpOp::Is])
            && matches!(test.comparators.as_slice(), [ast::Expr::Constant(c)] if c.value == ast::Constant::None)
            && imported.contains_key(key)
            && matches!(bindings.get(key), Some(Binding::Name(slot)) if slot.starts_with("@class:"));
    }
    let ast::Expr::Constant(key) = test.left.as_ref() else {
        return false;
    };
    let ast::Constant::Str(key) = &key.value else {
        return false;
    };
    let [ast::Expr::Call(call)] = test.comparators.as_slice() else {
        return false;
    };
    branch.orelse.is_empty()
        && matches!(test.ops.as_slice(), [ast::CmpOp::NotIn])
        && matches!(call.func.as_ref(), ast::Expr::Name(n) if n.id.as_str()=="globals")
        && call.args.is_empty()
        && call.keywords.is_empty()
        && !bindings.contains_key("globals")
        && imported.contains_key(key)
}

fn normalize_coroutine(stmt: ast::Stmt) -> ast::Stmt {
    match stmt {
        ast::Stmt::ClassDef(mut class) => {
            class.body = class.body.into_iter().map(normalize_coroutine).collect();
            ast::Stmt::ClassDef(class)
        }
        ast::Stmt::AsyncFunctionDef(f) if f.decorator_list.is_empty() => {
            ast::Stmt::FunctionDef(ast::StmtFunctionDef {
                range: f.range,
                name: f.name,
                args: f.args,
                body: f.body,
                returns: f.returns,
                type_comment: f.type_comment,
                type_params: f.type_params,
                decorator_list: vec![ast::Expr::Name(ast::ExprName {
                    range: f.range,
                    id: "@coroutine-body".into(),
                    ctx: ast::ExprContext::Load,
                })],
            })
        }
        other => other,
    }
}

// Accept an immutable literal export list. Debian's _collections_abc uses a
// list literal in the same role; verify the installed source only binds it once.
fn literal_exports(suite: &[ast::Stmt], allow_list: bool) -> Option<Vec<String>> {
    #[derive(Default)]
    struct References(usize);
    impl rustpython_ast::Visitor for References {
        fn visit_expr_name(&mut self, n: ast::ExprName) {
            if n.id.as_str() == "__all__" {
                self.0 += 1;
            }
        }
    }
    let items = suite.iter().find_map(|stmt| match stmt {
        ast::Stmt::Assign(a) if matches!(a.targets.as_slice(), [ast::Expr::Name(n)] if n.id.as_str()=="__all__") =>
            match a.value.as_ref() {
                ast::Expr::Tuple(t) => Some(&t.elts),
                ast::Expr::List(l) if allow_list => Some(&l.elts),
                _ => None,
            },
        _ => None,
    })?;
    let mut refs = References::default();
    for stmt in suite {
        rustpython_ast::Visitor::visit_stmt(&mut refs, stmt.clone());
    }
    if refs.0 != 1 {
        return None;
    }
    items
        .iter()
        .map(|expr| match expr {
            ast::Expr::Constant(c) => match &c.value {
                ast::Constant::Str(s) => Some(s.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

// A source module may itself raise ImportError during initialization. Keep
// that initialization inside the handler, even when its file is known to exist.
fn guarded_module(t: &ast::StmtTry) -> Option<(&str, &str)> {
    let ([ast::Stmt::Import(import), ..], [ast::ExceptHandler::ExceptHandler(h)]) =
        (t.body.as_slice(), t.handlers.as_slice())
    else {
        return None;
    };
    let [alias] = import.names.as_slice() else {
        return None;
    };
    let local = alias.asname.as_ref().unwrap_or(&alias.name).as_str();
    ((!alias.name.contains('.') || alias.asname.is_some())
        && t.finalbody.is_empty()
        && matches!(h.type_.as_deref(),Some(ast::Expr::Name(n)) if n.id.as_str()=="ImportError"))
    .then_some((alias.name.as_str(), local))
}
fn boolean_assignment(body: &[ast::Stmt], name: &str, value: bool) -> bool {
    matches!(body,[ast::Stmt::Assign(a)] if matches!(a.targets.as_slice(),[ast::Expr::Name(n)] if n.id.as_str()==name)
        && matches!(a.value.as_ref(),ast::Expr::Constant(k) if k.value==ast::Constant::Bool(value)))
}

// subprocess chooses mutually exclusive methods at class-definition time and
// also uses the same private platform flag in their bodies.
fn posix_branches(body: Vec<ast::Stmt>) -> Vec<ast::Stmt> {
    let mut result = Vec::new();
    for mut stmt in body {
        match &mut stmt {
            ast::Stmt::If(i) => {
                let windows = |test: &ast::Expr| matches!(test,ast::Expr::Name(n) if n.id.as_str()=="_mswindows");
                if windows(&i.test)
                    || matches!(i.test.as_ref(),ast::Expr::BoolOp(b) if b.op==ast::BoolOp::And && b.values.first().is_some_and(windows))
                {
                    result.extend(posix_branches(std::mem::take(&mut i.orelse)));
                    continue;
                }
                i.body = posix_branches(std::mem::take(&mut i.body));
                i.orelse = posix_branches(std::mem::take(&mut i.orelse));
            }
            ast::Stmt::FunctionDef(f) if !function_locals(f).contains("_mswindows") => {
                f.body = posix_branches(std::mem::take(&mut f.body))
            }
            ast::Stmt::ClassDef(c) if !compiler::assigned_names(&c.body).contains("_mswindows") => {
                c.body = posix_branches(std::mem::take(&mut c.body))
            }
            ast::Stmt::Try(t) => {
                t.body = posix_branches(std::mem::take(&mut t.body));
                t.finalbody = posix_branches(std::mem::take(&mut t.finalbody));
                t.orelse = posix_branches(std::mem::take(&mut t.orelse));
                for ast::ExceptHandler::ExceptHandler(h) in &mut t.handlers {
                    h.body = posix_branches(std::mem::take(&mut h.body));
                }
            }
            ast::Stmt::For(f) => {
                f.body = posix_branches(std::mem::take(&mut f.body));
                f.orelse = posix_branches(std::mem::take(&mut f.orelse));
            }
            ast::Stmt::With(w) => w.body = posix_branches(std::mem::take(&mut w.body)),
            ast::Stmt::While(w) => {
                w.body = posix_branches(std::mem::take(&mut w.body));
                w.orelse = posix_branches(std::mem::take(&mut w.orelse));
            }
            _ => (),
        }
        result.push(stmt);
    }
    result
}

fn module_hasattr<'a>(test: &'a ast::Expr, module: &str) -> Option<&'a str> {
    let ast::Expr::Call(c) = test else {
        return None;
    };
    if !matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="hasattr")
        || !c.keywords.is_empty()
    {
        return None;
    }
    match c.args.as_slice() {
        [ast::Expr::Name(n), ast::Expr::Constant(k)] if n.id.as_str() == module => match &k.value {
            ast::Constant::Str(name) => Some(name),
            _ => None,
        },
        _ => None,
    }
}
// On a target-dependent path, keep the os.name comparison and Python's
// short-circuit evaluation. Resolve missing module fields only on entry.
fn tests_target_platform(expr: &ast::Expr, bindings: &Bindings, locals: &BTreeSet<String>) -> bool {
    match expr {
        ast::Expr::BoolOp(b) if b.op == ast::BoolOp::And => b
            .values
            .iter()
            .any(|part| tests_target_platform(part, bindings, locals)),
        ast::Expr::Compare(c)
            if matches!(c.ops.as_slice(), [ast::CmpOp::Eq | ast::CmpOp::NotEq])
                && matches!(c.comparators.as_slice(),[ast::Expr::Constant(k)] if matches!(&k.value,ast::Constant::Str(_))) =>
        {
            matches!(c.left.as_ref(),ast::Expr::Attribute(a) if
                matches!(a.value.as_ref(),ast::Expr::Name(n) if !locals.contains(n.id.as_str()) && matches!(bindings.get(n.id.as_str()),Some(Binding::Module(m)) if matches!((m.as_str(),a.attr.as_str()),("os","name")|("sys","platform")))))
        }
        _ => false,
    }
}
// Script guards run in the entry module, while imports see the qualified name.
fn script_guard(test: &ast::Expr, module: &str) -> Option<bool> {
    let ast::Expr::Compare(c) = test else {
        return None;
    };
    let [right] = c.comparators.as_slice() else {
        return None;
    };
    let matches = |a: &ast::Expr, b: &ast::Expr| {
        matches!(a, ast::Expr::Name(n) if n.id.as_str() == "__name__")
            && matches!(b, ast::Expr::Constant(k) if matches!(&k.value, ast::Constant::Str(v) if v == "__main__"))
    };
    if !matches(&c.left, right) && !matches(right, &c.left) {
        return None;
    }
    match c.ops.as_slice() {
        [ast::CmpOp::Eq] => Some(module == "__main__"),
        [ast::CmpOp::NotEq] => Some(module != "__main__"),
        _ => None,
    }
}

impl Linker<'_> {
    // A literal import_module call adds a build dependency, but its initializer
    // still runs only when the call executes. Scan newly linked modules as well.
    fn link_literal_module_calls(&mut self) -> Result<(), String> {
        struct Calls {
            slot: String,
            targets: BTreeSet<String>,
        }
        impl rustpython_ast::Visitor for Calls {
            fn visit_expr_call(&mut self, call: ast::ExprCall) {
                if matches!(call.func.as_ref(), ast::Expr::Name(n) if n.id.as_str() == self.slot) {
                    let literal = |pos: usize, key: &str| {
                        let arg = call.args.get(pos).or_else(|| {
                            call.keywords
                                .iter()
                                .find(|k| k.arg.as_ref().is_some_and(|n| n.as_str() == key))
                                .map(|k| &k.value)
                        })?;
                        match arg {
                            ast::Expr::Constant(c) => {
                                if let ast::Constant::Str(s) = &c.value {
                                    Some(s.as_str())
                                } else {
                                    None
                                }
                            }
                            _ => None,
                        }
                    };
                    if let Some(name) = literal(0, "name") {
                        let tail = name.trim_start_matches('.');
                        let level = (name.len() - tail.len()) as u32;
                        if let Ok(target) = absolute_from(
                            literal(1, "package").unwrap_or(""),
                            level,
                            (!tail.is_empty()).then_some(tail),
                        ) {
                            self.targets.insert(target);
                        }
                    }
                }
                self.generic_visit_expr_call(call);
            }
        }
        let mut start = 0;
        while start < self.flat.len() {
            let mut calls = Calls {
                slot: symbol("importlib", "import_module"),
                targets: BTreeSet::new(),
            };
            let end = self.flat.len();
            for stmt in &self.flat[start..end] {
                rustpython_ast::Visitor::visit_stmt(&mut calls, stmt.clone());
            }
            for target in calls.targets {
                if !self.cache.contains_key(&target)
                    && self.resolver.resolve(&target).kind != Kind::Missing
                {
                    self.load(&target)?;
                }
            }
            self.link_nested_sources()?;
            start = end;
        }
        Ok(())
    }
    fn link_nested_sources(&mut self) -> Result<(), String> {
        while let Some(name) = self.nested_sources.pop_front() {
            self.load(&name)
                .map_err(|e| format!("nested import of {name}: {e}"))?;
        }
        Ok(())
    }
    fn emit_import(
        &mut self,
        owner: &str,
        module: &str,
        range: ast::text_size::TextRange,
        path: &Path,
    ) {
        for stmt in initialization(module, range) {
            self.flat.push(stmt);
            self.origins
                .push(compiler::Origin::new(owner, path.display()));
        }
    }
    fn load(&mut self, name: &str) -> Result<Bindings, String> {
        if let Some(&canonical) = self.bootstrap_aliases.get(name) {
            return self.load(canonical);
        }
        if let Some(partial) = self.active.get(name) {
            // Plain import binds the module even while its initializer runs.
            // Only slots reached so far can resolve statically in this cycle.
            // The completed namespace replaces this snapshot when load returns.
            let mut snapshot = partial.clone();
            if let Some(previous) = self.cache.get(name) {
                for (child, binding) in previous {
                    if matches!(binding, Binding::Module(target) if target.rsplit_once('.') == Some((name, child.as_str())))
                    {
                        snapshot
                            .entry(child.clone())
                            .or_insert_with(|| binding.clone());
                    }
                }
            }
            if let Some(fields) = self.declared_fields.get(name) {
                for key in fields {
                    if !snapshot.contains_key(key) {
                        snapshot.insert(format!("@pending:{key}"), Binding::Module(name.into()));
                    }
                }
            }
            // A module object can escape during initialization. Publish its remaining
            // functions when their definitions run, just like imports of those names.
            if let Some(functions) = self.cycle_functions.get(name) {
                for key in functions.keys().filter(|key| !partial.contains_key(*key)) {
                    snapshot.insert(format!("@pending:{key}"), Binding::Module(name.into()));
                    self.imported_cycle_functions
                        .insert((name.into(), key.clone()));
                }
            }
            // An initializer may encounter a cycle before a later star import.
            // Discover literal export names without executing the provider.
            for source in self.star_sources.remove(name).unwrap_or_default() {
                if !self.star_exports.contains_key(&source) {
                    let resolved = self.resolver.resolve(&source);
                    if resolved.kind == Kind::Source {
                        let path = resolved.path.unwrap();
                        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
                        let tree = ast::Suite::parse(&text, &path.display().to_string())
                            .map_err(|e| e.to_string())?;
                        if let Some(keys) = literal_exports(&tree, false) {
                            self.star_exports.insert(source.clone(), keys);
                        }
                    }
                }
                if let Some(keys) = self.star_exports.get(&source) {
                    let pending = self.declared_fields.entry(name.to_string()).or_default();
                    for key in keys {
                        if !snapshot.contains_key(key) {
                            pending.insert(key.clone());
                            self.reflected_reexports.insert((name.into(), key.clone()));
                            snapshot
                                .insert(format!("@pending:{key}"), Binding::Module(name.into()));
                        }
                    }
                }
            }
            self.cache.insert(name.into(), snapshot);
            return Ok(partial.clone());
        }
        if let Some(exports) = self.cache.get(name) {
            return Ok(exports.clone());
        }
        let resolved = self.resolver.resolve(name);
        if matches!(name, "_locale" | "posix") && resolved.kind == Kind::Builtin {
            // Preserve the distinction between absent optional exports and
            // present C functions for which the backend has no implementation.
            let fields = if name == "posix" {
                &self.resolver.posix_exports
            } else {
                &self.resolver.locale_exports
            };
            let exports: Bindings = fields
                .iter()
                .map(|(attr, value)| {
                    let slot = value.map_or_else(
                        || {
                            if name == "posix" && attr == "environ" {
                                "@posix-field:environ".into()
                            } else if name == "posix"
                                && matches!(
                                    attr.as_str(),
                                    "putenv"
                                        | "getuid"
                                        | "fspath"
                                        | "register_at_fork"
                                        | "fork"
                                        | "waitpid"
                                        | "_exit"
                                )
                            {
                                format!("@posix.{attr}")
                            } else {
                                format!("@native:{name}.{attr}")
                            }
                        },
                        |i| format!("@native-int:{i}"),
                    );
                    (attr.clone(), Binding::Name(slot))
                })
                .collect();
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if matches!(name, "errno" | "_signal") && resolved.kind == Kind::Builtin {
            let mut exports = Bindings::new();
            let mut source = String::new();
            let constants = if name == "errno" {
                &self.resolver.errno_constants
            } else {
                &self.resolver.signal.constants
            };
            for (key, value) in constants {
                let slot = symbol(name, key);
                source.push_str(&format!("{slot} = {value}\n"));
                exports.insert(key.clone(), Binding::Name(slot));
            }
            if name == "errno" {
                // Retain aliases and the target dictionary's iteration order.
                let slot = symbol(name, "errorcode");
                let codes = self
                    .resolver
                    .errno_codes
                    .iter()
                    .map(|(n, key)| format!("{n}:{key:?}"))
                    .collect::<Vec<_>>()
                    .join(",");
                source.push_str(&format!("{slot} = {{{codes}}}\n"));
                exports.insert("errorcode".into(), Binding::Name(slot));
            } else {
                for key in &self.resolver.signal.exports {
                    if key == "valid_signals" {
                        let slot = symbol(name, key);
                        let numbers = self
                            .resolver
                            .signal
                            .valid
                            .iter()
                            .map(i64::to_string)
                            .collect::<Vec<_>>()
                            .join(",");
                        source.push_str(&format!("def {slot}():\n    return {{{numbers}}}\n"));
                        exports.insert(key.clone(), Binding::Name(slot));
                    } else {
                        exports
                            .entry(key.clone())
                            .or_insert_with(|| Binding::Name(format!("@native:_signal.{key}")));
                    }
                }
            }
            let suite = ast::Suite::parse(&source, name).map_err(|e| e.to_string())?;
            self.origins.extend(
                suite
                    .iter()
                    .map(|_| compiler::Origin::new(name, format!("<{name}>"))),
            );
            self.flat.extend(suite);
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_string" && resolved.kind == Kind::Builtin {
            let exports = Bindings::from([
                (
                    "formatter_parser".into(),
                    Binding::Name("@_string.formatter_parser".into()),
                ),
                (
                    "formatter_field_name_split".into(),
                    Binding::Name("@_string.formatter_field_name_split".into()),
                ),
            ]);
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "fcntl"
            && self.resolver.stdlib_extension(name)
            && !self.resolver.fcntl_constants.is_empty()
        {
            let mut exports: Bindings = self
                .resolver
                .fcntl_constants
                .iter()
                .map(|(k, v)| (k.clone(), Binding::Name(format!("@native-int:{v}"))))
                .collect();
            exports.insert("fcntl".into(), Binding::Name("@fcntl.fcntl".into()));
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if matches!(name, "grp" | "pwd") && self.resolver.stdlib_extension(name) {
            let key = if name == "grp" {
                "getgrnam"
            } else {
                "getpwnam"
            };
            let mut exports =
                Bindings::from([(key.into(), Binding::Name(format!("@{name}.{key}")))]);
            if name == "pwd" {
                exports.insert("getpwuid".into(), Binding::Name("@pwd.getpwuid".into()));
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_asyncio" && self.resolver.stdlib_extension(name) {
            let mut hooks: Bindings = ["_get_running_loop", "_set_running_loop"]
                .into_iter()
                .map(|key| (key.into(), Binding::Name(format!("@asyncio.{key}"))))
                .collect();
            hooks.insert(
                "task_coroutine".into(),
                Binding::Name("@asyncio.task_coroutine".into()),
            );
            let converts = self.resolver.future_converts_stop_iteration()?;
            hooks.insert(
                "convert_stop_iteration".into(),
                Binding::Name(format!("@native-int:{}", u8::from(converts))),
            );
            self.active.insert(name.into(), hooks.clone());
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_asyncio>"));
            let mut exports =
                self.module_source(name, "", path, include_str!("asyncio_adapter.py"), hooks)?;
            self.active.remove(name);
            exports.retain(|key, _| {
                matches!(
                    key.as_str(),
                    "Future"
                        | "Task"
                        | "_register_task"
                        | "_unregister_task"
                        | "_all_tasks"
                        | "_current_tasks"
                        | "_enter_task"
                        | "_leave_task"
                        | "_get_running_loop"
                        | "_set_running_loop"
                        | "get_running_loop"
                        | "get_event_loop"
                        | "_get_event_loop"
                        | "__file__"
                        | "__name__"
                        | "__package__"
                )
            });
            if self
                .resolver
                .version
                .as_ref()
                .is_some_and(|v| (v.0, v.1) >= (3, 12))
            {
                if let Some(scheduled) = exports.remove("_all_tasks") {
                    exports.insert("_scheduled_tasks".into(), scheduled);
                }
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_contextvars" && self.resolver.stdlib_extension(name) {
            let exports: Bindings = ["ContextVar", "Context", "Token", "copy_context"]
                .into_iter()
                .map(|k| (k.into(), Binding::Name(format!("@contextvars.{k}"))))
                .collect();
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_lzma" && self.resolver.stdlib_extension(name) {
            let metadata = self.resolver.lzma_exports()?;
            let hooks =
                Bindings::from([("operation".into(), Binding::Name("@lzma.operation".into()))]);
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_lzma>"));
            let mut exports =
                self.module_source(name, "", path, include_str!("lzma_adapter.py"), hooks)?;
            exports.remove("operation");
            self.star_exports
                .insert(name.into(), metadata.keys().cloned().collect());
            for (key, number) in metadata {
                if let Some(n) = number {
                    exports.insert(key, Binding::Name(format!("@native-int:{n}")));
                }
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "math" && self.resolver.stdlib_extension(name) {
            let path = resolved.path.as_deref().unwrap_or(Path::new("<math>"));
            let constants = format!(
                "pi = {:?}\ne = {:?}\ntau = {:?}",
                std::f64::consts::PI,
                std::f64::consts::E,
                std::f64::consts::TAU
            );
            let mut exports = self.module_source(name, "", path, &constants, Bindings::new())?;
            for op in [
                "modf", "ceil", "floor", "log", "exp", "sqrt", "acos", "cos", "sin", "isfinite",
            ] {
                exports.insert(op.into(), Binding::Name(format!("@math.{op}")));
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "unicodedata" && self.resolver.stdlib_extension(name) {
            let exports = Bindings::from([(
                "normalize".into(),
                Binding::Name("@unicodedata.normalize".into()),
            )]);
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "marshal"
            && resolved.kind == Kind::Builtin
            && self
                .resolver
                .version
                .as_ref()
                .is_some_and(|v| (v.0, v.1) == (3, 11))
        {
            let exports = Bindings::from([
                ("version".into(), Binding::Name("@native-int:4".into())),
                ("dumps".into(), Binding::Name("@marshal.dumps".into())),
                ("loads".into(), Binding::Name("@marshal.loads".into())),
                ("load".into(), Binding::Name("@marshal.load".into())),
            ]);
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_warnings"
            && resolved.kind == Kind::Builtin
            && self.resolver.stdlib.as_ref().is_some_and(|root| {
                self.resolver.resolve("warnings").path == Some(root.join("warnings.py"))
            })
        {
            // Both import spellings must use the same filter list and warning registry.
            let high = self.load("warnings")?;
            let mut exports = Bindings::new();
            for (public, internal) in [
                ("filters", "filters"),
                ("_defaultaction", "defaultaction"),
                ("_onceregistry", "onceregistry"),
                ("warn", "warn"),
                ("warn_explicit", "warn_explicit"),
                ("_filters_mutated", "_filters_mutated"),
            ] {
                exports.insert(
                    public.into(),
                    high.get(internal)
                        .ok_or_else(|| format!("warnings source missing {internal}"))?
                        .clone(),
                );
            }
            self.emit_import(
                name,
                "warnings",
                Default::default(),
                Path::new("<_warnings>"),
            );
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_imp" && resolved.kind == Kind::Builtin {
            let mut source = self.resolver.import_metadata()?;
            if source.contains("_frozen_info =") {
                source.push_str(include_str!("frozen_info_adapter.py"));
            }
            source.push_str(include_str!("imp_adapter.py"));
            let hooks = Bindings::from([
                ("create".into(), Binding::Name("@imp.create".into())),
                (
                    "create_extension".into(),
                    Binding::Name("@imp.create_dynamic".into()),
                ),
                (
                    "exec_extension".into(),
                    Binding::Name("@imp.exec_dynamic".into()),
                ),
                (
                    "frozen_code".into(),
                    Binding::Name("@imp.frozen_code".into()),
                ),
                ("execute".into(), Binding::Name("@imp.execute".into())),
            ]);
            let mut exports = self.module_source(name, "", Path::new("<_imp>"), &source, hooks)?;
            for key in [
                "create",
                "execute",
                "create_extension",
                "exec_extension",
                "_frozen_info",
                "frozen_code",
                "_errno_doc",
                "_errno_constants",
                "_errno_codes",
                "_builtins",
                "_frozen",
                "_available",
                "_suffixes",
                "__file__",
            ] {
                exports.remove(key);
            }
            if self
                .resolver
                .version
                .as_ref()
                .is_some_and(|v| (v.0, v.1) == (3, 11))
            {
                exports.insert(
                    "source_hash".into(),
                    Binding::Name("@imp.source_hash".into()),
                );
            }
            exports.insert(
                "_fix_co_filename".into(),
                Binding::Name("@imp.fix_filename".into()),
            );
            for key in ["acquire_lock", "release_lock", "lock_held"] {
                exports.insert(key.into(), Binding::Name(format!("@implock.{key}")));
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_tokenize"
            && resolved.kind == Kind::Builtin
            && self
                .resolver
                .version
                .as_ref()
                .is_some_and(|v| (v.0, v.1) == (3, 11))
        {
            let exports = Bindings::from([(
                "TokenizerIter".into(),
                Binding::Name("@_tokenize.TokenizerIter".into()),
            )]);
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if matches!(name, "opcode" | "_opcode")
            && self
                .resolver
                .version
                .as_ref()
                .is_some_and(|v| (v.0, v.1) == (3, 11))
            && self.resolver.stdlib_extension("_opcode")
        {
            if name == "_opcode" {
                self.opcodes = Some(self.resolver.opcode_metadata()?);
                let exports = Bindings::from([(
                    "stack_effect".into(),
                    Binding::Name("@opcode.stack_effect".into()),
                )]);
                self.cache.insert(name.into(), exports.clone());
                return Ok(exports);
            }
            if name == "opcode"
                && self
                    .resolver
                    .stdlib
                    .as_ref()
                    .is_some_and(|root| resolved.path == Some(root.join("opcode.py")))
            {
                self.load("_opcode")?;
                let data = self.opcodes.as_mut().unwrap();
                let source = std::mem::take(&mut data.source);
                self.star_exports
                    .insert(name.into(), std::mem::take(&mut data.exports));
                let mut exports = self.module_source(
                    name,
                    "",
                    resolved.path.as_ref().unwrap(),
                    &source,
                    Bindings::new(),
                )?;
                exports.insert(
                    "stack_effect".into(),
                    Binding::Name("@opcode.stack_effect".into()),
                );
                self.cache.insert(name.into(), exports.clone());
                return Ok(exports);
            }
        }
        if name == "readline"
            && self.resolver.platform.as_deref() == Some("linux")
            && self.resolver.stdlib_extension(name)
        {
            let exports: Bindings = [
                "get_completer",
                "set_completer",
                "parse_and_bind",
                "get_line_buffer",
                "insert_text",
                "get_completer_delims",
                "set_completer_delims",
            ]
            .into_iter()
            .map(|key| (key.to_owned(), Binding::Name(format!("@readline.{key}"))))
            .collect();
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "zlib" && self.resolver.stdlib_extension(name) {
            let path = resolved.path.as_deref().unwrap_or(Path::new("<zlib>"));
            let hooks =
                Bindings::from([("checksum".into(), Binding::Name("@zlib.checksum".into()))]);
            let mut exports =
                self.module_source(name, "", path, include_str!("zlib_adapter.py"), hooks)?;
            exports.remove("checksum");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_posixsubprocess"
            && self.resolver.platform.as_deref() == Some("linux")
            && self
                .resolver
                .version
                .as_ref()
                .is_some_and(|v| (v.0, v.1) == (3, 11))
            && self.resolver.stdlib_extension(name)
        {
            let path = resolved
                .path
                .as_deref()
                .unwrap_or(Path::new("<_posixsubprocess>"));
            let hooks = Bindings::from([(
                "spawn_native".into(),
                Binding::Name("@spawn.fork_exec".into()),
            )]);
            let mut exports = self.module_source(
                name,
                "",
                path,
                "def fork_exec(*args):\n    return spawn_native(*args)\n",
                hooks,
            )?;
            exports.remove("spawn_native");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "mmap"
            && self.resolver.platform.as_deref() == Some("linux")
            && self.resolver.stdlib_extension(name)
        {
            let path = resolved.path.as_deref().unwrap_or(Path::new("<mmap>"));
            let constants = self.resolver.mmap_constants()?;
            let mut source = String::new();
            for (key, value) in &constants {
                source.push_str(&format!("{key} = {value}\n"));
            }
            source.push_str("error = OSError\n");
            let (Some(flags), Some(read), Some(write), Some(access)) = (
                constants.get("MAP_SHARED"),
                constants.get("PROT_READ"),
                constants.get("PROT_WRITE"),
                constants.get("ACCESS_DEFAULT"),
            ) else {
                return Err("target mmap does not publish its POSIX defaults".into());
            };
            source.push_str(&include_str!("mmap_adapter.py").replace(
                "flags=MAP_SHARED, prot=PROT_READ | PROT_WRITE, access=ACCESS_DEFAULT",
                &format!("flags={flags}, prot={}, access={access}", read | write),
            ));
            let hooks =
                Bindings::from([("operation".into(), Binding::Name("@mmap.operation".into()))]);
            let mut exports = self.module_source(name, "", path, &source, hooks)?;
            exports.remove("operation");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_posixshmem"
            && self.resolver.platform.as_deref() == Some("linux")
            && self.resolver.stdlib_extension(name)
        {
            let path = resolved
                .path
                .as_deref()
                .unwrap_or(Path::new("<_posixshmem>"));
            let hooks =
                Bindings::from([("shm_native".into(), Binding::Name("@shm.operation".into()))]);
            let source = "def shm_open(path, flags, mode=511):\n    return shm_native(path,flags,mode)\ndef shm_unlink(path):\n    return shm_native(path)\n";
            let mut exports = self.module_source(name, "", path, source, hooks)?;
            exports.remove("shm_native");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_multiprocessing"
            && self.resolver.platform.as_deref() == Some("linux")
            && self.resolver.stdlib_extension(name)
        {
            let (flags, sem_max) = self.resolver.multiprocessing_metadata()?;
            let mut source = format!(
                "flags = {}\n",
                serde_json::to_string(&flags).map_err(|e| e.to_string())?
            );
            let mut hooks = Bindings::new();
            if flags.get("HAVE_SEM_OPEN") == Some(&1) {
                if let Some(limit) = sem_max {
                    source.push_str(
                        &include_str!("semlock_adapter.py")
                            .replace("target_max", &limit.to_string()),
                    );
                    hooks.insert("operation".into(), Binding::Name("@mp.semlock".into()));
                }
                source.push_str("def sem_unlink(name, /):\n    return unlink_native(name)\n");
                hooks.insert(
                    "unlink_native".into(),
                    Binding::Name("@mp.sem_unlink".into()),
                );
            }
            let path = resolved
                .path
                .as_deref()
                .unwrap_or(Path::new("<_multiprocessing>"));
            let mut exports = self.module_source(name, "", path, &source, hooks)?;
            exports.remove("unlink_native");
            exports.remove("operation");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_blake2"
            && self.resolver.platform.as_deref() == Some("linux")
            && self.resolver.stdlib_extension(name)
        {
            let mut source = include_str!("blake2_adapter.py").to_owned();
            for (alg, max) in [("blake2b", 64), ("blake2s", 32)] {
                let upper = alg.to_ascii_uppercase();
                let salt = max / 4;
                let block = max * 2;
                source.push_str(&format!(
                    "\n{upper}_MAX_DIGEST_SIZE = {max}\n{upper}_MAX_KEY_SIZE = {max}\n{upper}_SALT_SIZE = {salt}\n{upper}_PERSON_SIZE = {salt}\nclass {alg}(_Blake2):\n    name = '{alg}'\n    block_size = {block}\n    MAX_DIGEST_SIZE = {max}\n    MAX_KEY_SIZE = {max}\n    SALT_SIZE = {salt}\n    PERSON_SIZE = {salt}\n    def __init__(self, data=b'', /, *, digest_size={max}, key=b'', salt=b'', person=b'', fanout=1, depth=1, leaf_size=0, node_offset=0, node_depth=0, inner_size=0, last_node=False, usedforsecurity=True):\n        operation(self,'{alg}',data,digest_size,key,salt,person,fanout,depth,leaf_size,node_offset,node_depth,inner_size,last_node)\n"));
            }
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_blake2>"));
            let hooks =
                Bindings::from([("operation".into(), Binding::Name("@blake.operation".into()))]);
            let mut exports = self.module_source(name, "", path, &source, hooks)?;
            exports.remove("operation");
            exports.remove("_Blake2");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        let fixed_hashes: &[&str] = match name {
            "_sha1" => &["sha1"],
            "_md5" => &["md5"],
            "_sha256" => &["sha224", "sha256"],
            "_sha512" => &["sha384", "sha512"],
            "_sha3" => &[
                "sha3_224",
                "sha3_256",
                "sha3_384",
                "sha3_512",
                "shake_128",
                "shake_256",
            ],
            _ => &[],
        };
        if !fixed_hashes.is_empty()
            && self.resolver.platform.as_deref() == Some("linux")
            && self.resolver.stdlib_extension(name)
        {
            let mut source = include_str!("hash_adapter.py").to_owned();
            for &alg in fixed_hashes {
                let xof = alg.starts_with("shake_");
                let base = if xof { "HASHXOF" } else { "HASH" };
                source.push_str(&format!("\nclass {alg}({base}):\n"));
                if name == "_sha3" {
                    let capacity = alg.split_once('_').unwrap().1.parse::<u32>().unwrap() * 2;
                    let suffix = if xof { 31 } else { 6 };
                    source.push_str(&format!("    _capacity_bits = {capacity}\n    _rate_bits = {}\n    _suffix = b'\\x{suffix:02x}'\n    def __init__(self, data=b'', /, *, usedforsecurity=True):\n        operation(self, 'init', '{alg}', data, usedforsecurity)\n",1600-capacity));
                } else {
                    source.push_str("    pass\n");
                }
            }
            let hooks =
                Bindings::from([("operation".into(), Binding::Name("@hash.operation".into()))]);
            let path = resolved
                .path
                .as_deref()
                .unwrap_or(Path::new("<builtin hash>"));
            let mut exports = self.module_source(name, "", path, &source, hooks)?;
            for hidden in ["HASH", "HASHXOF", "UnsupportedDigestmodError", "operation"] {
                exports.remove(hidden);
            }
            if name != "_sha3" {
                for &alg in fixed_hashes {
                    let constructor = Binding::Name(format!("@hash.builtin.{name}.{alg}"));
                    let class = exports.insert(alg.into(), constructor).unwrap();
                    // CPython 3.11's _sha512 omits SHA512Type.
                    if alg != "sha512" {
                        exports.insert(format!("{}Type", alg.to_ascii_uppercase()), class);
                    }
                }
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_hashlib"
            && self.resolver.platform.as_deref() == Some("linux")
            && self.resolver.stdlib_extension(name)
        {
            let (constructors, methods) = self.resolver.hash_exports()?;
            let mut hooks = Bindings::new();
            for key in constructors.iter().map(String::as_str).chain([
                "new",
                "compare_digest",
                "hmac_operation",
                "operation",
            ]) {
                hooks.insert(key.into(), Binding::Name(format!("@hash.{key}")));
            }
            let mut source = include_str!("hash_adapter.py").to_owned();
            source.push_str(include_str!("hmac_adapter.py"));
            source.push_str(&format!(
                "\nopenssl_md_meth_names = frozenset({})\n",
                serde_json::to_string(&methods).map_err(|e| e.to_string())?
            ));
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_hashlib>"));
            let mut exports = self.module_source(name, "", path, &source, hooks)?;
            exports.remove("hmac_operation");
            exports.remove("operation");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_queue" && self.resolver.stdlib_extension(name) {
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_queue>"));
            let mut exports = self.module_source(
                name,
                "",
                path,
                include_str!("queue_adapter.py"),
                Bindings::new(),
            )?;
            exports.remove("deque");
            exports.remove("allocate_lock");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "array" && self.resolver.stdlib_extension(name) {
            let hooks =
                Bindings::from([("operation".into(), Binding::Name("@array.operation".into()))]);
            let path = resolved.path.as_deref().unwrap_or(Path::new("<array>"));
            let mut exports =
                self.module_source(name, "", path, include_str!("array_adapter.py"), hooks)?;
            exports.remove("operation");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_csv" && self.resolver.stdlib_extension(name) {
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_csv>"));
            let exports = self.module_source(
                name,
                "",
                path,
                include_str!("csv_adapter.py"),
                Bindings::new(),
            )?;
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_random" && self.resolver.stdlib_extension(name) {
            let hooks = Bindings::from([(
                "operation".into(),
                Binding::Name("@random.operation".into()),
            )]);
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_random>"));
            let mut exports =
                self.module_source(name, "", path, include_str!("random_adapter.py"), hooks)?;
            exports.remove("operation");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_bz2" && self.resolver.stdlib_extension(name) {
            let hooks =
                Bindings::from([("operation".into(), Binding::Name("@bz2.operation".into()))]);
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_bz2>"));
            let mut exports =
                self.module_source(name, "", path, include_str!("bz2_adapter.py"), hooks)?;
            exports.remove("operation");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if (name == "_struct" && self.resolver.stdlib_extension(name))
            || (name == "struct"
                && self
                    .resolver
                    .stdlib
                    .as_ref()
                    .is_some_and(|root| Some(root.join("struct.py")) == resolved.path))
        {
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_struct>"));
            let (source, hooks) = if name == "_struct" {
                (
                    include_str!("struct_adapter.py"),
                    Bindings::from([(
                        "operation".into(),
                        Binding::Name("@struct.operation".into()),
                    )]),
                )
            } else {
                (
                    "from _struct import Struct, pack, unpack, unpack_from, calcsize, error",
                    Bindings::new(),
                )
            };
            let mut exports = self.module_source(name, "", path, source, hooks)?;
            exports.remove("operation");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "binascii" && self.resolver.stdlib_extension(name) {
            let hooks = Bindings::from([
                ("checksum".into(), Binding::Name("@zlib.checksum".into())),
                ("convert".into(), Binding::Name("@binascii.convert".into())),
                (
                    "strict_excess".into(),
                    Binding::Name(format!(
                        "@native-bool:{}",
                        self.resolver.strict_excess_padding()?
                    )),
                ),
            ]);
            let path = resolved.path.as_deref().unwrap_or(Path::new("<binascii>"));
            let mut exports =
                self.module_source(name, "", path, include_str!("binascii_adapter.py"), hooks)?;
            exports.retain(|k, _| {
                !matches!(
                    k.as_str(),
                    "convert" | "checksum" | "strict_excess" | "_missing"
                )
            });
            for key in ["hexlify", "b2a_hex"] {
                exports.insert(key.into(), Binding::Name(format!("@binascii.{key}")));
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_ssl" && self.resolver.stdlib_extension(name) {
            let mut exports = Bindings::new();
            let mut declarations = String::new();
            let metadata = self.resolver.ssl_metadata()?;
            for (key, v) in metadata.constants {
                let slot = if let Some(n) = v.as_i64() {
                    format!("@native-int:{n}")
                } else if let Some(b) = v.as_bool() {
                    format!("@native-bool:{b}")
                } else {
                    let literal = if let Some(s) = v.as_str() {
                        serde_json::to_string(s).map_err(|e| e.to_string())?
                    } else if let Some(items) = v.as_array() {
                        let mut s = String::from("(");
                        for item in items {
                            s.push_str(&format!(
                                "{},",
                                item.as_i64().ok_or("invalid SSL version tuple")?
                            ));
                        }
                        s.push(')');
                        s
                    } else {
                        return Err("unsupported SSL constant".into());
                    };
                    declarations.push_str(&format!("{key} = {literal}\n"));
                    continue;
                };
                exports.insert(key, Binding::Name(slot));
            }
            let path = resolved.path.as_deref().unwrap_or(Path::new("<_ssl>"));
            if !metadata.contexts.is_empty() {
                self.ssl_contexts = metadata.contexts;
                for key in [
                    "rand_status",
                    "rand_add",
                    "rand_bytes",
                    "oid_text",
                    "oid_number",
                    "context_init",
                    "context_get",
                    "context_options",
                    "context_ciphers",
                    "context_wrap_bio",
                    "context_trust",
                    "cert_paths",
                    "context_default_trust",
                    "context_chain",
                    "tls_handshake",
                    "tls_version",
                    "tls_session",
                    "tls_session_attr",
                    "tls_write",
                    "tls_read",
                    "bio_init",
                    "bio_pending",
                    "bio_eof",
                    "bio_write_eof",
                    "bio_read",
                    "bio_write",
                ] {
                    exports.insert(key.into(), Binding::Name(format!("@_ssl.{key}")));
                }
                declarations.push_str(include_str!("ssl_adapter.py"));
                if metadata.has_rand_pseudo_bytes {
                    exports.insert(
                        "rand_pseudo".into(),
                        Binding::Name("@_ssl.rand_pseudo".into()),
                    );
                    declarations
                        .push_str("\ndef RAND_pseudo_bytes(n, /):\n    return rand_pseudo(n)\n");
                }
            }
            let mut exports = self.module_source(name, "", path, &declarations, exports)?;
            exports.retain(
                |_, binding| !matches!(binding, Binding::Name(slot) if slot.starts_with("@_ssl.")),
            );
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_socket" && self.resolver.stdlib_extension(name) {
            let mut exports = Bindings::new();
            let mut public = Vec::new();
            for (key, value) in &self.resolver.socket_exports {
                let slot = if let Some(n) = value.as_i64() {
                    format!("@native-int:{n}")
                } else if let Some(b) = value.as_bool() {
                    format!("@native-bool:{b}")
                } else {
                    match key.as_str() {
                        "inet_pton" | "inet_ntop" => format!("@_socket.{key}"),
                        "error" => "@exc:OSError".into(),
                        "timeout" => "@exc:TimeoutError".into(),
                        _ => format!("@native:_socket.{key}"),
                    }
                };
                exports.insert(key.clone(), Binding::Name(slot));
                public.push(key.clone());
            }
            self.star_exports.insert(name.into(), public);
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "select" && self.resolver.stdlib_extension(name) {
            let exports: Bindings = self
                .resolver
                .select_exports
                .iter()
                .map(|(key, constant)| {
                    let slot = match constant {
                        Some(n) => format!("@native-int:{n}"),
                        None if matches!(key.as_str(), "poll" | "select") => {
                            format!("@select.{key}")
                        }
                        None => format!("@native:select.{key}"),
                    };
                    (key.clone(), Binding::Name(slot))
                })
                .collect();
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_collections" && resolved.kind == Kind::Builtin {
            let exports: Bindings = ["deque", "defaultdict", "OrderedDict"]
                .into_iter()
                .map(|key| (key.into(), Binding::Name(format!("@collections.{key}"))))
                .collect();
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_io" && resolved.kind == Kind::Builtin {
            let mut exports: Bindings = [
                "open",
                "open_code",
                "FileIO",
                "text_encoding",
                "TextIOWrapper",
                "StringIO",
            ]
            .into_iter()
            .map(|key| (key.into(), Binding::Name(format!("@io.{key}"))))
            .collect();
            let hooks =
                Bindings::from([("buffer_op".into(), Binding::Name("@io.bytesio_op".into()))]);
            let classes = self.module_source(
                name,
                "",
                Path::new("<_io>"),
                concat!(
                    include_str!("bytesio_adapter.py"),
                    "\n",
                    include_str!("newline_adapter.py")
                ),
                hooks,
            )?;
            for key in ["BytesIO", "IncrementalNewlineDecoder"] {
                exports.insert(key.into(), classes[key].clone());
            }
            if let Some(size) = self.resolver.io_buffer_size {
                exports.insert(
                    "DEFAULT_BUFFER_SIZE".into(),
                    Binding::Name(format!("@native-int:{size}")),
                );
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_codecs" && resolved.kind == Kind::Builtin {
            let exports: Bindings = self
                .resolver
                .codec_exports
                .iter()
                .map(|key| {
                    let slot = if matches!(key.as_str(), "register" | "unregister" | "lookup") {
                        format!("@codec.{key}")
                    } else {
                        format!("@native:_codecs.{key}")
                    };
                    (key.clone(), Binding::Name(slot))
                })
                .collect();
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "_abc" && resolved.kind == Kind::Builtin {
            // An import can bind a native function before the backend supports calling it.
            // Never emit a callable stub for a linked native name.
            let exports: Bindings = self
                .resolver
                .abc_exports
                .iter()
                .map(|k| (k.clone(), Binding::Name(format!("@native:_abc.{k}"))))
                .collect();
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "builtins" && resolved.kind == Kind::Builtin {
            let mut exports = Bindings::new();
            for key in [
                "bool",
                "bytes",
                "bytearray",
                "sum",
                "max",
                "min",
                "dict",
                "float",
                "frozenset",
                "int",
                "list",
                "object",
                "set",
                "tuple",
                "type",
                "Exception",
                "BaseException",
                "SystemExit",
                "Warning",
                "ResourceWarning",
                "UserWarning",
                "DeprecationWarning",
                "isinstance",
                "issubclass",
                "getattr",
                "hasattr",
                "setattr",
                "enumerate",
                "zip",
                "range",
                "super",
                "map",
                "filter",
                "all",
                "any",
                "next",
                "iter",
                "callable",
                "repr",
                "abs",
            ] {
                exports.insert(key.into(), Binding::Name(format!("@builtin.{key}")));
            }
            for key in [
                "AttributeError",
                "ChildProcessError",
                "FileNotFoundError",
                "EOFError",
                "ArithmeticError",
                "OverflowError",
                "ModuleNotFoundError",
                "ImportError",
                "IndexError",
                "InterruptedError",
                "IsADirectoryError",
                "KeyError",
                "LookupError",
                "OSError",
                "PermissionError",
                "StopAsyncIteration",
                "StopIteration",
                "TimeoutError",
                "RuntimeError",
                "TypeError",
                "UnicodeError",
                "UnicodeDecodeError",
                "ValueError",
            ] {
                exports.insert(key.into(), Binding::Name(format!("@exc:{key}")));
            }
            for key in ["len", "str"] {
                exports.insert(key.into(), Binding::Name(key.into()));
            }
            exports.insert("open".into(), Binding::Name("@builtin.open".into()));
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "functools"
            && matches!(resolved.kind, Kind::Source | Kind::Frozen)
            && self
                .resolver
                .stdlib
                .as_ref()
                .is_some_and(|root| resolved.path.as_ref() == Some(&root.join("functools.py")))
        {
            return self.functools(resolved.path.as_deref().unwrap());
        }
        if self.namespace_adapter(name) {
            let path = resolved.path.as_deref().unwrap();
            if name == "signal" {
                let (source, wrappers) = self.resolver.signal_source(path)?;
                let unavailable = wrappers
                    .into_iter()
                    .map(|key| {
                        let slot = format!("@native:signal.{key}");
                        (key, Binding::Name(slot))
                    })
                    .collect();
                let exports = self.module_source(name, "", path, &source, unavailable)?;
                self.cache.insert(name.into(), exports.clone());
                return Ok(exports);
            }
            let (source, builtins) = match name {
                "re" => (
                    include_str!("re_adapter.py"),
                    ["compile", "search", "escape", "sub"]
                        .into_iter()
                        .map(|op| (format!("regex_{op}"), Binding::Name(format!("@regex.{op}"))))
                        .chain(["Pattern", "Match"].into_iter().map(|kind| {
                            (
                                format!("regex_{kind}"),
                                Binding::Name(format!("@regex.{kind}")),
                            )
                        }))
                        .collect(),
                ),
                "tracemalloc" => (
                    include_str!("trace_adapter.py"),
                    [
                        "begin_trace",
                        "end_trace",
                        "clear_trace_records",
                        "trace_limit",
                        "trace_active",
                        "allocation_trace",
                    ]
                    .into_iter()
                    .map(|op| (op.into(), Binding::Name(format!("@trace.{op}"))))
                    .collect(),
                ),
                "posixpath" => (
                    include_str!("posixpath_adapter.py"),
                    [
                        "join",
                        "dirname",
                        "normcase",
                        "normpath",
                        "isabs",
                        "abspath",
                        "split",
                        "splitext",
                        "realpath",
                        "relpath",
                        "expanduser",
                        "exists",
                        "isdir",
                        "isfile",
                        "islink",
                        "lexists",
                        "identity",
                        "fd_identity",
                    ]
                    .into_iter()
                    .map(|name| {
                        (
                            format!("path_{name}"),
                            Binding::Name(format!("@posixpath.{name}")),
                        )
                    })
                    .collect(),
                ),
                "io" => (include_str!("io_adapter.py"), Bindings::new()),
                "traceback" => (
                    include_str!("traceback_adapter.py"),
                    Bindings::from([
                        (
                            "print_exception".into(),
                            Binding::Name("@traceback.print_exception".into()),
                        ),
                        (
                            "format_exception".into(),
                            Binding::Name("@traceback.format_exception".into()),
                        ),
                    ]),
                ),
                "linecache" => (
                    include_str!("linecache_adapter.py"),
                    Bindings::from([
                        (
                            "read_source_entry".into(),
                            Binding::Name("@source.entry".into()),
                        ),
                        ("source_stamp".into(), Binding::Name("@source.stamp".into())),
                    ]),
                ),
                _ => unreachable!(),
            };
            let private: Vec<_> = builtins.keys().cloned().collect();
            let mut exports = self.module_source(name, "", path, source, builtins)?;
            for key in private {
                exports.remove(&key);
            }
            if name == "traceback" {
                for key in [
                    "print_exception",
                    "print_stack",
                    "format_exception_only",
                    "format_exception",
                ] {
                    exports.insert(key.into(), Binding::Name(format!("@traceback.{key}")));
                }
            }
            exports.remove("_lines");
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        let adapter: &[(&str, &str)] = match (name, &resolved.kind) {
            ("_thread", Kind::Builtin) => &[
                ("allocate_lock", "@thread.allocate_lock"),
                ("stack_size", "@thread.stack_size"),
                ("get_ident", "@thread.get_ident"),
                ("LockType", "@thread.LockType"),
            ],
            ("gc", Kind::Builtin) => &[
                ("isenabled", "@gc.isenabled"),
                ("enable", "@gc.enable"),
                ("disable", "@gc.disable"),
                ("collect", "@gc.collect"),
            ],
            ("atexit", Kind::Builtin) => &[
                ("register", "@atexit.register"),
                ("unregister", "@atexit.unregister"),
                ("_run_exitfuncs", "@atexit._run_exitfuncs"),
            ],
            ("_weakref", Kind::Builtin) => &[
                ("ref", "@weaktype.ReferenceType"),
                ("ReferenceType", "@weaktype.ReferenceType"),
                ("ProxyType", "@weaktype.ProxyType"),
                ("CallableProxyType", "@weaktype.CallableProxyType"),
                ("proxy", "@native:_weakref.proxy"),
                ("getweakrefs", "@weakref.getweakrefs"),
                ("getweakrefcount", "@weakref.getweakrefcount"),
                ("_remove_dead_weakref", "@weakref._remove_dead_weakref"),
            ],
            ("itertools", Kind::Builtin) => &[
                ("chain", "@itertools.chain"),
                ("count", "@itertools.count"),
                ("islice", "@itertools.islice"),
                ("filterfalse", "@itertools.filterfalse"),
                ("accumulate", "@itertools.accumulate"),
                ("zip_longest", "@itertools.zip_longest"),
                ("repeat", "@itertools.repeat"),
                ("starmap", "@itertools.starmap"),
                ("permutations", "@itertools.permutations"),
                ("product", "@itertools.product"),
            ],
            ("time", Kind::Builtin) => &[
                ("tzname", "@time-field:tzname"),
                ("daylight", "@time-field:daylight"),
                ("timezone", "@time-field:timezone"),
                ("altzone", "@time-field:altzone"),
                ("tzset", "@time.tzset"),
                ("_STRUCT_TM_ITEMS", "@native-int:11"),
                ("gmtime", "@time.gmtime"),
                ("localtime", "@time.localtime"),
                ("mktime", "@time.mktime"),
                ("ctime", "@time.ctime"),
                ("time", "@time.time"),
                ("monotonic", "@time.monotonic"),
                ("perf_counter", "@time.perf_counter"),
                ("perf_counter_ns", "@time.perf_counter_ns"),
                ("get_clock_info", "@time.get_clock_info"),
                ("sleep", "@time.sleep"),
                ("monotonic_ns", "@time.monotonic_ns"),
                ("strftime", "@time.strftime"),
                ("strptime", "@time.strptime"),
                ("struct_time", "@time.struct_time"),
            ],
            ("_datetime", Kind::Builtin | Kind::NativeExtension)
                if resolved.kind == Kind::Builtin
                    || self
                        .resolver
                        .stdlib
                        .as_ref()
                        .zip(resolved.path.as_ref())
                        .is_some_and(|(s, p)| {
                            p.parent() == Some(s.join("lib-dynload").as_path())
                        }) =>
            {
                &[
                    ("timedelta", "@_datetime.timedelta"),
                    ("date", "@_datetime.date"),
                    ("datetime", "@_datetime.datetime"),
                    ("time", "@_datetime.time"),
                    ("timezone", "@_datetime.timezone"),
                    ("UTC", "@_datetime.utc"),
                ]
            }
            ("inspect", Kind::Source | Kind::Frozen)
                if self.resolver.stdlib.as_ref().is_some_and(|root| {
                    resolved.path.as_ref() == Some(&root.join(format!("{name}.py")))
                }) =>
            {
                &[
                    ("ismethod", "@inspect.ismethod"),
                    ("unwrap", "@inspect.unwrap"),
                    ("isfunction", "@inspect.isfunction"),
                    ("ismodule", "@inspect.ismodule"),
                    ("isframe", "@inspect.isframe"),
                    ("isawaitable", "@inspect.isawaitable"),
                    ("isasyncgenfunction", "@inspect.isasyncgenfunction"),
                    ("getattr_static", "@inspect.getattr_static"),
                    ("iscoroutinefunction", "@inspect.iscoroutinefunction"),
                    ("iscoroutine", "@inspect.iscoroutine"),
                    ("signature", "@inspect.signature"),
                    ("Parameter", "@inspect.Parameter"),
                    ("Signature", "@inspect.Signature"),
                ]
            }
            ("uuid", Kind::Source)
                if self
                    .resolver
                    .stdlib
                    .as_ref()
                    .is_some_and(|s| Some(s.join("uuid.py")) == resolved.path) =>
            {
                &[("UUID", "@uuid.UUID")]
            }
            ("sqlite3", Kind::Source)
                if self
                    .resolver
                    .stdlib
                    .as_ref()
                    .is_some_and(|s| Some(s.join("sqlite3/__init__.py")) == resolved.path) =>
            {
                &[
                    ("connect", "@sqlite3.connect"),
                    ("Connection", "@sqlite3.Connection"),
                    ("DatabaseError", "@exc:sqlite3.DatabaseError"),
                    ("IntegrityError", "@exc:sqlite3.IntegrityError"),
                    ("OperationalError", "@exc:sqlite3.OperationalError"),
                ]
            }
            ("json", Kind::Source)
                if self
                    .resolver
                    .stdlib
                    .as_ref()
                    .is_some_and(|s| Some(s.join("json/__init__.py")) == resolved.path) =>
            {
                &[("dumps", "@json.dumps"), ("loads", "@json.loads")]
            }
            ("enum", Kind::Source)
                if self
                    .resolver
                    .stdlib
                    .as_ref()
                    .is_some_and(|s| Some(s.join("enum.py")) == resolved.path) =>
            {
                &[
                    ("Enum", "@enum.Enum"),
                    ("IntEnum", "@enum.IntEnum"),
                    ("IntFlag", "@enum.IntFlag"),
                ]
            }
            ("operator", Kind::Source)
                if self
                    .resolver
                    .stdlib
                    .as_ref()
                    .is_some_and(|s| Some(s.join("operator.py")) == resolved.path) =>
            {
                &[
                    ("index", "@operator.index"),
                    ("or_", "@operator.or_"),
                    ("add", "@operator.add"),
                    ("lt", "@operator.lt"),
                    ("le", "@operator.le"),
                    ("gt", "@operator.gt"),
                    ("ge", "@operator.ge"),
                    ("ne", "@operator.ne"),
                    ("getitem", "@operator.getitem"),
                    ("setitem", "@operator.setitem"),
                    ("delitem", "@operator.delitem"),
                    ("contains", "@operator.contains"),
                    ("eq", "@operator.eq"),
                    ("itemgetter", "@operator.itemgetter"),
                    ("attrgetter", "@operator.attrgetter"),
                ]
            }
            _ => &[],
        };
        if !adapter.is_empty() {
            let mut exports: Bindings = adapter
                .iter()
                .map(|&(k, v)| (k.into(), Binding::Name(v.into())))
                .collect();
            if name == "_thread" && self.resolver.thread_native_id {
                exports.insert(
                    "get_native_id".into(),
                    Binding::Name("@thread.get_native_id".into()),
                );
            }
            if name == "enum" {
                let path = resolved.path.as_ref().unwrap();
                let source = fs::read_to_string(path).map_err(|err| err.to_string())?;
                let ast = ast::Suite::parse(&source, &path.display().to_string())
                    .map_err(|err| err.to_string())?;
                if ast
                    .iter()
                    .any(|s| matches!(s, ast::Stmt::ClassDef(c) if c.name.as_str() == "StrEnum"))
                {
                    exports.insert("StrEnum".into(), Binding::Name("@enum.StrEnum".into()));
                }
                if ast.iter().any(
                    |s| matches!(s, ast::Stmt::FunctionDef(f) if f.name.as_str()=="_simple_enum"),
                ) {
                    exports.insert(
                        "_simple_enum".into(),
                        Binding::Name("@enum._simple_enum".into()),
                    );
                }
            }
            if name == "inspect" {
                let mut source = include_str!("inspect_source_adapter.py").to_owned();
                if self.namespace_adapter("posixpath") {
                    let suffixes = serde_json::to_string(&self.resolver.module_suffixes)
                        .map_err(|e| e.to_string())?;
                    let extensions = serde_json::to_string(&self.resolver.suffixes)
                        .map_err(|e| e.to_string())?;
                    source.push_str(&format!(
                        "\n_module_suffixes = {suffixes}\n_extension_suffixes = {extensions}\n"
                    ));
                    source.push_str(include_str!("inspect_modulename_adapter.py"));
                }
                if self.resolver.platform.as_deref() == Some("linux")
                    && self
                        .resolver
                        .version
                        .as_ref()
                        .is_some_and(|v| (v.0, v.1) == (3, 11))
                    && self.resolver.resolve("_tokenize").kind == Kind::Builtin
                {
                    source.push('\n');
                    source.push_str(include_str!("inspect_block_adapter.py"));
                }
                let mut hooks = exports.clone();
                hooks.insert(
                    "caller_frame".into(),
                    Binding::Name("@sys._getframe".into()),
                );
                hooks.insert(
                    "frame_info".into(),
                    Binding::Name("@inspect.frame_info".into()),
                );
                hooks.insert(
                    "collect_members".into(),
                    Binding::Name("@inspect.members".into()),
                );
                hooks.insert(
                    "source_location".into(),
                    Binding::Name("@inspect.source_location".into()),
                );
                hooks.insert(
                    "classify_members".into(),
                    Binding::Name("@inspect.classify".into()),
                );
                for kind in [
                    "traceback",
                    "code",
                    "method_descriptor",
                    "wrapper_descriptor",
                    "classmethod_descriptor",
                    "getset_descriptor",
                    "member_descriptor",
                    "property",
                ] {
                    hooks.insert(
                        format!("_{kind}_type"),
                        Binding::Name(format!("@runtime-type:{kind}")),
                    );
                }
                // CPython added method wrappers to isroutine in 3.11.
                if self
                    .resolver
                    .version
                    .as_ref()
                    .is_some_and(|v| (v.0, v.1) >= (3, 11))
                {
                    hooks.insert(
                        "_method_wrapper_type".into(),
                        Binding::Name("@runtime-type:method-wrapper".into()),
                    );
                    source.push_str("\ndef ismethodwrapper(object):\n    return isinstance(object, _method_wrapper_type)\n");
                    source.push_str("\ndef isroutine(object):\n    return _isroutine(object) or ismethodwrapper(object)\n");
                } else {
                    source.push_str("\ndef isroutine(object):\n    return _isroutine(object)\n");
                }
                let delete_excluded = self
                    .resolver
                    .version
                    .as_ref()
                    .is_some_and(|v| (v.0, v.1) >= (3, 13));
                source.push_str(if delete_excluded {
                    "\n_exclude_delete = True\n"
                } else {
                    "\n_exclude_delete = False\n"
                });
                let mut extra = self.module_source(
                    name,
                    "",
                    resolved.path.as_ref().unwrap(),
                    &source,
                    hooks.clone(),
                )?;
                extra.retain(|key, _| !hooks.contains_key(key));
                exports.extend(extra);
                exports.extend(self.resolver.code_flags.iter().map(|(key, value)| {
                    (key.clone(), Binding::Name(format!("@native-int:{value}")))
                }));
            }
            if name == "inspect"
                && self
                    .resolver
                    .version
                    .as_ref()
                    .is_some_and(|v| (v.0, v.1) >= (3, 12))
            {
                for field in ["markcoroutinefunction", "_is_coroutine_mark"] {
                    exports.insert(field.into(), Binding::Name(format!("@inspect.{field}")));
                }
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if name == "sys" && resolved.kind == Kind::Builtin {
            let (major, minor, micro, level, serial) = self
                .resolver
                .version
                .as_ref()
                .ok_or("sys requires target metadata")?;
            let slot = symbol("sys", "version_info");
            let platform = self
                .resolver
                .platform
                .as_ref()
                .ok_or("sys requires platform metadata")?;
            let platform_slot = symbol("sys", "platform");
            let maxsize = self
                .resolver
                .maxsize
                .ok_or("sys requires integer size metadata")?;
            let size_slot = symbol("sys", "maxsize");
            let order_slot = symbol("sys", "byteorder");
            let order = self
                .resolver
                .byteorder
                .as_ref()
                .ok_or("sys requires byte order metadata")?;
            let names_slot = symbol("sys", "builtin_module_names");
            let names = self
                .resolver
                .builtin_module_names()
                .iter()
                .map(|name| format!("{name:?}"))
                .collect::<Vec<_>>()
                .join(",");
            let init = format!("{slot} = record(({major}, {minor}, {micro}, {level:?}, {serial}))\n{platform_slot} = {platform:?}\n{size_slot} = {maxsize}\n{order_slot} = {order:?}\n{names_slot} = ({names},)");
            let mut init = init;
            for (name, literal) in &self.resolver.sys_literals {
                init.push_str(&format!("\n{} = {literal}", symbol("sys", name)));
            }
            let bytecode_slot = symbol("sys", "dont_write_bytecode");
            if let Some((_, value)) = self
                .resolver
                .sys_flags
                .iter()
                .find(|(name, _)| name == "dont_write_bytecode")
            {
                init.push_str(&format!(
                    "\n{bytecode_slot} = {}",
                    if value == "0" || value == "False" {
                        "False"
                    } else {
                        "True"
                    }
                ));
            }
            let prefix_slot = symbol("sys", "pycache_prefix");
            let prefix =
                serde_json::to_string(&self.resolver.pycache_prefix).map_err(|e| e.to_string())?;
            let init = format!(
                "{init}\n{prefix_slot} = {}",
                if prefix == "null" { "None" } else { &prefix }
            );
            let (encoding, errors) = self
                .resolver
                .filesystem_codec
                .as_ref()
                .ok_or("sys requires target filesystem codec metadata")?;
            let default_encoding_fn = symbol("sys", "getdefaultencoding");
            let encoding_fn = symbol("sys", "getfilesystemencoding");
            let errors_fn = symbol("sys", "getfilesystemencodeerrors");
            let init = format!("{init}\ndef {default_encoding_fn}():\n    return 'utf-8'\ndef {encoding_fn}():\n    return {encoding:?}\ndef {errors_fn}():\n    return {errors:?}\n");
            let mut suite = ast::Suite::parse(&init, "<sys>").map_err(|e| e.to_string())?;
            if let ast::Stmt::Assign(a) = &mut suite[0] {
                if let ast::Expr::Call(c) = a.value.as_mut() {
                    if let ast::Expr::Name(n) = c.func.as_mut() {
                        n.id = "@sys.version_info".into();
                    }
                }
            }
            let flags_slot = symbol("sys", "flags");
            let flag_values = self
                .resolver
                .sys_flags
                .iter()
                .map(|(_, v)| v.as_str())
                .collect::<Vec<_>>()
                .join(",");
            let mut flags = ast::Suite::parse(
                &format!("{flags_slot} = record(({flag_values},))"),
                "<sys.flags>",
            )
            .map_err(|e| e.to_string())?;
            if let ast::Stmt::Assign(a) = &mut flags[0] {
                if let ast::Expr::Call(c) = a.value.as_mut() {
                    if let ast::Expr::Name(n) = c.func.as_mut() {
                        n.id = "@sys.flags".into();
                    }
                }
            }
            suite.extend(flags);
            let executable_slot = symbol("sys", "executable");
            suite.push(copy_slot(
                Default::default(),
                &executable_slot,
                "@sys.current_exe",
            ));
            let display_slot = symbol("sys", "displayhook");
            suite.push(copy_slot(
                Default::default(),
                &display_slot,
                "@sys.displayhook",
            ));
            let impl_slot = symbol("sys", "implementation");
            if let Some(fields) = &self.resolver.implementation {
                // The target encodes scalar fields as Python literals and
                // marks its sys.version_info singleton with an absent literal.
                let rows = fields
                    .iter()
                    .map(|(key, literal)| {
                        format!("{key:?}: {}", literal.as_deref().unwrap_or(&slot))
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let mut init = ast::Suite::parse(
                    &format!("{impl_slot} = namespace(**{{{rows}}})"),
                    "<sys.implementation>",
                )
                .map_err(|e| e.to_string())?;
                let ast::Stmt::Assign(a) = &mut init[0] else {
                    unreachable!()
                };
                let ast::Expr::Call(c) = a.value.as_mut() else {
                    unreachable!()
                };
                let ast::Expr::Name(n) = c.func.as_mut() else {
                    unreachable!()
                };
                n.id = "@types.SimpleNamespace".into();
                suite.extend(init);
            }
            self.origins
                .extend(suite.iter().map(|_| compiler::Origin::new(name, "<sys>")));
            self.flat.extend(suite);
            let mut exports = Bindings::from([
                ("__dict__".into(), Binding::Name("@sys.__dict__".into())),
                ("modules".into(), Binding::Name("@sys.modules".into())),
                (
                    "warnoptions".into(),
                    Binding::Name("@sys.warnoptions".into()),
                ),
                ("__name__".into(), Binding::Name("@sys.name".into())),
                ("__package__".into(), Binding::Name("@sys.package".into())),
                ("_getframe".into(), Binding::Name("@sys._getframe".into())),
                (
                    "__excepthook__".into(),
                    Binding::Name("@sys.excepthook".into()),
                ),
                ("excepthook".into(), Binding::Name("@sys.excepthook".into())),
                ("displayhook".into(), Binding::Name(display_slot)),
                (
                    "__displayhook__".into(),
                    Binding::Name("@sys.displayhook".into()),
                ),
                ("exit".into(), Binding::Name("@sys.exit".into())),
                ("exc_info".into(), Binding::Name("@sys.exc_info".into())),
                (
                    "call_tracing".into(),
                    Binding::Name("@sys.call_tracing".into()),
                ),
                ("settrace".into(), Binding::Name("@sys.settrace".into())),
                ("intern".into(), Binding::Name("@sys.intern".into())),
                (
                    "get_asyncgen_hooks".into(),
                    Binding::Name("@sys.get_asyncgen_hooks".into()),
                ),
                (
                    "set_asyncgen_hooks".into(),
                    Binding::Name("@sys.set_asyncgen_hooks".into()),
                ),
                ("gettrace".into(), Binding::Name("@sys.gettrace".into())),
                ("setprofile".into(), Binding::Name("@sys.setprofile".into())),
                ("getprofile".into(), Binding::Name("@sys.getprofile".into())),
                ("audit".into(), Binding::Name("@sys.audit".into())),
                (
                    "addaudithook".into(),
                    Binding::Name("@sys.addaudithook".into()),
                ),
                ("__stdin__".into(), Binding::Name("@sys.stdin".into())),
                ("__stdout__".into(), Binding::Name("@sys.stdout".into())),
                ("__stderr__".into(), Binding::Name("@sys.stderr".into())),
                ("stdin".into(), Binding::Name("@sys.stdin".into())),
                ("stderr".into(), Binding::Name("@sys.stderr".into())),
                ("stdout".into(), Binding::Name("@sys.stdout".into())),
                ("argv".into(), Binding::Name("@sys.argv".into())),
                ("executable".into(), Binding::Name(executable_slot)),
                (
                    "getdefaultencoding".into(),
                    Binding::Name(default_encoding_fn),
                ),
                ("getfilesystemencoding".into(), Binding::Name(encoding_fn)),
                ("getfilesystemencodeerrors".into(), Binding::Name(errors_fn)),
                ("version_info".into(), Binding::Name(slot)),
                ("flags".into(), Binding::Name(flags_slot)),
                ("builtin_module_names".into(), Binding::Name(names_slot)),
                ("platform".into(), Binding::Name(platform_slot)),
                ("maxsize".into(), Binding::Name(size_slot)),
                ("byteorder".into(), Binding::Name(order_slot)),
                ("pycache_prefix".into(), Binding::Name(prefix_slot)),
                ("dont_write_bytecode".into(), Binding::Name(bytecode_slot)),
            ]);
            let finders = self.module_source(
                "sys",
                "",
                Path::new("<sys>"),
                include_str!("meta_path_adapter.py"),
                Bindings::from([
                    (
                        "linked_info".into(),
                        Binding::Name("@imp.linked_info".into()),
                    ),
                    (
                        "linked_module".into(),
                        Binding::Name("@imp.linked_module".into()),
                    ),
                    (
                        "linked_directory".into(),
                        Binding::Name("@imp.linked_directory".into()),
                    ),
                    (
                        "search_path".into(),
                        Binding::Name("@imp.search_path".into()),
                    ),
                    ("run_module".into(), Binding::Name("@imp.run_module".into())),
                ]),
            )?;
            for k in ["meta_path", "path", "path_hooks", "path_importer_cache"] {
                exports.insert(k.into(), finders[k].clone());
            }
            exports.extend(
                self.resolver
                    .sys_literals
                    .keys()
                    .map(|k| (k.clone(), Binding::Name(symbol("sys", k)))),
            );
            if self.resolver.implementation.is_some() {
                exports.insert("implementation".into(), Binding::Name(impl_slot));
            }
            self.cache.insert(name.into(), exports.clone());
            return Ok(exports);
        }
        if resolved.kind != Kind::Source {
            return Err(format!(
                "native linking requires Python source for {name}; found {:?}",
                resolved.kind
            ));
        }
        let path = fs::canonicalize(resolved.path.unwrap()).map_err(|e| e.to_string())?;
        if path == self.entry {
            return Err(
                "importing the entry script under another module name is unsupported".into(),
            );
        }
        let parts: Vec<_> = name.split('.').collect();
        for count in 1..parts.len() {
            let parent = parts[..count].join(".");
            if !self.active.contains_key(&parent) {
                self.load(&parent)?;
            }
            // A package initializer can itself import this child.
            if let Some(exports) = self.cache.get(name) {
                return Ok(exports.clone());
            }
        }
        self.active.insert(name.into(), Bindings::new());
        let package = if path.file_name().is_some_and(|p| p == "__init__.py") {
            name.to_owned()
        } else {
            parts[..parts.len() - 1].join(".")
        };
        let exports = self
            .module(name, &package, &path)
            .map_err(|error| format!("{name} -> {error}"))?;
        self.active.remove(name);
        self.cache.insert(name.into(), exports.clone());
        if let Some((parent, child)) = name.rsplit_once('.') {
            if let Some(partial) = self.active.get(parent) {
                self.cache
                    .entry(parent.into())
                    .or_insert_with(|| partial.clone());
            }
            if let Some(parent_exports) = self.cache.get_mut(parent) {
                if matches!(parent_exports.get(child), Some(Binding::Name(_))) {
                    return Err(format!(
                        "submodule overwrites an existing package attribute: {name}"
                    ));
                }
                parent_exports.insert(child.into(), Binding::Module(name.into()));
            }
        }
        Ok(exports)
    }

    // Compile the target standard library's actual wrapper functions. Their
    // defaults are tuples of immutable strings defined immediately above them.
    fn functools(&mut self, path: &Path) -> Result<Bindings, String> {
        let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let suite =
            ast::Suite::parse(&source, &path.display().to_string()).map_err(|e| e.to_string())?;
        let mut exports = Bindings::from([
            ("reduce".into(), Binding::Name("@functools.reduce".into())),
            (
                "cmp_to_key".into(),
                Binding::Name("@functools.cmp_to_key".into()),
            ),
            ("partial".into(), Binding::Name("@functools.partial".into())),
            (
                "lru_cache".into(),
                Binding::Name("@functools.lru_cache".into()),
            ),
        ]);
        if suite.iter().any(
            |stmt| matches!(stmt, ast::Stmt::ClassDef(c) if c.name.as_str() == "partialmethod"),
        ) {
            exports.insert(
                "partialmethod".into(),
                Binding::Name("@functools.partialmethod".into()),
            );
        }
        let mut defaults = BTreeMap::new();
        for stmt in suite {
            match stmt {
                ast::Stmt::Assign(a) if matches!(a.targets.as_slice(),[ast::Expr::Name(n)] if matches!(n.id.as_str(),"WRAPPER_ASSIGNMENTS"|"WRAPPER_UPDATES")) =>
                {
                    let ast::Expr::Name(n) = &a.targets[0] else {
                        unreachable!()
                    };
                    if !matches!(&*a.value,ast::Expr::Tuple(t) if t.elts.iter().all(|v| matches!(v,ast::Expr::Constant(c) if matches!(c.value,ast::Constant::Str(_)))))
                    {
                        return Err("unsupported functools wrapper defaults".into());
                    }
                    defaults.insert(n.id.to_string(), a.value);
                }
                ast::Stmt::Assign(mut a) if matches!(a.targets.as_slice(), [ast::Expr::Name(n)] if n.id.as_str()=="_convert") =>
                {
                    rewrite_expr(
                        &mut a.value,
                        &exports,
                        "functools",
                        &BTreeSet::new(),
                        &self.cache,
                    )?;
                    let name = symbol("functools", "_convert");
                    let ast::Expr::Name(target) = &mut a.targets[0] else {
                        unreachable!()
                    };
                    target.id = name.clone().into();
                    exports.insert("_convert".into(), Binding::Name(name));
                    self.flat.push(ast::Stmt::Assign(a));
                    self.origins
                        .push(compiler::Origin::new("functools", path.display()));
                }
                ast::Stmt::FunctionDef(mut f)
                    if matches!(
                        f.name.as_str(),
                        "wraps" | "update_wrapper" | "total_ordering"
                    ) || f
                        .name
                        .as_str()
                        .split_once("_from_")
                        .is_some_and(|(to, from)| {
                            matches!(to, "_lt" | "_le" | "_gt" | "_ge")
                                && matches!(from, "lt" | "le" | "gt" | "ge")
                        }) =>
                {
                    for arg in &mut f.args.args {
                        if let Some(ast::Expr::Name(n)) = arg.default.as_deref() {
                            arg.default = Some(
                                defaults
                                    .get(n.id.as_str())
                                    .ok_or("unknown functools wrapper default")?
                                    .clone(),
                            );
                        }
                    }
                    let local = f.name.to_string();
                    self.rewrite_function(&mut f, &exports, "functools", "")?;
                    let slot = symbol("functools", &local);
                    f.name = slot.clone().into();
                    self.flat.push(ast::Stmt::FunctionDef(f));
                    self.origins
                        .push(compiler::Origin::new("functools", path.display()));
                    exports.insert(local, Binding::Name(slot));
                }
                _ => (),
            }
        }
        if !exports.contains_key("wraps") || !exports.contains_key("update_wrapper") {
            return Err("target functools lacks wrapper functions".into());
        }
        for (key, value) in [
            ("__file__", path.to_string_lossy().into_owned()),
            ("__name__", "functools".into()),
            ("__package__", String::new()),
        ] {
            let slot = symbol("functools", key);
            let assignment = format!(
                "{slot} = {}",
                serde_json::to_string(&value).map_err(|e| e.to_string())?
            );
            self.flat
                .extend(ast::Suite::parse(&assignment, "<functools>").map_err(|e| e.to_string())?);
            self.origins
                .push(compiler::Origin::new("functools", path.display()));
            exports.insert(key.into(), Binding::Name(slot));
        }
        let mut hooks = exports.clone();
        for (name, slot) in [
            ("install_type", "@singledispatch.install"),
            ("registry_view", "@singledispatch.view"),
            ("is_dispatch_type", "@singledispatch.valid"),
        ] {
            hooks.insert(name.into(), Binding::Name(slot.into()));
        }
        let extra = self.module_source(
            "functools",
            "",
            path,
            include_str!("singledispatch_adapter.py"),
            hooks,
        )?;
        exports.insert("singledispatch".into(), extra["singledispatch"].clone());
        self.cache.insert("functools".into(), exports.clone());
        Ok(exports)
    }
    fn posix_path_alias(&self, name: &str) -> bool {
        name == "os.path"
            && self.namespace_adapter("posixpath")
            && self
                .resolver
                .stdlib
                .as_ref()
                .is_some_and(|root| self.resolver.resolve("os").path == Some(root.join("os.py")))
    }
    fn namespace_adapter(&self, name: &str) -> bool {
        if name == "re" {
            let resolved = self.resolver.resolve(name);
            return resolved.kind == Kind::Source
                && self.resolver.stdlib.as_ref().is_some_and(|root| {
                    resolved.path.as_ref().is_some_and(|p| {
                        p == &root.join("re.py") || p == &root.join("re/__init__.py")
                    })
                });
        }
        matches!(
            name,
            "tracemalloc" | "linecache" | "traceback" | "posixpath" | "io" | "signal"
        ) && (name != "posixpath" || self.resolver.resolve("posix").kind == Kind::Builtin)
            && self.resolver.stdlib.as_ref().is_some_and(|root| {
                self.resolver.resolve(name).path == Some(root.join(format!("{name}.py")))
            })
            && (name != "signal"
                || self.resolver.resolve("_signal").kind == Kind::Builtin
                    && self.resolver.stdlib.as_ref().is_some_and(|root| {
                        self.resolver.resolve("enum").path == Some(root.join("enum.py"))
                    }))
            && (name != "io" || self.resolver.resolve("_io").kind == Kind::Builtin)
            && (name != "tracemalloc"
                || self.resolver.resolve("_tracemalloc").kind == Kind::Builtin)
    }

    fn runtime_optional_import(&self, name: &str) -> bool {
        let root_name = name.split('.').next().unwrap_or(name);
        self.resolver.resolve(root_name).kind == Kind::Missing
            && self.resolver.stdlib.as_ref().is_some_and(|root| {
                self.resolver.resolve("importlib").path == Some(root.join("importlib/__init__.py"))
            })
    }

    // Nested imports bind function locals only when their branch executes.
    // Represent supported adapter modules as actual namespace values so aliases,
    // reassignments and the try/except/else scope follow Python's usual rules.
    fn nested_modules(&mut self, body: &mut Vec<ast::Stmt>, nested: bool) -> Result<(), String> {
        if body
            .iter()
            .any(|s| matches!(s, ast::Stmt::Import(i) if i.names.len()>1))
        {
            for stmt in std::mem::take(body) {
                match stmt {
                    ast::Stmt::Import(i) if i.names.len() > 1 => {
                        body.extend(i.names.into_iter().map(|alias| {
                            ast::Stmt::Import(ast::StmtImport {
                                range: i.range,
                                names: vec![alias],
                            })
                        }));
                    }
                    other => body.push(other),
                }
            }
        }
        for stmt in body.iter_mut() {
            match stmt {
                ast::Stmt::FunctionDef(f) => {
                    self.nested_modules(&mut f.body, true)?;
                }
                ast::Stmt::Import(i)
                    if i.names.len() == 1 && self.posix_path_alias(i.names[0].name.as_str()) =>
                {
                    let alias = &i.names[0];
                    let (local, _) = module_binding(alias);
                    let bound = if alias.asname.is_some() {
                        "posixpath"
                    } else {
                        "os"
                    };
                    if bound == "os" {
                        self.nested_sources.push_back("os".into());
                    }
                    self.load("posixpath")?;
                    *stmt = copy_slot(i.range, local, &format!("@load-module:os-path:{bound}"));
                }
                ast::Stmt::Import(i) if nested && i.names.len() == 1 => {
                    let alias = &i.names[0];
                    let name = alias.name.as_str();
                    let resolution = self.resolver.resolve(name);
                    let source = if resolution.kind == Kind::Source {
                        self.nested_sources.push_back(name.into());
                        if name.contains('.') && alias.asname.is_none() {
                            format!("@load-module:package:{name}")
                        } else {
                            format!("@load-module:{name}")
                        }
                    } else if self.namespace_adapter(name)
                        || builtin_namespace(name) && self.resolver.stdlib_extension(name)
                    {
                        self.load(name)?;
                        format!("@load-module:{name}")
                    } else if self.runtime_optional_import(name) {
                        // A finder or sys.modules may supply a module absent from
                        // disk. Do the lookup inside the original protected region.
                        self.nested_sources.push_back("importlib".into());
                        if alias.asname.is_none() && name.contains('.') {
                            format!("@load-module:root:{name}")
                        } else {
                            format!("@load-module:optional:{name}")
                        }
                    } else {
                        continue;
                    };
                    *stmt = copy_slot(i.range, module_binding(alias).0, &source);
                }
                ast::Stmt::If(i) => {
                    self.nested_modules(&mut i.body, true)?;
                    self.nested_modules(&mut i.orelse, true)?;
                }
                ast::Stmt::Try(t) => {
                    self.nested_modules(&mut t.body, true)?;
                    self.nested_modules(&mut t.orelse, true)?;
                    self.nested_modules(&mut t.finalbody, true)?;
                    for ast::ExceptHandler::ExceptHandler(h) in &mut t.handlers {
                        self.nested_modules(&mut h.body, true)?;
                    }
                }
                ast::Stmt::For(f) => {
                    self.nested_modules(&mut f.body, true)?;
                    self.nested_modules(&mut f.orelse, true)?;
                }
                ast::Stmt::While(w) => {
                    self.nested_modules(&mut w.body, true)?;
                    self.nested_modules(&mut w.orelse, true)?;
                }
                _ => (),
            }
        }
        Ok(())
    }
    // Keep every import and assignment inside its original protected region.
    fn guarded_statements(
        &mut self,
        body: &mut [ast::Stmt],
        visible: &mut Bindings,
        owner: &str,
        package: &str,
        path: &Path,
    ) -> Result<(), String> {
        for stmt in body {
            match stmt {
                ast::Stmt::Import(i)
                    if i.names.len() == 1
                        && (!i.names[0].name.contains('.') || i.names[0].asname.is_some()) =>
                {
                    let a = &i.names[0];
                    let (local, module) = module_binding(a);
                    self.load(module)
                        .map_err(|e| format!("guarded import of {module} -> {e}"))?;
                    let slot = symbol(owner, local);
                    visible.insert(local.into(), Binding::Name(slot.clone()));
                    *stmt = copy_slot(i.range, &slot, &format!("@load-module:{module}"));
                }
                ast::Stmt::FunctionDef(f) if f.decorator_list.is_empty() => {
                    let local = f.name.to_string();
                    let public = symbol(owner, &local);
                    let declaration = symbol(
                        owner,
                        &format!("$guard_{}_{local}", u32::from(f.range.start())),
                    );
                    visible.insert(local, Binding::Name(public.clone()));
                    self.rewrite_function(f, visible, owner, package)?;
                    f.name = declaration.clone().into();
                    let publish = copy_slot(f.range, &public, &declaration);
                    self.flat.push(std::mem::replace(stmt, publish));
                    self.origins
                        .push(compiler::Origin::new(owner, path.display()));
                }
                _ => {
                    let assigned = compiler::assigned_names(std::slice::from_ref(stmt));
                    rewrite_module_branch(stmt, visible, owner, &self.cache)?;
                    for name in assigned {
                        visible.insert(name.clone(), Binding::Name(symbol(owner, &name)));
                    }
                }
            }
        }
        Ok(())
    }
    // Resolve local from-imports while linking. Keep the initializer and the
    // binding lookup at the original statement so unused branches stay lazy.
    fn lower_local_from(&mut self, body: &mut Vec<ast::Stmt>, package: &str) -> Result<(), String> {
        for mut stmt in std::mem::take(body) {
            match &mut stmt {
                ast::Stmt::If(i) => {
                    self.lower_local_from(&mut i.body, package)?;
                    self.lower_local_from(&mut i.orelse, package)?;
                }
                ast::Stmt::ImportFrom(i) if i.module.is_some() && i.names.len() == 1 => {
                    let absolute = absolute_from(
                        package,
                        i.level.map(|n| n.to_u32()).unwrap_or(0),
                        i.module.as_ref().map(|m| m.as_str()),
                    )?;
                    let base = absolute.as_str();
                    let alias = &i.names[0];
                    let attr = alias.name.as_str();
                    if attr != "*" && self.runtime_optional_import(base) {
                        self.nested_sources.push_back("importlib".into());
                        body.push(copy_slot(
                            i.range,
                            alias.asname.as_ref().unwrap_or(&alias.name).as_str(),
                            &format!("@load-module:from:{base}.{attr}"),
                        ));
                        continue;
                    }
                    if !self.cache.contains_key(base) && !self.active.contains_key(base) {
                        self.load(base).map_err(|error| {
                            format!("local from {base} import {attr} -> {error}")
                        })?;
                    }
                    let child = format!("{base}.{attr}");
                    if self.resolver.resolve(&child).kind == Kind::Source
                        && !matches!(
                            self.cache.get(base).and_then(|m| m.get(attr)),
                            Some(Binding::Name(_))
                        )
                    {
                        self.nested_sources.push_back(child.clone());
                        body.push(copy_slot(
                            i.range,
                            alias.asname.as_ref().unwrap_or(&alias.name).as_str(),
                            &format!("@from-child:{child}"),
                        ));
                        continue;
                    }
                    let source = if let Some(Binding::Name(source)) =
                        self.cache.get(base).and_then(|m| m.get(attr))
                    {
                        source.clone()
                    } else if self.active.contains_key(base) {
                        // Keep the lookup inside the function body. Validate the slot
                        // against the completed module before accepting the program.
                        self.late_imports.insert((base.into(), attr.into()));
                        symbol(base, attr)
                    } else {
                        return Err(format!(
                            "local from {base} import {attr} requires a supported export"
                        ));
                    };
                    self.local_from_slots.insert(source.clone());
                    body.extend(initialization(base, i.range));
                    stmt = ast::Stmt::Assign(ast::StmtAssign {
                        range: i.range,
                        targets: vec![ast::Expr::Name(ast::ExprName {
                            range: i.range,
                            id: alias.asname.as_ref().unwrap_or(&alias.name).clone(),
                            ctx: ast::ExprContext::Store,
                        })],
                        value: Box::new(ast::Expr::Name(ast::ExprName {
                            range: i.range,
                            id: if source.starts_with("@time-field:")
                                || matches!(
                                    source.as_str(),
                                    "@time.strptime"
                                        | "@time.get_clock_info"
                                        | "@time.perf_counter"
                                        | "@time.perf_counter_ns"
                                ) {
                                source.into()
                            } else {
                                format!("@import:{source}").into()
                            },
                            ctx: ast::ExprContext::Load,
                        })),
                        type_comment: None,
                    });
                }
                _ => {}
            }
            body.push(stmt);
        }
        Ok(())
    }

    fn rewrite_function(
        &mut self,
        f: &mut ast::StmtFunctionDef,
        bindings: &Bindings,
        module: &str,
        package: &str,
    ) -> Result<(), String> {
        self.nested_modules(&mut f.body, false)?;
        let locals = function_locals(f);
        let mut visible = bindings.clone();
        let mut rewritten = Vec::new();
        // Unconditional imports can introduce local module aliases. Keep the
        // initializer at the import statement, including on repeated calls.
        let imported: BTreeSet<_> = f
            .body
            .iter()
            .filter_map(|s| {
                if let ast::Stmt::Import(i) = s {
                    Some(&i.names)
                } else {
                    None
                }
            })
            .flatten()
            .map(|a| module_binding(a).0.to_owned())
            .collect();
        let globals = global_imports(f);
        if locals.intersection(&imported).any(|n| !globals.contains(n)) {
            return Err("local module rebinding is unsupported".into());
        }
        for shadowed in locals.union(&imported) {
            visible.remove(shadowed);
        }
        let mut lexical = locals.clone();
        lexical.extend(imported.iter().cloned());
        for mut stmt in std::mem::take(&mut f.body) {
            if let ast::Stmt::Import(i) = &stmt {
                for a in &i.names {
                    let target = a.name.as_str();
                    let (name, bound) = module_binding(a);
                    if globals.contains(name) {
                        if self.resolver.resolve(target).kind == Kind::Source {
                            self.nested_sources.push_back(target.into());
                        } else {
                            self.load(target)?;
                        }
                        rewritten.extend(initialization(target, i.range));
                        rewritten.push(copy_slot(
                            i.range,
                            name,
                            &format!("@source-module:{bound}"),
                        ));
                        continue;
                    }
                    self.load(target)
                        .map_err(|e| format!("local import in {}: {e}", f.name))?;
                    rewritten.extend(initialization(target, i.range));
                    if a.asname.is_some() && self.child_publications.contains_key(bound) {
                        rewritten.push(copy_slot(i.range, name, &format!("@from-field:{bound}")));
                    } else if self.active.contains_key(bound) {
                        // A circular import can publish more names before this function runs.
                        rewritten.push(copy_slot(
                            i.range,
                            name,
                            &format!("@source-module:{bound}"),
                        ));
                    } else {
                        lexical.remove(name);
                        visible.insert(name.into(), Binding::Module(bound.into()));
                    }
                }
            } else {
                // A use before the local import must never resolve to a global module.
                rewrite_stmt(&mut stmt, &visible, module, &lexical, &self.cache, true)?;
                rewritten.push(stmt);
            }
        }
        self.lower_local_from(&mut rewritten, package)?;
        f.body = rewritten;
        Ok(())
    }
    fn convert_native_enum(
        &mut self,
        conversion: crate::enum_conversion::Conversion<'_>,
        bindings: &mut Bindings,
        module: &str,
        path: &Path,
    ) -> Result<bool, String> {
        let Some(Binding::Name(base)) = bindings.get(conversion.base) else {
            return Ok(false);
        };
        if !matches!(base.as_str(), "@enum.IntEnum" | "@enum.IntFlag")
            || bindings.contains_key(conversion.name)
        {
            return Ok(false);
        }
        let source = if let Some(alias) = conversion.source {
            let Some(Binding::Module(target)) = bindings.get(alias) else {
                return Ok(false);
            };
            if target != "_ssl" || !self.resolver.stdlib_extension(target) {
                return Ok(false);
            }
            let Some(exports) = self.cache.get(target) else {
                return Ok(false);
            };
            exports
        } else {
            &*bindings
        };
        let mut members = Vec::new();
        for (key, binding) in source.iter() {
            if key.starts_with(conversion.prefix)
                && Some(key.as_str()) != conversion.excluded
                && (!conversion.uppercase
                    || (key.bytes().any(|c| c.is_ascii_uppercase())
                        && !key.bytes().any(|c| c.is_ascii_lowercase())))
            {
                let Binding::Name(slot) = binding else {
                    return Ok(false);
                };
                let Some(number) = slot
                    .strip_prefix("@native-int:")
                    .and_then(|s| s.parse::<i64>().ok())
                else {
                    return Ok(false);
                };
                members.push((number, key.clone()));
            }
        }
        if members.is_empty() {
            return Ok(false);
        }
        members.sort();
        let name = conversion.name;
        let mut source = format!("class {name}({}):\n", conversion.base);
        for (value, key) in &members {
            source.push_str(&format!("    {key} = {value}\n"));
        }
        for (_, key) in &members {
            source.push_str(&format!("{key} = {name}.{key}\n"));
        }
        let mut code =
            ast::Suite::parse(&source, "<enum conversion>").map_err(|e| e.to_string())?;
        let ast::Stmt::ClassDef(class) = &mut code[0] else {
            unreachable!()
        };
        let ast::Expr::Name(parent) = &mut class.bases[0] else {
            unreachable!()
        };
        parent.id = base.as_str().into();
        let slot = format!("@class:{module}.{name}");
        class.name = slot.as_str().into();
        bindings.insert(name.into(), Binding::Name(slot));
        for stmt in &mut code[1..] {
            let ast::Stmt::Assign(a) = stmt else {
                unreachable!()
            };
            rewrite_expr(
                &mut a.value,
                bindings,
                module,
                &BTreeSet::new(),
                &self.cache,
            )?;
            let ast::Expr::Name(target) = &mut a.targets[0] else {
                unreachable!()
            };
            let key = target.id.to_string();
            let slot = symbol(module, &key);
            target.id = slot.as_str().into();
            bindings.insert(key, Binding::Name(slot));
        }
        self.origins.extend(
            code.iter()
                .map(|_| compiler::Origin::new(module, path.display())),
        );
        self.flat.extend(code);
        Ok(true)
    }
    fn module(&mut self, name: &str, package: &str, path: &Path) -> Result<Bindings, String> {
        if name == "importlib"
            && self
                .resolver
                .stdlib
                .as_ref()
                .is_some_and(|r| path == r.join("importlib/__init__.py"))
        {
            let hooks = Bindings::from([
                (
                    "load_linked".into(),
                    Binding::Name("@importlib.load_linked".into()),
                ),
                ("new_module".into(), Binding::Name("@imp.new_module".into())),
            ]);
            let mut exports = self.module_source(
                name,
                package,
                path,
                include_str!("importlib_adapter.py"),
                hooks,
            )?;
            exports.remove("load_linked");
            exports.remove("new_module");
            return Ok(exports);
        }
        if name == "importlib.util"
            && self
                .resolver
                .platform
                .as_deref()
                .is_some_and(|p| p != "win32")
            && self
                .resolver
                .stdlib
                .as_ref()
                .is_some_and(|r| path == r.join("importlib/util.py"))
        {
            let hooks = Bindings::from([
                (
                    "cache_path".into(),
                    Binding::Name("@importlib.cache_path".into()),
                ),
                (
                    "make_spec".into(),
                    Binding::Name(symbol("sys", "_make_spec")),
                ),
                ("file_info".into(), Binding::Name("@imp.linked_info".into())),
                (
                    "file_module".into(),
                    Binding::Name("@imp.linked_module".into()),
                ),
                (
                    "run_file_module".into(),
                    Binding::Name("@imp.run_module".into()),
                ),
            ]);
            let magic = self
                .resolver
                .magic_number
                .ok_or("missing target bytecode magic number")?;
            let literal = magic
                .iter()
                .map(|b| format!("\\x{b:02x}"))
                .collect::<String>();
            let source = format!(
                "MAGIC_NUMBER = b'{literal}'\n_extension_suffixes = {}\n{}",
                serde_json::to_string(&self.resolver.suffixes).map_err(|e| e.to_string())?,
                include_str!("importlib_util_adapter.py")
            );
            let mut exports = self.module_source(name, package, path, &source, hooks)?;
            exports.remove("cache_path");
            exports.remove("make_spec");
            for key in ["file_info", "file_module", "run_file_module"] {
                exports.remove(key);
            }
            return Ok(exports);
        }
        let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut initial = Bindings::new();
        if name == "importlib._bootstrap"
            && self
                .resolver
                .stdlib
                .as_ref()
                .is_some_and(|r| path == r.join("importlib/_bootstrap.py"))
            && self.resolver.resolve("_imp").kind == Kind::Builtin
        {
            // CPython injects these two modules as arguments to _setup during startup.
            for dependency in ["sys", "_imp"] {
                self.load(dependency)?;
                self.emit_import(name, dependency, Default::default(), path);
                initial.insert(dependency.into(), Binding::Module(dependency.into()));
            }
        }
        self.module_source(name, package, path, &source, initial)
    }
    fn module_source(
        &mut self,
        name: &str,
        package: &str,
        path: &Path,
        source: &str,
        initial: Bindings,
    ) -> Result<Bindings, String> {
        let suite =
            ast::Suite::parse(source, &path.display().to_string()).map_err(|e| e.to_string())?;
        let suite = if source.contains("_frozen_importlib") {
            crate::bootstrap_aliases::normalize(suite, &self.bootstrap_aliases)
        } else {
            suite
        };
        let suite: Vec<_> = suite.into_iter().map(normalize_coroutine).collect();
        let abc_exports = name == "_collections_abc"
            && self
                .resolver
                .stdlib
                .as_ref()
                .is_some_and(|root| path == root.join("_collections_abc.py"));
        if name == "token"
            && self
                .resolver
                .stdlib
                .as_ref()
                .is_some_and(|root| path == root.join("token.py"))
        {
            self.star_exports
                .insert(name.to_owned(), self.resolver.token_exports()?);
        }
        if let Some(names) = literal_exports(&suite, abc_exports) {
            self.star_exports.insert(name.to_owned(), names);
        }
        for stmt in &suite {
            if let ast::Stmt::ImportFrom(i) = stmt {
                if matches!(i.names.as_slice(), [alias] if alias.name.as_str() == "*") {
                    let target = absolute_from(
                        package,
                        i.level.map_or(0, |l| l.to_u32()),
                        i.module.as_ref().map(|m| m.as_str()),
                    )?;
                    self.star_sources
                        .entry(name.into())
                        .or_default()
                        .push(target);
                }
                if i.module.is_none() && i.level.is_some_and(|l| l.to_u32() > 0) {
                    for a in &i.names {
                        self.relative_import_names.insert((
                            name.to_owned(),
                            a.asname.as_ref().unwrap_or(&a.name).to_string(),
                        ));
                    }
                }
            }
        }
        let mut strings = CodeStrings::default();
        for stmt in &suite {
            rustpython_ast::Visitor::visit_stmt(&mut strings, stmt.clone());
        }
        self.code_strings.insert(name.to_owned(), strings.0);
        // Fold only a single import from a verified built-in with known exports.
        // Keep all other try statements for normal lowering.
        let mut selected = ast::Suite::parse(&format!("__name__ = {name:?}"), "<module name>")
            .map_err(|e| e.to_string())?;
        {
            let package = if name == "__main__" {
                "None".into()
            } else {
                format!("{package:?}")
            };
            let metadata = format!(
                "__file__ = {}\n__package__ = {package}",
                serde_json::to_string(&path.to_string_lossy()).map_err(|e| e.to_string())?
            );
            let metadata = if path.file_name().is_some_and(|n| n == "__init__.py") {
                let dir = serde_json::to_string(&path.parent().unwrap().to_string_lossy())
                    .map_err(|e| e.to_string())?;
                format!("{metadata}\n__path__ = [{dir}]")
            } else {
                metadata
            };
            selected.extend(
                ast::Suite::parse(&metadata, "<module metadata>").map_err(|e| e.to_string())?,
            );
        }
        let assigned = compiler::assigned_names(&suite);
        if self.active.contains_key(name) {
            self.declared_fields.insert(name.into(), assigned.clone());
        }
        if !assigned.contains("globals")
            && suite.iter().any(|s| {
                matches!(s, ast::Stmt::Expr(e) if matches!(&*e.value, ast::Expr::Call(c)
                if matches!(&*c.func, ast::Expr::Attribute(a) if a.attr.as_str() == "update"
                    && builtin_globals_call(&a.value))))
            })
        {
            self.dynamic_exports.insert(name.to_owned());
        }
        let builtin_import_error = !assigned.contains("ImportError")
            && !suite.iter().any(|stmt| match stmt {
                ast::Stmt::FunctionDef(f) => f.name.as_str() == "ImportError",
                ast::Stmt::Import(i) => i
                    .names
                    .iter()
                    .any(|a| a.asname.as_ref().unwrap_or(&a.name).as_str() == "ImportError"),
                ast::Stmt::ImportFrom(i) => i.names.iter().any(|a| a.name.as_str() == "*"),
                _ => false,
            });
        let stable_name = !assigned.contains("__name__")
            && !suite.iter().any(|s| match s {
                ast::Stmt::FunctionDef(f) => f.name.as_str() == "__name__",
                ast::Stmt::Import(i) => i
                    .names
                    .iter()
                    .any(|a| a.asname.as_ref().unwrap_or(&a.name).as_str() == "__name__"),
                _ => false,
            });
        let posix_os = name == "os"
            && self
                .resolver
                .stdlib
                .as_ref()
                .is_some_and(|root| path == root.join("os.py"))
            && self.resolver.resolve("posix").kind == Kind::Builtin;
        let installed = |file: &str| {
            self.resolver
                .stdlib
                .as_ref()
                .is_some_and(|root| path == root.join(file))
        };
        let posix_subprocess = name == "subprocess"
            && installed("subprocess.py")
            && self
                .resolver
                .platform
                .as_deref()
                .is_some_and(|p| p != "win32")
            && self.resolver.resolve("msvcrt").kind == Kind::Missing;
        let threading = name == "threading" && installed("threading.py");
        let target_socket =
            name == "socket" && installed("socket.py") && self.resolver.stdlib_extension("_socket");
        let platform_selectors = name == "selectors"
            && installed("selectors.py")
            && self.resolver.stdlib_extension("select");
        let python_warnings = name == "warnings"
            && installed("warnings.py")
            && self.resolver.resolve("_warnings").kind == Kind::Builtin;
        let bootstrap_platform = (name == "importlib._bootstrap_external"
            && installed("importlib/_bootstrap_external.py"))
        .then_some(self.resolver.platform.as_deref())
        .flatten();
        let mut platform_import_slots = Bindings::new();
        let mut windows_probe_absent = false;
        for stmt in suite {
            if let (Some(platform), ast::Stmt::If(i)) = (bootstrap_platform, &stmt) {
                if matches!(i.test.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="_MS_WINDOWS") {
                    let (active, inactive) = if platform == "win32" {
                        (&i.body, &i.orelse)
                    } else {
                        (&i.orelse, &i.body)
                    };
                    for stmt in inactive {
                        if let ast::Stmt::Import(import) = stmt {
                            for alias in &import.names {
                                let (local, _) = module_binding(alias);
                                let slot = symbol(name, local);
                                self.global_import_slots.insert(slot.clone());
                                platform_import_slots.insert(local.into(), Binding::Name(slot));
                            }
                        }
                    }
                    selected.extend(active.clone());
                    continue;
                }
            }
            if threading {
                if let ast::Stmt::Try(t) = &stmt {
                    if let (Some(ast::Stmt::Assign(a)), [ast::ExceptHandler::ExceptHandler(h)]) =
                        (t.body.first(), t.handlers.as_slice())
                    {
                        if matches!(a.value.as_ref(),ast::Expr::Attribute(field) if field.attr.as_str()=="get_native_id" && matches!(field.value.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="_thread"))
                            && matches!(h.type_.as_deref(),Some(ast::Expr::Name(n)) if n.id.as_str()=="AttributeError")
                            && t.finalbody.is_empty()
                        {
                            selected.extend(if self.resolver.thread_native_id {
                                t.body.clone()
                            } else {
                                h.body.clone()
                            });
                            continue;
                        }
                    }
                }
            }
            if python_warnings {
                if let ast::Stmt::Try(t) = &stmt {
                    if let (
                        Some(ast::Stmt::ImportFrom(i)),
                        [ast::ExceptHandler::ExceptHandler(h)],
                    ) = (t.body.first(), t.handlers.as_slice())
                    {
                        if i.module.as_ref().is_some_and(|m| m.as_str() == "_warnings")
                            && matches!(h.type_.as_deref(),Some(ast::Expr::Name(n)) if n.id.as_str()=="ImportError")
                            && t.finalbody.is_empty()
                        {
                            selected.extend(h.body.clone());
                            continue;
                        }
                    }
                }
            }
            if let ast::Stmt::Try(t) = &stmt {
                if let ([ast::Stmt::Import(i)], [ast::ExceptHandler::ExceptHandler(h)]) =
                    (t.body.as_slice(), t.handlers.as_slice())
                {
                    if builtin_import_error
                        && matches!(i.names.as_slice(),[a] if (a.name.as_str()=="_asyncio" && self.resolver.stdlib_extension("_asyncio")) || (a.name.as_str()=="_hashlib" && self.resolver.platform.as_deref()==Some("linux") && self.resolver.stdlib_extension("_hashlib")) ||
                            (a.name.as_str()=="fcntl" && self.resolver.stdlib_extension("fcntl") && !self.resolver.fcntl_constants.is_empty()))
                        && matches!(h.type_.as_deref(),Some(ast::Expr::Name(n)) if n.id.as_str()=="ImportError")
                        && t.finalbody.is_empty()
                    {
                        selected.extend(t.body.clone());
                        selected.extend(t.orelse.clone());
                        continue;
                    }
                }
            }
            if posix_subprocess {
                if let ast::Stmt::Try(t) = &stmt {
                    if let ([ast::Stmt::Import(i)], [ast::ExceptHandler::ExceptHandler(h)]) =
                        (t.body.as_slice(), t.handlers.as_slice())
                    {
                        if matches!(i.names.as_slice(),[a] if a.name.as_str()=="msvcrt" && a.asname.is_none())
                            && matches!(h.type_.as_deref(),Some(ast::Expr::Name(n)) if n.id.as_str()=="ModuleNotFoundError")
                            && h.name.is_none()
                            && t.finalbody.is_empty()
                            && boolean_assignment(&h.body, "_mswindows", false)
                            && boolean_assignment(&t.orelse, "_mswindows", true)
                        {
                            windows_probe_absent = true;
                            selected.extend(h.body.clone());
                            continue;
                        }
                    }
                }
                if windows_probe_absent {
                    if let ast::Stmt::If(i) = &stmt {
                        if matches!(i.test.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="_mswindows")
                        {
                            selected.extend(i.orelse.clone());
                            continue;
                        }
                    }
                }
            }
            if installed("multiprocessing/connection.py") {
                if let (Some(platform), ast::Stmt::If(i)) = (&self.resolver.platform, &stmt) {
                    if let ast::Expr::Compare(c) = i.test.as_ref() {
                        if matches!(c.left.as_ref(), ast::Expr::Attribute(a) if a.attr.as_str() == "platform"
                            && matches!(a.value.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "sys"))
                            && matches!(c.comparators.as_slice(), [ast::Expr::Constant(k)] if matches!(&k.value, ast::Constant::Str(v) if v == "win32"))
                        {
                            let windows = platform == "win32";
                            let taken = match c.ops.as_slice() {
                                [ast::CmpOp::Eq] => Some(windows),
                                [ast::CmpOp::NotEq] => Some(!windows),
                                _ => None,
                            };
                            if let Some(taken) = taken {
                                selected.extend(if taken {
                                    i.body.clone()
                                } else {
                                    i.orelse.clone()
                                });
                                continue;
                            }
                        }
                    }
                }
            }
            if platform_selectors {
                if let ast::Stmt::If(i) = &stmt {
                    if let Some(feature) = module_hasattr(&i.test, "select") {
                        selected.extend(if self.resolver.select_exports.contains_key(feature) {
                            i.body.clone()
                        } else {
                            i.orelse.clone()
                        });
                        continue;
                    }
                }
            }
            // The target's os.py selects its platform using sys.builtin_module_names.
            if let ast::Stmt::If(i) = &stmt {
                if posix_os
                    && matches!(i.test.as_ref(), ast::Expr::Compare(c)
                    if matches!(c.ops.as_slice(), [ast::CmpOp::In])
                    && matches!(c.left.as_ref(),ast::Expr::Constant(k) if matches!(&k.value,ast::Constant::Str(s) if s=="posix"))
                    && matches!(c.comparators.as_slice(),[ast::Expr::Name(n)] if n.id.as_str()=="_names"))
                {
                    for item in &i.body {
                        // os explicitly re-exports _exit, which the preceding
                        // star import omits. Its __all__ is a list of strings.
                        if let ast::Stmt::Try(t) = item {
                            let known_exit = self.resolver.posix_exports.contains_key("_exit")
                                && matches!(t.body.as_slice(), [ast::Stmt::ImportFrom(from), ast::Stmt::Expr(e)]
                                    if from.module.as_ref().is_some_and(|m| m.as_str()=="posix")
                                    && matches!(from.names.as_slice(), [a] if a.name.as_str()=="_exit" && a.asname.is_none())
                                    && matches!(e.value.as_ref(), ast::Expr::Call(c)
                                        if c.keywords.is_empty() && matches!(c.func.as_ref(), ast::Expr::Attribute(a)
                                            if a.attr.as_str()=="append" && matches!(a.value.as_ref(), ast::Expr::Name(n) if n.id.as_str()=="__all__"))
                                        && matches!(c.args.as_slice(), [ast::Expr::Constant(k)] if k.value==ast::Constant::Str("_exit".into()))))
                                && matches!(t.handlers.as_slice(), [ast::ExceptHandler::ExceptHandler(h)]
                                    if matches!(h.type_.as_deref(), Some(ast::Expr::Name(n)) if n.id.as_str()=="ImportError")
                                    && matches!(h.body.as_slice(), [ast::Stmt::Pass(_)]))
                                && t.orelse.is_empty()
                                && t.finalbody.is_empty();
                            if known_exit {
                                selected.extend(t.body.clone());
                                continue;
                            }
                        }
                        selected.push(item.clone());
                    }
                    continue;
                }
            }
            if stable_name {
                if let ast::Stmt::If(i) = &stmt {
                    if let Some(selected_body) = script_guard(&i.test, name) {
                        selected.extend(if selected_body {
                            i.body.clone()
                        } else {
                            i.orelse.clone()
                        });
                        continue;
                    }
                }
            }
            // The standalone binary uses the target stdlib's Python pickle engine.
            // Select its own accelerator fallbacks only inside the real pickle module.
            if name == "pickle"
                && self
                    .resolver
                    .stdlib
                    .as_ref()
                    .is_some_and(|root| path == root.join("pickle.py"))
                && self.resolver.stdlib_extension("_pickle")
                && builtin_import_error
            {
                if let ast::Stmt::Try(t) = &stmt {
                    if let (
                        [ast::Stmt::ImportFrom(i), ..],
                        [ast::ExceptHandler::ExceptHandler(h)],
                    ) = (t.body.as_slice(), t.handlers.as_slice())
                    {
                        if i.module.as_ref().is_some_and(|m| m.as_str() == "_pickle")
                            && i.level.is_none_or(|n| n.to_u32() == 0)
                            && matches!(h.type_.as_deref(), Some(ast::Expr::Name(n)) if n.id.as_str() == "ImportError")
                            && !h.body.is_empty()
                            && t.orelse.is_empty()
                            && t.finalbody.is_empty()
                        {
                            selected.extend(h.body.clone());
                            continue;
                        }
                    }
                }
            }
            if let ast::Stmt::Try(t) = &stmt {
                if let ([ast::Stmt::ImportFrom(i)], [ast::ExceptHandler::ExceptHandler(h)]) =
                    (t.body.as_slice(), t.handlers.as_slice())
                {
                    // A missing top-level package cannot execute any import-time code.
                    // Restrict the fold to the common optional-import sentinel.
                    if builtin_import_error
                        && self.resolver.version.is_some()
                        && i.level.is_none_or(|level| level.to_u32() == 0)
                        && i.module.as_ref().is_some_and(|m| {
                            self.resolver
                                .resolve(m.as_str().split('.').next().unwrap())
                                .kind
                                == Kind::Missing
                        })
                        && matches!(h.type_.as_deref(), Some(ast::Expr::Name(n)) if n.id.as_str()=="ImportError")
                        && h.name.is_none()
                        && t.finalbody.is_empty()
                        && matches!((i.names.as_slice(),h.body.as_slice()), ([alias],[ast::Stmt::Assign(a)]) if matches!(a.targets.as_slice(),[ast::Expr::Name(n)] if &n.id==alias.asname.as_ref().unwrap_or(&alias.name)) && matches!(a.value.as_ref(),ast::Expr::Constant(c) if c.value==ast::Constant::None))
                    {
                        selected.extend(h.body.clone());
                        continue;
                    }
                    if i.module
                        .as_ref()
                        .is_some_and(|m| matches!(m.as_str(), "_codecs" | "_locale"))
                        && i.level.is_none_or(|l| l.to_u32() == 0)
                        && matches!(i.names.as_slice(),[alias] if alias.name.as_str()=="*")
                        && matches!(h.type_.as_deref(),Some(ast::Expr::Name(n)) if n.id.as_str()=="ImportError")
                        && t.finalbody.is_empty()
                        && self
                            .resolver
                            .resolve(i.module.as_ref().unwrap().as_str())
                            .kind
                            == Kind::Builtin
                    {
                        let mut import = i.clone();
                        let names: Vec<_> = if i.module.as_ref().unwrap().as_str() == "_locale" {
                            self.resolver
                                .locale_exports
                                .keys()
                                .filter(|key| !key.starts_with('_'))
                                .collect()
                        } else {
                            self.resolver.codec_exports.iter().collect()
                        };
                        import.names = names
                            .into_iter()
                            .map(|name| ast::Alias {
                                range: i.range,
                                name: name.clone().into(),
                                asname: None,
                            })
                            .collect();
                        selected.push(ast::Stmt::ImportFrom(import));
                        selected.extend(t.orelse.clone());
                        continue;
                    }
                    let known_native_exports = match i.module.as_ref().map(|m| m.as_str()) {
                        Some("_hashlib")
                            if self.resolver.platform.as_deref() == Some("linux")
                                && self.resolver.stdlib_extension("_hashlib") =>
                        {
                            let exports = self.load("_hashlib")?;
                            i.names
                                .iter()
                                .all(|a| exports.contains_key(a.name.as_str()))
                        }
                        Some("_multiprocessing")
                            if self.resolver.platform.as_deref() == Some("linux")
                                && self.resolver.stdlib_extension("_multiprocessing") =>
                        {
                            let exports = self.load("_multiprocessing")?;
                            i.names
                                .iter()
                                .all(|a| exports.contains_key(a.name.as_str()))
                        }
                        Some("_queue") => i
                            .names
                            .iter()
                            .all(|a| matches!(a.name.as_str(), "Empty" | "SimpleQueue")),
                        Some("_abc") => i
                            .names
                            .iter()
                            .all(|a| self.resolver.abc_exports.contains(a.name.as_str())),
                        Some("_collections") => i.names.iter().all(|a| {
                            matches!(a.name.as_str(), "deque" | "defaultdict" | "OrderedDict")
                        }),
                        _ => false,
                    };
                    if known_native_exports
                        && builtin_import_error
                        && i.level.is_none_or(|l| l.to_u32() == 0)
                        && matches!(h.type_.as_deref(),Some(ast::Expr::Name(n)) if n.id.as_str()=="ImportError")
                        && h.name.is_none()
                        && t.finalbody.is_empty()
                        && self
                            .resolver
                            .stdlib_extension(i.module.as_ref().unwrap().as_str())
                    {
                        selected.extend(t.body.clone());
                        selected.extend(t.orelse.clone());
                        continue;
                    }
                }
            }
            selected.push(stmt);
        }
        let suite = if windows_probe_absent {
            posix_branches(selected)
        } else {
            selected
        };
        // A function can read a class global declared later. A declaration
        // reserves a slot; only executing the class statement initializes it.
        let classes: Bindings = suite
            .iter()
            .filter_map(|s| match s {
                ast::Stmt::ClassDef(c) => Some((
                    c.name.to_string(),
                    Binding::Name(format!("@class:{name}.{}", c.name)),
                )),
                _ => None,
            })
            .collect();
        let mut rebound_classes: BTreeSet<_> = suite
            .iter()
            .filter_map(|s| match s {
                ast::Stmt::Assign(a) => Some(&a.targets),
                _ => None,
            })
            .flatten()
            .filter_map(|target| match target {
                ast::Expr::Name(n) if classes.contains_key(n.id.as_str()) => Some(n.id.to_string()),
                _ => None,
            })
            .collect();
        let mut defined_classes = BTreeSet::new();
        for stmt in &suite {
            match stmt {
                ast::Stmt::ClassDef(c) => {
                    defined_classes.insert(c.name.as_str());
                }
                ast::Stmt::ImportFrom(import) => {
                    for alias in &import.names {
                        let local = alias.asname.as_ref().unwrap_or(&alias.name).as_str();
                        if defined_classes.contains(local) {
                            rebound_classes.insert(local.to_owned());
                        }
                    }
                }
                _ => {}
            }
        }
        let mut public_classes = classes.clone();
        for key in &rebound_classes {
            public_classes.insert(key.clone(), Binding::Name(symbol(name, key)));
        }
        self.declared_classes
            .insert(name.into(), public_classes.clone());
        // A wrapper may save an imported callable and then publish a new
        // function under its name. Keep the changing global distinct from
        // the compiled function declaration so earlier readers see updates.
        let deleted: BTreeSet<_> = suite
            .iter()
            .filter_map(|stmt| match stmt {
                ast::Stmt::Delete(d) => Some(&d.targets),
                _ => None,
            })
            .flatten()
            .filter_map(|t| match t {
                ast::Expr::Name(n) => Some(n.id.to_string()),
                _ => None,
            })
            .collect();
        let from_names: BTreeSet<_> = suite
            .iter()
            .filter_map(|stmt| match stmt {
                ast::Stmt::ImportFrom(import) => Some(&import.names),
                _ => None,
            })
            .flatten()
            .map(|a| a.asname.as_ref().unwrap_or(&a.name).as_str())
            .collect();
        let mut wrapper_slots: BTreeMap<_, _> = suite
            .iter()
            .filter_map(|stmt| match stmt {
                ast::Stmt::FunctionDef(f)
                    if from_names.contains(f.name.as_str())
                        || deleted.contains(f.name.as_str()) =>
                {
                    Some((
                        f.name.to_string(),
                        if deleted.contains(f.name.as_str()) {
                            symbol(name, f.name.as_str())
                        } else {
                            symbol(name, &format!("$binding_{}", f.name))
                        },
                    ))
                }
                _ => None,
            })
            .collect();
        // A caller compiled before a callee needs a late lookup. Populate that
        // slot when the def statement runs, so calling too early raises NameError.
        #[derive(Default)]
        struct References(BTreeSet<String>);
        impl rustpython_ast::Visitor for References {
            fn visit_expr_name(&mut self, n: ast::ExprName) {
                if n.ctx == ast::ExprContext::Load {
                    self.0.insert(n.id.to_string());
                }
            }
        }
        let mut references = References::default();
        for stmt in &suite {
            if let ast::Stmt::FunctionDef(f) = stmt {
                let key = f.name.as_str();
                if references.0.contains(key) {
                    wrapper_slots
                        .entry(key.into())
                        .or_insert_with(|| symbol(name, &format!("$binding_{key}")));
                }
            }
            if matches!(stmt, ast::Stmt::FunctionDef(_) | ast::Stmt::ClassDef(_)) {
                rustpython_ast::Visitor::visit_stmt(&mut references, stmt.clone());
            }
        }
        // Function bodies may read a guarded import that the module executes later.
        // Preserve the runtime slot, including the fallback value on ImportError.
        let global_modules: Bindings = strings
            .1
            .into_iter()
            .map(|key| {
                let slot = symbol(name, &key);
                self.global_import_slots.insert(slot.clone());
                (key, Binding::Name(slot))
            })
            .collect();
        let mut future_guards: Bindings = suite
            .iter()
            .filter_map(|stmt| match stmt {
                ast::Stmt::Try(t) => guarded_module(t)
                    .map(|(_, local)| (local.into(), Binding::Name(symbol(name, local)))),
                _ => None,
            })
            .collect();
        // Methods can access fields on a global initialized after the class
        // definition. Reserve data slots without executing the assignment early.
        for stmt in &suite {
            if let ast::Stmt::Assign(a) = stmt {
                for target in &a.targets {
                    if let ast::Expr::Name(n) = target {
                        future_guards
                            .entry(n.id.to_string())
                            .or_insert_with(|| Binding::Name(symbol(name, n.id.as_str())));
                    }
                }
            }
        }
        future_guards.extend(platform_import_slots);
        future_guards.extend(global_modules.clone());
        let mut future_functions: Bindings = suite
            .iter()
            .filter_map(|stmt| match stmt {
                ast::Stmt::FunctionDef(f) => Some((
                    f.name.to_string(),
                    Binding::Name(
                        wrapper_slots
                            .get(f.name.as_str())
                            .cloned()
                            .unwrap_or_else(|| symbol(name, f.name.as_str())),
                    ),
                )),
                _ => None,
            })
            .collect();
        self.cycle_functions.insert(
            name.into(),
            future_functions
                .keys()
                .map(|key| {
                    let slot = wrapper_slots
                        .get(key)
                        .cloned()
                        .unwrap_or_else(|| symbol(name, &format!("$binding_{key}")));
                    (key.clone(), Binding::Name(slot))
                })
                .collect(),
        );
        let suite_only_native_conversions = suite.iter().all(|s| matches!(s,
            ast::Stmt::ImportFrom(i) if i.module.as_ref().is_some_and(|m| matches!(m.as_str(), "_socket" | "enum")))
            || matches!(s,ast::Stmt::Assign(a) if matches!(a.targets.as_slice(),[ast::Expr::Name(n)] if matches!(n.id.as_str(),"__name__"|"__file__"|"__package__")) )
            || crate::enum_conversion::conversion(s).is_some());
        let mut replaced_class_bases = Bindings::new();
        let mut mutable_star_imports = BTreeSet::new();
        let mut guarded_globals = BTreeSet::new();
        let mut bindings = initial;
        let mut imported = BTreeMap::new();
        for mut stmt in expand_module_assignments(suite) {
            // socket runs these conversions before defining functions. In this
            // prefix all matching names are imported immutable C integers.
            if stable_name {
                if let Some(conversion) = crate::enum_conversion::conversion(&stmt) {
                    if (conversion.source.is_some()
                        || target_socket
                        || suite_only_native_conversions)
                        && self.convert_native_enum(conversion, &mut bindings, name, path)?
                    {
                        continue;
                    }
                }
            }
            let mut publish_definition = None;
            // os._exists tests membership in this module's globals. An imported
            // target builtin therefore makes its Python fallback unreachable.
            if posix_os
                && matches!(&stmt, ast::Stmt::If(i) if i.orelse.is_empty()
                && matches!(i.test.as_ref(),ast::Expr::UnaryOp(u) if u.op == ast::UnaryOp::Not
                    && matches!(u.operand.as_ref(),ast::Expr::Call(c) if c.keywords.is_empty()
                        && matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.as_str()=="_exists")
                        && matches!(c.args.as_slice(),[ast::Expr::Constant(k)] if matches!(&k.value,ast::Constant::Str(key) if imported.contains_key(key))))))
            {
                continue;
            }
            if redundant_import_fallback(&stmt, &bindings, &imported) {
                continue;
            }
            if matches!(
                stmt,
                ast::Stmt::Import(_)
                    | ast::Stmt::ImportFrom(_)
                    | ast::Stmt::ClassDef(_)
                    | ast::Stmt::FunctionDef(_)
            ) {
                if let Some(partial) = self.active.get_mut(name) {
                    partial.clone_from(&bindings);
                }
            }
            if let ast::Stmt::Try(t) = &mut stmt {
                if let Some((target, _)) = guarded_module(t)
                    .filter(|(_, local)| builtin_import_error && !bindings.contains_key(*local))
                {
                    let resolution = self.resolver.resolve(target);
                    if resolution.kind == Kind::Source
                        || builtin_namespace(target) && self.resolver.stdlib_extension(target)
                    {
                        if let Some(partial) = self.active.get_mut(name) {
                            partial.clone_from(&bindings);
                        }
                        let before = bindings.clone();
                        let mut success = before.clone();
                        self.guarded_statements(&mut t.body, &mut success, name, package, path)?;
                        let ast::ExceptHandler::ExceptHandler(h) = &mut t.handlers[0];
                        rewrite_expr(
                            h.type_.as_deref_mut().unwrap(),
                            &before,
                            name,
                            &BTreeSet::new(),
                            &self.cache,
                        )?;
                        let mut failure = before;
                        let alias = h.name.as_ref().map(ToString::to_string);
                        if let Some(key) = &alias {
                            let slot = symbol(name, key);
                            failure.insert(key.clone(), Binding::Name(slot.clone()));
                            h.name = Some(slot.into());
                        }
                        self.guarded_statements(&mut h.body, &mut failure, name, package, path)?;
                        if let Some(key) = alias {
                            failure.remove(&key);
                        }
                        self.guarded_statements(&mut t.orelse, &mut success, name, package, path)?;
                        for (key, value) in success.into_iter().chain(failure) {
                            if value == Binding::Name(symbol(name, &key)) {
                                if !bindings.contains_key(&key) {
                                    guarded_globals.insert(key.clone());
                                }
                                bindings.insert(key, value);
                            }
                        }
                        self.origins
                            .push(compiler::Origin::new(name, path.display()));
                        self.flat.push(stmt);
                        continue;
                    }
                }
            }
            match &mut stmt {
                ast::Stmt::Import(import) => {
                    for alias in &import.names {
                        let module = alias.name.as_str();
                        let path_alias = self.posix_path_alias(module);
                        if path_alias && alias.asname.is_none() {
                            self.load("os")?;
                            self.emit_import(name, "os", import.range, path);
                        }
                        self.load(if path_alias { "posixpath" } else { module })?;
                        self.emit_import(
                            name,
                            if path_alias { "@os-path" } else { module },
                            import.range,
                            path,
                        );
                        if alias.asname.is_none() && !path_alias {
                            for (end, _) in module
                                .match_indices('.')
                                .skip(1)
                                .chain(std::iter::once((module.len(), ".")))
                            {
                                let prefix = &module[..end];
                                if prefix.contains('.') {
                                    bindings.insert(
                                        format!("@dotted-import:{prefix}"),
                                        Binding::Module(prefix.into()),
                                    );
                                }
                            }
                        }
                        let (local, bound) = module_binding(alias);
                        let bound = if path_alias && alias.asname.is_some() {
                            "posixpath"
                        } else {
                            bound
                        };
                        if guarded_globals.remove(local) {
                            // Functions compiled inside the guard read this global slot.
                            // Publish the unconditional import there as well.
                            self.flat.push(copy_slot(
                                import.range,
                                &symbol(name, local),
                                &format!("@load-module:{bound}"),
                            ));
                            self.origins
                                .push(compiler::Origin::new(name, path.display()));
                            bindings.remove(local);
                            imported.remove(local);
                        }
                        let value = if alias.asname.is_some()
                            && self.child_publications.contains_key(bound)
                        {
                            let slot = symbol(name, local);
                            self.flat.push(copy_slot(
                                import.range,
                                &slot,
                                &format!("@from-field:{bound}"),
                            ));
                            self.origins
                                .push(compiler::Origin::new(name, path.display()));
                            Binding::Name(slot)
                        } else if deleted.contains(local) {
                            if bound != "sys"
                                && !builtin_namespace(bound)
                                && !self
                                    .cache
                                    .get(bound)
                                    .is_some_and(|b| b.contains_key("__file__"))
                            {
                                return Err(format!(
                                    "deleting an alias requires a linked module namespace: {bound}"
                                ));
                            }
                            let slot = symbol(name, local);
                            self.flat.push(copy_slot(
                                import.range,
                                &slot,
                                &format!("@source-module:{bound}"),
                            ));
                            self.origins
                                .push(compiler::Origin::new(name, path.display()));
                            Binding::Name(slot)
                        } else {
                            Binding::Module(bound.into())
                        };
                        bind(&mut bindings, &mut imported, local, bound, value)?;
                    }
                    continue;
                }
                ast::Stmt::ImportFrom(import) => {
                    let base = absolute_from(
                        package,
                        import.level.map(|l| l.to_u32()).unwrap_or(0),
                        import.module.as_ref().map(|m| m.as_str()),
                    )?;
                    let path_alias = self.posix_path_alias(&base);
                    let base = if path_alias {
                        "posixpath".to_owned()
                    } else {
                        base
                    };
                    // A package may import a child during its own initialization.
                    let exports = if let Some(partial) = self.active.get(&base) {
                        partial.clone()
                    } else {
                        self.load(&base)?
                    };
                    self.emit_import(
                        name,
                        if path_alias { "@os-path" } else { &base },
                        import.range,
                        path,
                    );
                    let star_import = matches!(import.names.as_slice(),[a] if a.name.as_str()=="*");
                    if base == "posix"
                        && self.resolver.resolve("posix").kind == Kind::Builtin
                        && matches!(import.names.as_slice(),[alias] if alias.name.as_str()=="*")
                    {
                        import.names = self
                            .resolver
                            .posix_exports
                            .keys()
                            .filter(|k| !k.starts_with('_'))
                            .map(|k| ast::Alias {
                                range: import.range,
                                name: k.as_str().into(),
                                asname: None,
                            })
                            .collect();
                    }
                    if base == "_signal"
                        && self.resolver.resolve(&base).kind == Kind::Builtin
                        && matches!(import.names.as_slice(),[alias] if alias.name.as_str()=="*")
                    {
                        import.names = self
                            .resolver
                            .signal
                            .exports
                            .iter()
                            .map(|name| ast::Alias {
                                range: import.range,
                                name: name.clone().into(),
                                asname: None,
                            })
                            .collect();
                    }
                    if matches!(import.names.as_slice(), [a] if a.name.as_str()=="*")
                        && !self.active.contains_key(&base)
                    {
                        if let Some(names) = self.star_exports.get(&base) {
                            import.names = names
                                .iter()
                                .map(|key| ast::Alias {
                                    range: import.range,
                                    name: key.as_str().into(),
                                    asname: None,
                                })
                                .collect();
                        }
                    }
                    for alias in &import.names {
                        if alias.name.as_str() == "*" {
                            return Err("star imports require __all__ and export analysis".into());
                        }
                        let attr = alias.name.as_str();
                        if posix_os && base == "posix" && assigned.contains(attr) {
                            mutable_star_imports.insert(attr.to_owned());
                        }
                        // A dependency reached through a function-local import can be
                        // compiled before its caller has finished declaring classes.
                        // Read the class slot when this import actually executes.
                        let future_declaration = self
                            .declared_classes
                            .get(&base)
                            .and_then(|decls| decls.get(attr))
                            .or_else(|| {
                                self.cycle_functions
                                    .get(&base)
                                    .and_then(|decls| decls.get(attr))
                            })
                            .filter(|_| !exports.contains_key(attr))
                            .cloned();
                        if future_declaration.is_some()
                            && self
                                .cycle_functions
                                .get(&base)
                                .is_some_and(|decls| decls.contains_key(attr))
                        {
                            self.imported_cycle_functions
                                .insert((base.clone(), attr.into()));
                        }
                        let mut value = match exports.get(attr).or(future_declaration.as_ref()) {
                            Some(binding) => binding.clone(),
                            None => {
                                let child = format!("{base}.{}", alias.name);
                                if self.resolver.resolve(&child).kind == Kind::Missing {
                                    let target = (base.clone(), attr.to_owned());
                                    if self.active.contains_key(&base)
                                        && self.relative_import_names.contains(&target)
                                    {
                                        self.late_module_aliases.insert(target);
                                        let local =
                                            alias.asname.as_ref().unwrap_or(&alias.name).as_str();
                                        let from = format!("@import:{}", symbol(&base, attr));
                                        let slot = symbol(name, local);
                                        self.flat.push(copy_slot(import.range, &slot, &from));
                                        self.origins
                                            .push(compiler::Origin::new(name, path.display()));
                                        bind(
                                            &mut bindings,
                                            &mut imported,
                                            local,
                                            &format!("{base}.{attr}"),
                                            Binding::Name(slot),
                                        )?;
                                        continue;
                                    }
                                    if self.dynamic_exports.contains(&base) {
                                        let local =
                                            alias.asname.as_ref().unwrap_or(&alias.name).as_str();
                                        let slot = symbol(name, local);
                                        self.flat.push(copy_slot(
                                            import.range,
                                            &slot,
                                            &format!("@from-field:{base}.{attr}"),
                                        ));
                                        self.origins
                                            .push(compiler::Origin::new(name, path.display()));
                                        bind(
                                            &mut bindings,
                                            &mut imported,
                                            local,
                                            &format!("{base}.{attr}"),
                                            Binding::Name(slot),
                                        )?;
                                        continue;
                                    }
                                    return Err(format!("from {base} import {} requires an export the linker cannot resolve (at {})", alias.name, path.display()));
                                }
                                self.load(&child)?;
                                self.emit_import(name, &child, import.range, path);
                                Binding::Module(child)
                            }
                        };
                        let local = alias.asname.as_ref().unwrap_or(&alias.name).as_str();
                        if self
                            .late_module_aliases
                            .contains(&(name.to_owned(), local.to_owned()))
                        {
                            let source = match &value {
                                Binding::Module(m) => format!("@source-module:{m}"),
                                Binding::Name(n) => n.clone(),
                            };
                            self.flat
                                .push(copy_slot(import.range, &symbol(name, local), &source));
                            self.origins
                                .push(compiler::Origin::new(name, path.display()));
                        }
                        if star_import
                            && future_functions.contains_key(local)
                            && !wrapper_slots.contains_key(local)
                        {
                            let slot = symbol(name, &format!("$binding_{local}"));
                            wrapper_slots.insert(local.to_owned(), slot.clone());
                            future_functions.insert(local.to_owned(), Binding::Name(slot));
                        }
                        let replaces_child = base.rsplit_once('.') == Some((name, local))
                            && matches!(value, Binding::Name(_));
                        if replaces_child {
                            self.child_publications
                                .insert(base.clone(), symbol(name, local));
                        }
                        // `from m import value` copies the binding at import time;
                        // it must not become a live reference to m.value.
                        if let Binding::Name(source) = &value {
                            let is_function = self.flat.iter().any(|s| matches!(s, ast::Stmt::FunctionDef(f) if f.name.as_str() == source));
                            if classes.contains_key(local) {
                                replaced_class_bases.insert(local.to_owned(), value.clone());
                            }
                            if replaces_child
                                || future_declaration.is_some()
                                || replaced_class_bases.contains_key(local)
                                || mutable_star_imports.contains(local)
                                || source.starts_with("@time-field:")
                                || deleted.contains(local)
                                || wrapper_slots.contains_key(local)
                                || (!is_function && !source.starts_with('@'))
                            {
                                let target = wrapper_slots
                                    .get(local)
                                    .cloned()
                                    .unwrap_or_else(|| symbol(name, local));
                                let source = if future_declaration.is_some()
                                    || (!is_function && source.starts_with("__pyr_"))
                                {
                                    format!("@import:{source}")
                                } else {
                                    source.clone()
                                };
                                self.flat.push(copy_slot(import.range, &target, &source));
                                self.origins
                                    .push(compiler::Origin::new(name, path.display()));
                                value = Binding::Name(target);
                            }
                        }
                        if star_import
                            && self
                                .reflected_reexports
                                .contains(&(name.into(), local.into()))
                        {
                            let target = symbol(name, local);
                            let source = match &value {
                                Binding::Module(m) => format!("@source-module:{m}"),
                                Binding::Name(slot) => slot.clone(),
                            };
                            if source != target {
                                self.flat.push(copy_slot(import.range, &target, &source));
                                self.origins
                                    .push(compiler::Origin::new(name, path.display()));
                            }
                        }
                        if rebound_classes.contains(local)
                            && !imported.contains_key(local)
                            && bindings.get(local) == Some(&value)
                            && matches!(&value, Binding::Name(slot) if slot == &symbol(name, local))
                        {
                            // The executed class and its replacement share the public global.
                            // copy_slot above already published the freshly imported object.
                            imported.insert(local.to_owned(), format!("{base}.{attr}"));
                            continue;
                        }
                        bind(
                            &mut bindings,
                            &mut imported,
                            local,
                            &format!("{base}.{}", alias.name),
                            value,
                        )?;
                    }
                    continue;
                }
                ast::Stmt::ClassDef(c) => {
                    let local = c.name.to_string();
                    for decorator in &mut c.decorator_list {
                        rewrite_expr(decorator, &bindings, name, &BTreeSet::new(), &self.cache)?;
                    }
                    if c.bases.is_empty() {
                        if let [ast::Expr::Call(call)] = c.decorator_list.as_slice() {
                            if matches!(&*call.func,ast::Expr::Name(n) if n.id.as_str()=="@enum._simple_enum")
                                && call.keywords.is_empty()
                                && matches!(call.args.as_slice(),[ast::Expr::Name(n)] if matches!(n.id.as_str(),"@enum.Enum"|"@enum.StrEnum"|"@enum.IntEnum"|"@enum.IntFlag"))
                            {
                                c.bases = call.args.clone();
                                c.decorator_list.clear();
                                for member in &mut c.body {
                                    if let ast::Stmt::Assign(a) = member {
                                        if let Some(Binding::Name(slot)) =
                                            lookup(&a.value, &bindings, &self.cache)
                                        {
                                            if let Some(n) = slot
                                                .strip_prefix("@native-int:")
                                                .and_then(|v| v.parse::<i64>().ok())
                                            {
                                                *a.value = ast::Expr::Constant(ast::ExprConstant {
                                                    range: a.value.range(),
                                                    value: ast::Constant::Int(n.into()),
                                                    kind: None,
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    c.body = crate::private_names::class_body(&local, std::mem::take(&mut c.body));
                    if let [base] = c.bases.as_mut_slice() {
                        let prior = match base {
                            ast::Expr::Name(n) if n.id.as_str() == local => {
                                replaced_class_bases.get(&local).cloned()
                            }
                            _ => None,
                        };
                        if let Some(Binding::Name(slot)) =
                            prior.or_else(|| lookup(base, &bindings, &self.cache))
                        {
                            if slot.starts_with("@class:")
                                || slot.starts_with("@exc:")
                                || matches!(
                                    slot.as_str(),
                                    "@enum.Enum"
                                        | "@enum.StrEnum"
                                        | "@enum.IntEnum"
                                        | "@enum.IntFlag"
                                )
                            {
                                *base = ast::Expr::Name(ast::ExprName {
                                    range: base.range(),
                                    id: slot.into(),
                                    ctx: ast::ExprContext::Load,
                                });
                            }
                        }
                    }
                    if let [ast::Expr::Name(base)] = c.bases.as_mut_slice() {
                        if matches!(base.id.as_str(), "object" | "list")
                            && !bindings.contains_key(base.id.as_str())
                        {
                            base.id = format!("@builtin.{}", base.id).into();
                        }
                        if matches!(
                            base.id.as_str(),
                            "Exception" | "BaseException" | "SystemExit" | "OSError" | "ValueError"
                        ) && !bindings.contains_key(base.id.as_str())
                        {
                            base.id = format!("@exc:{}", base.id).into();
                        }
                    }
                    if c.bases.len() > 1 {
                        for base in &mut c.bases {
                            rewrite_expr(base, &bindings, name, &BTreeSet::new(), &self.cache)?;
                        }
                    }
                    let replaces_import = replaced_class_bases.remove(&local).is_some()
                        && imported.remove(&local).is_some();
                    if bindings.contains_key(&local) && !replaces_import {
                        return Err(format!("unsupported class rebinding: {local}"));
                    }
                    let Binding::Name(slot) = classes[&local].clone() else {
                        unreachable!()
                    };
                    if c.bases.is_empty()
                        || matches!(c.bases.as_slice(), [ast::Expr::Name(base)] if base.id.as_str().starts_with("@class:") || matches!(base.id.as_str(),"@builtin.list" | "@builtin.object"))
                        || (c.bases.len() > 1 && c.bases.iter().all(|base| matches!(base, ast::Expr::Name(n) if n.id.starts_with("@class:") || n.id.as_str()=="@builtin.object")))
                    {
                        let class_bindings = compiler::assigned_names(&c.body);
                        let mut properties = BTreeSet::new();
                        let mut field_bindings = bindings.clone();
                        let mut method_globals = future_guards.clone();
                        method_globals.extend(future_functions.clone());
                        method_globals.extend(public_classes.clone());
                        method_globals.extend(bindings.clone());
                        method_globals.insert(local.clone(), public_classes[&local].clone());
                        for member in &mut c.body {
                            if let ast::Stmt::Assign(a) = member {
                                for target in &a.targets {
                                    if let ast::Expr::Name(n) = target {
                                        properties.remove(n.id.as_str());
                                    }
                                }
                                rewrite_expr(
                                    &mut a.value,
                                    &field_bindings,
                                    name,
                                    &BTreeSet::new(),
                                    &self.cache,
                                )?;
                                if let [ast::Expr::Name(key)] = a.targets.as_slice() {
                                    field_bindings.insert(
                                        key.id.to_string(),
                                        Binding::Name(format!("@member:{}", key.id)),
                                    );
                                }
                            }
                            if let ast::Stmt::FunctionDef(f) = member {
                                for arg in f
                                    .args
                                    .posonlyargs
                                    .iter_mut()
                                    .chain(&mut f.args.args)
                                    .chain(&mut f.args.kwonlyargs)
                                {
                                    if let Some(ast::Expr::Name(n)) = arg.default.as_deref_mut() {
                                        if let Some(Binding::Name(member)) =
                                            field_bindings.get(n.id.as_str())
                                        {
                                            if let Some(value) = member
                                                .strip_prefix("@native-int:")
                                                .and_then(|v| v.parse::<i64>().ok())
                                            {
                                                arg.default = Some(Box::new(ast::Expr::Constant(
                                                    ast::ExprConstant {
                                                        range: n.range,
                                                        value: ast::Constant::Int(value.into()),
                                                        kind: None,
                                                    },
                                                )));
                                            } else if let Some(key) =
                                                member.strip_prefix("@member:")
                                            {
                                                n.id = format!(
                                                    "@default:{slot}:{}:{}:{key}",
                                                    f.name, arg.def.arg
                                                )
                                                .into();
                                            }
                                        }
                                    }
                                }
                                let key = crate::private_names::key(&local, f.name.as_str());
                                field_bindings
                                    .insert(key.clone(), Binding::Name(format!("@member:{key}")));
                                if compiler::supported_method_name(f.name.as_str()) {
                                    let was_property = properties.remove(f.name.as_str());
                                    for decorator in &mut f.decorator_list {
                                        if was_property
                                            && matches!(decorator,ast::Expr::Attribute(a) if a.attr.as_str()=="setter" && matches!(a.value.as_ref(),ast::Expr::Name(n) if n.id==f.name))
                                        {
                                            *decorator = ast::Expr::Name(ast::ExprName {
                                                range: decorator.range(),
                                                id: "@decorator:property_setter".into(),
                                                ctx: ast::ExprContext::Load,
                                            });
                                        }
                                        if let ast::Expr::Name(n) = decorator {
                                            if matches!(
                                                n.id.as_str(),
                                                "property" | "staticmethod" | "classmethod"
                                            ) && !bindings.contains_key(n.id.as_str())
                                                && !class_bindings.contains(n.id.as_str())
                                            {
                                                n.id = format!("@decorator:{}", n.id).into();
                                            }
                                        }
                                    }
                                    if matches!(f.decorator_list.as_slice(),[ast::Expr::Name(n)] if n.id.as_str()=="@decorator:property")
                                    {
                                        properties.insert(f.name.to_string());
                                    }
                                    self.rewrite_function(f, &method_globals, name, package)?;
                                }
                            }
                        }
                    }
                    if replaces_import || rebound_classes.contains(&local) {
                        let public = symbol(name, &local);
                        publish_definition = Some(copy_slot(c.range, &public, &slot));
                        bindings.insert(local, Binding::Name(public));
                    } else {
                        bindings.insert(local, Binding::Name(slot.clone()));
                    }
                    c.name = slot.into();
                }
                ast::Stmt::Assign(assign) => {
                    if let [ast::Expr::Attribute(a)] = assign.targets.as_mut_slice() {
                        if let Some(Binding::Name(slot)) = lookup(&a.value, &bindings, &self.cache)
                        {
                            if slot.starts_with("@class:") {
                                *a.value = ast::Expr::Name(ast::ExprName {
                                    range: a.range,
                                    id: slot.into(),
                                    ctx: ast::ExprContext::Load,
                                });
                                rewrite_expr(
                                    &mut assign.value,
                                    &bindings,
                                    name,
                                    &BTreeSet::new(),
                                    &self.cache,
                                )?;
                                self.origins
                                    .push(compiler::Origin::new(name, path.display()));
                                self.flat.push(stmt);
                                continue;
                            }
                        }
                    }
                    if let [ast::Expr::Attribute(a)] = assign.targets.as_mut_slice() {
                        rewrite_expr(&mut a.value, &bindings, name, &BTreeSet::new(), &self.cache)?;
                        rewrite_expr(
                            &mut assign.value,
                            &bindings,
                            name,
                            &BTreeSet::new(),
                            &self.cache,
                        )?;
                        self.origins
                            .push(compiler::Origin::new(name, path.display()));
                        self.flat.push(stmt);
                        continue;
                    }
                    rewrite_expr(
                        &mut assign.value,
                        &bindings,
                        name,
                        &BTreeSet::new(),
                        &self.cache,
                    )?;
                    let assigned = compiler::assigned_names(std::slice::from_ref(&stmt));
                    for local in assigned {
                        if (classes.contains_key(&local) && !rebound_classes.contains(&local))
                            || (imported.contains_key(&local)
                                && !mutable_star_imports.contains(&local))
                            || matches!(local.as_str(), "print" | "str" | "len" | "divmod")
                        {
                            return Err(format!(
                                "rebinding imports or builtins is unsupported: {local}"
                            ));
                        }
                        bindings.insert(local.clone(), Binding::Name(symbol(name, &local)));
                    }
                    let ast::Stmt::Assign(a) = &mut stmt else {
                        unreachable!()
                    };
                    for t in &mut a.targets {
                        rewrite_assignment_target(t, &bindings, name, &self.cache)?;
                    }
                }
                ast::Stmt::Try(t)
                    if t.finalbody.is_empty()
                        && t.orelse.is_empty()
                        && matches!(t.body.as_slice(), [ast::Stmt::Assign(a)] if matches!(a.targets.as_slice(), [ast::Expr::Name(_)]))
                        && matches!(t.handlers.as_slice(), [ast::ExceptHandler::ExceptHandler(h)] if h.name.is_none()
                            && matches!(h.body.as_slice(), [ast::Stmt::Assign(a)] if matches!(a.targets.as_slice(), [ast::Expr::Name(_)]))) =>
                {
                    let ast::ExceptHandler::ExceptHandler(handler) = &mut t.handlers[0];
                    if let Some(exc) = &mut handler.type_ {
                        rewrite_expr(exc, &bindings, name, &BTreeSet::new(), &self.cache)?;
                    }
                    let mut after = bindings.clone();
                    for node in t.body.iter_mut().chain(&mut handler.body) {
                        let ast::Stmt::Assign(a) = node else {
                            unreachable!()
                        };
                        let ast::Expr::Name(target) = &mut a.targets[0] else {
                            unreachable!()
                        };
                        let local = target.id.to_string();
                        if imported.contains_key(&local) {
                            return Err(format!(
                                "guarded assignment would rebind an import: {local}"
                            ));
                        }
                        rewrite_expr(&mut a.value, &bindings, name, &BTreeSet::new(), &self.cache)?;
                        let slot = symbol(name, &local);
                        target.id = slot.clone().into();
                        after.insert(local, Binding::Name(slot));
                    }
                    bindings = after;
                }
                ast::Stmt::Try(t)
                    if matches!(t.body.as_slice(), [ast::Stmt::Raise(_)])
                        && t.finalbody.is_empty()
                        && t.handlers.len() == 1 =>
                {
                    let mut visible = bindings.clone();
                    for n in &mut t.body {
                        rewrite_module_branch(n, &bindings, name, &self.cache)?;
                    }
                    let ast::ExceptHandler::ExceptHandler(h) = &mut t.handlers[0];
                    if let Some(exc) = &mut h.type_ {
                        rewrite_expr(exc, &bindings, name, &BTreeSet::new(), &self.cache)?;
                    }
                    if let Some(alias) = &mut h.name {
                        let normalized = symbol(name, alias.as_str());
                        if imported.contains_key(alias.as_str()) {
                            return Err("exception handler would rebind an import".into());
                        }
                        visible.insert(alias.to_string(), Binding::Name(normalized.clone()));
                        *alias = normalized.into();
                    }
                    for key in compiler::assigned_names(&h.body) {
                        if imported.contains_key(&key) {
                            return Err("handler would rebind an import".into());
                        }
                        let value = Binding::Name(symbol(name, &key));
                        visible.insert(key.clone(), value.clone());
                        bindings.insert(key, value);
                    }
                    for n in &mut h.body {
                        rewrite_module_branch(n, &visible, name, &self.cache)?;
                    }
                    for n in &mut t.orelse {
                        rewrite_module_branch(n, &bindings, name, &self.cache)?;
                    }
                }
                ast::Stmt::Delete(d) => {
                    for t in &mut d.targets {
                        if let ast::Expr::Name(n) = t {
                            let local = n.id.to_string();
                            let binding = bindings.remove(&local);
                            if imported.remove(&local).is_some()
                                && !matches!(&binding,Some(Binding::Name(slot)) if slot==&symbol(name,&local) || wrapper_slots.get(&local)==Some(slot))
                            {
                                return Err(format!("deleting an unmaterialized import: {local}"));
                            }
                            if let Some(Binding::Name(slot)) = binding {
                                n.id = slot.into();
                                continue;
                            }
                        }
                        rewrite_assignment_target(t, &bindings, name, &self.cache)?;
                    }
                }
                ast::Stmt::If(_)
                | ast::Stmt::While(_)
                | ast::Stmt::For(_)
                | ast::Stmt::AugAssign(_) => {
                    match &mut stmt {
                        ast::Stmt::If(i) => {
                            self.nested_modules(&mut i.body, true)?;
                            self.nested_modules(&mut i.orelse, true)?;
                        }
                        ast::Stmt::For(f) => {
                            self.nested_modules(&mut f.body, true)?;
                            self.nested_modules(&mut f.orelse, true)?;
                        }
                        ast::Stmt::While(w) => {
                            self.nested_modules(&mut w.body, true)?;
                            self.nested_modules(&mut w.orelse, true)?;
                        }
                        _ => (),
                    }
                    let mut branch_bindings = bindings.clone();
                    for local in compiler::assigned_names(std::slice::from_ref(&stmt)) {
                        let target = symbol(name, &local);
                        if matches!(local.as_str(), "print" | "str" | "len" | "divmod")
                            || imported.contains_key(&local)
                            || matches!(bindings.get(&local), Some(Binding::Module(_)))
                        {
                            return Err(format!(
                                "conditional assignment would rebind an import or builtin: {local}"
                            ));
                        }
                        branch_bindings.insert(local, Binding::Name(target));
                    }
                    for local in possible_assignments(std::slice::from_ref(&stmt))
                        .into_iter()
                        .chain(compiler::conditional_bindings(std::slice::from_ref(&stmt)).1)
                    {
                        bindings.insert(local.clone(), Binding::Name(symbol(name, &local)));
                    }
                    rewrite_module_branch(&mut stmt, &branch_bindings, name, &self.cache)?;
                }
                ast::Stmt::FunctionDef(function) => {
                    let local = function.name.to_string();
                    if imported.contains_key(&local)
                        && !matches!(bindings.get(&local), Some(Binding::Name(slot)) if wrapper_slots.get(&local) == Some(slot))
                    {
                        return Err(format!("function would rebind an import: {local}"));
                    }
                    // Resolve decorator names in the defining module at definition time.
                    for decorator in &mut function.decorator_list {
                        rewrite_expr(decorator, &bindings, name, &BTreeSet::new(), &self.cache)?;
                    }
                    for arg in function
                        .args
                        .posonlyargs
                        .iter_mut()
                        .chain(&mut function.args.args)
                        .chain(&mut function.args.kwonlyargs)
                    {
                        if let Some(ast::Expr::Name(n)) = arg.default.as_deref_mut() {
                            if n.id.as_str() == "Warning" && !bindings.contains_key("Warning") {
                                n.id = "@builtin.Warning".into();
                            }
                        }
                    }
                    let mut visible = future_guards.clone();
                    visible.extend(future_functions.clone());
                    visible.extend(public_classes.clone());
                    visible.extend(bindings.clone());
                    self.rewrite_function(function, &visible, name, package)?;
                    if self
                        .imported_cycle_functions
                        .remove(&(name.into(), local.clone()))
                    {
                        if let Some(Binding::Name(slot)) = self
                            .cycle_functions
                            .get(name)
                            .and_then(|decls| decls.get(&local))
                        {
                            wrapper_slots.insert(local.clone(), slot.clone());
                        }
                    }
                    let dispatched = function.decorator_list.iter().any(|d| {
                        matches!(d,ast::Expr::Name(n) if n.id.as_str()==symbol("functools","singledispatch"))
                        || matches!(d,ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Attribute(a) if a.attr.as_str()=="register"))
                        || matches!(d,ast::Expr::Attribute(a) if a.attr.as_str()=="register")
                    });
                    let generated = if dispatched {
                        symbol(
                            name,
                            &format!("$decorated_{}_{local}", u32::from(function.range.start())),
                        )
                    } else if deleted.contains(&local) {
                        symbol(name, &format!("$definition_{local}"))
                    } else {
                        symbol(name, &local)
                    };
                    if dispatched {
                        let target = wrapper_slots
                            .get(&local)
                            .cloned()
                            .unwrap_or_else(|| symbol(name, &format!("$binding_{local}")));
                        let range = function.range;
                        let mut value = ast::Expr::Name(ast::ExprName {
                            range,
                            id: generated.clone().into(),
                            ctx: ast::ExprContext::Load,
                        });
                        let mut decorators = Vec::new();
                        for (i, d) in function.decorator_list.drain(..).enumerate() {
                            let temp = format!("{generated}$decorator{i}");
                            let mut eval = copy_slot(range, &temp, &generated);
                            if let ast::Stmt::Assign(a) = &mut eval {
                                *a.value = d;
                            }
                            self.flat.push(eval);
                            self.origins
                                .push(compiler::Origin::new(name, path.display()));
                            decorators.push(temp);
                        }
                        for temp in decorators.into_iter().rev() {
                            value = ast::Expr::Call(ast::ExprCall {
                                range,
                                func: Box::new(ast::Expr::Name(ast::ExprName {
                                    range,
                                    id: temp.into(),
                                    ctx: ast::ExprContext::Load,
                                })),
                                args: vec![value],
                                keywords: vec![],
                            });
                        }
                        let mut assign = copy_slot(range, &target, &generated);
                        if let ast::Stmt::Assign(a) = &mut assign {
                            *a.value = value;
                        }
                        publish_definition = Some(assign);
                        bindings.insert(local, Binding::Name(target));
                    } else if let Some(slot) = wrapper_slots.get(&local) {
                        publish_definition = Some(copy_slot(function.range, slot, &generated));
                        bindings.insert(local, Binding::Name(slot.clone()));
                    } else {
                        bindings.insert(local, Binding::Name(generated.clone()));
                    }
                    if function.name.as_str() == "__getattr__" {
                        self.local_from_slots.insert(generated.clone());
                    }
                    function.name = generated.clone().into();
                    if matches!(function.decorator_list.as_slice(),[ast::Expr::Call(c)] if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()==symbol("functools","wraps")))
                    {
                        let decorator = function.decorator_list.pop().unwrap();
                        let range = function.range;
                        let application = ast::StmtExpr {
                            range,
                            value: Box::new(ast::Expr::Call(ast::ExprCall {
                                range,
                                func: Box::new(decorator),
                                args: vec![ast::Expr::Name(ast::ExprName {
                                    range,
                                    id: generated.into(),
                                    ctx: ast::ExprContext::Load,
                                })],
                                keywords: vec![],
                            })),
                        };
                        self.origins
                            .push(compiler::Origin::new(name, path.display()));
                        self.flat.push(stmt);
                        stmt = ast::Stmt::Expr(application);
                    }
                }
                _ => rewrite_stmt(
                    &mut stmt,
                    &bindings,
                    name,
                    &BTreeSet::new(),
                    &self.cache,
                    false,
                )?,
            }
            self.origins
                .push(compiler::Origin::new(name, path.display()));
            self.flat.push(stmt);
            if let Some(publish) = publish_definition {
                self.origins
                    .push(compiler::Origin::new(name, path.display()));
                self.flat.push(publish);
            }
        }
        if path.file_name().is_some_and(|p| p == "__init__.py") {
            for child in self.cache.keys() {
                if let Some(suffix) = child.strip_prefix(&format!("{name}.")) {
                    if !suffix.contains('.') {
                        match bindings.get(suffix) {
                            Some(Binding::Name(_)) if self.child_publications.contains_key(child) => (),
                            Some(Binding::Name(_)) => return Err(format!("package attribute/submodule conflict requires partial state: {child}")),
                            Some(Binding::Module(target)) if target != child => return Err(format!("package module rebinding is unsupported: {child}")),
                            _ => { bindings.insert(suffix.into(), Binding::Module(child.clone())); }
                        }
                    }
                }
            }
        }
        for (key, value) in global_modules {
            // A global written only inside a function has a runtime slot, but
            // the first attribute read may still need module.__getattr__.
            if bindings.contains_key("__getattr__") && !bindings.contains_key(&key) {
                bindings.insert(format!("@lazy-global:{key}"), value.clone());
            }
            bindings.entry(key).or_insert(value);
        }
        self.declared_classes.remove(name);
        self.cycle_functions.remove(name);
        bindings.retain(|key, _| !key.starts_with("@dotted-import:"));
        Ok(bindings)
    }
}

fn initialization(module: &str, range: ast::text_size::TextRange) -> Vec<ast::Stmt> {
    let mut prefix = String::new();
    module
        .split('.')
        .map(|part| {
            if !prefix.is_empty() {
                prefix.push('.');
            }
            prefix.push_str(part);
            ast::Stmt::Expr(ast::StmtExpr {
                range,
                value: Box::new(ast::Expr::Name(ast::ExprName {
                    range,
                    id: format!("@initialize:{prefix}").into(),
                    ctx: ast::ExprContext::Load,
                })),
            })
        })
        .collect()
}
fn declared_globals(f: &ast::StmtFunctionDef) -> BTreeSet<String> {
    f.body
        .iter()
        .filter_map(|s| match s {
            ast::Stmt::Global(g) => Some(&g.names),
            _ => None,
        })
        .flatten()
        .map(|n| n.to_string())
        .collect()
}
fn global_imports(f: &ast::StmtFunctionDef) -> BTreeSet<String> {
    let declared = declared_globals(f);
    f.body
        .iter()
        .filter_map(|s| match s {
            ast::Stmt::Import(i) => Some(&i.names),
            _ => None,
        })
        .flatten()
        .map(|a| module_binding(a).0)
        .filter(|n| declared.contains(*n))
        .map(str::to_owned)
        .collect()
}
fn function_locals(f: &ast::StmtFunctionDef) -> BTreeSet<String> {
    let mut names = compiler::assigned_names(&f.body);
    names.extend(compiler::conditional_locals(&f.body));
    names.extend(crate::closure_scope::Names::function(f).bound);
    names.extend(
        f.args
            .posonlyargs
            .iter()
            .chain(&f.args.args)
            .chain(&f.args.kwonlyargs)
            .map(|a| a.def.arg.to_string()),
    );
    names.extend(
        [&f.args.vararg, &f.args.kwarg]
            .into_iter()
            .flatten()
            .map(|a| a.arg.to_string()),
    );
    for stmt in &f.body {
        if let ast::Stmt::Global(decl) = stmt {
            names.extend(decl.names.iter().map(|n| n.to_string()));
        }
    }
    names
}
fn lookup(
    expr: &ast::Expr,
    bindings: &Bindings,
    modules: &BTreeMap<String, Bindings>,
) -> Option<Binding> {
    match expr {
        ast::Expr::Name(n) => bindings.get(n.id.as_str()).cloned(),
        ast::Expr::Attribute(a) => match lookup(&a.value, bindings, modules)? {
            Binding::Module(name) => modules
                .get(&name)
                .and_then(|fields| fields.get(a.attr.as_str()))
                .or_else(|| bindings.get(&format!("@dotted-import:{name}.{}", a.attr)))
                .cloned(),
            Binding::Name(name) if name == "@contextvars.Token" && a.attr.as_str() == "MISSING" => {
                Some(Binding::Name("@contextvars.MISSING".into()))
            }
            Binding::Name(name)
                if name == "@inspect.Parameter"
                    && matches!(
                        a.attr.as_str(),
                        "empty"
                            | "POSITIONAL_ONLY"
                            | "POSITIONAL_OR_KEYWORD"
                            | "VAR_POSITIONAL"
                            | "KEYWORD_ONLY"
                            | "VAR_KEYWORD"
                    ) =>
            {
                Some(Binding::Name(format!("@parameter.{}", a.attr)))
            }
            Binding::Name(name)
                if matches!(name.as_str(), "@sys.stdout" | "@sys.stderr")
                    && a.attr.as_str() == "buffer" =>
            {
                Some(Binding::Name(format!("{name}.buffer")))
            }
            Binding::Name(name) if name == "@sys.stdin" && a.attr.as_str() == "buffer" => {
                Some(Binding::Name("@sys.stdin.buffer".into()))
            }
            Binding::Name(name) if name == "@sys.stdin.buffer" && a.attr.as_str() == "read" => {
                Some(Binding::Name("@sys.stdin.buffer.read".into()))
            }
            Binding::Name(name) if name == "@sys.stdin" && a.attr.as_str() == "read" => {
                Some(Binding::Name("@sys.stdin.read".into()))
            }
            Binding::Name(name) if name == "@inspect.Signature" && a.attr.as_str() == "empty" => {
                Some(Binding::Name("@parameter.empty".into()))
            }
            Binding::Name(name)
                if name == "@itertools.chain" && a.attr.as_str() == "from_iterable" =>
            {
                Some(Binding::Name("@itertools.chain_from_iterable".into()))
            }
            Binding::Name(name) if name == "@_datetime.timezone" && a.attr.as_str() == "utc" => {
                Some(Binding::Name("@_datetime.utc".into()))
            }
            _ => None,
        },
        _ => None,
    }
}

// Python evaluates the RHS once, then assigns targets from left to right.
fn expand_module_assignments(suite: Vec<ast::Stmt>) -> Vec<ast::Stmt> {
    let mut result = Vec::new();
    for stmt in suite {
        let ast::Stmt::Assign(mut assignment) = stmt else {
            result.push(stmt);
            continue;
        };
        if assignment.targets.len() < 2 {
            result.push(ast::Stmt::Assign(assignment));
            continue;
        }
        let range = assignment.range;
        let temporary = |ctx| {
            ast::Expr::Name(ast::ExprName {
                range,
                ctx,
                id: format!("@assignment_{}", u32::from(range.start())).into(),
            })
        };
        let targets = std::mem::replace(
            &mut assignment.targets,
            vec![temporary(ast::ExprContext::Store)],
        );
        result.push(ast::Stmt::Assign(assignment));
        for target in targets {
            result.push(ast::Stmt::Assign(ast::StmtAssign {
                range,
                targets: vec![target],
                value: Box::new(temporary(ast::ExprContext::Load)),
                type_comment: None,
            }));
        }
        result.push(ast::Stmt::Delete(ast::StmtDelete {
            range,
            targets: vec![temporary(ast::ExprContext::Del)],
        }));
    }
    result
}
fn rewrite_assignment_target(
    target: &mut ast::Expr,
    bindings: &Bindings,
    module: &str,
    modules: &BTreeMap<String, Bindings>,
) -> Result<(), String> {
    if let ast::Expr::Attribute(a) = target {
        return rewrite_expr(&mut a.value, bindings, module, &BTreeSet::new(), modules);
    }
    if matches!(target, ast::Expr::Subscript(_)) {
        return rewrite_expr(target, bindings, module, &BTreeSet::new(), modules);
    }
    rename_target(target, module)
}
fn rename_target(target: &mut ast::Expr, module: &str) -> Result<(), String> {
    match target {
        ast::Expr::Name(n) => n.id = symbol(module, n.id.as_str()).into(),
        ast::Expr::Tuple(t) => {
            for v in &mut t.elts {
                rename_target(v, module)?;
            }
        }
        _ => return Err("unsupported module assignment target".into()),
    }
    Ok(())
}
fn optional_field_bindings(
    receiver: &ast::Expr,
    field: &str,
    bindings: &Bindings,
    locals: &BTreeSet<String>,
    modules: &BTreeMap<String, Bindings>,
) -> Option<Bindings> {
    let ast::Expr::Name(name) = receiver else {
        return None;
    };
    let Binding::Module(parent) = bindings.get(name.id.as_str())? else {
        return None;
    };
    let fields = modules.get(parent)?;
    if locals.contains(name.id.as_str())
        || (parent != "sys" && !fields.contains_key("__file__"))
        || fields.contains_key(field)
    {
        return None;
    }
    let mut branch = bindings.clone();
    branch.insert(
        format!("@hasattr:{parent}.{field}"),
        Binding::Module(parent.clone()),
    );
    Some(branch)
}

// If a tested module feature is absent, the fallback may use older APIs.
fn feature_fallback(
    test: &ast::Expr,
    bindings: &Bindings,
    locals: &BTreeSet<String>,
    modules: &BTreeMap<String, Bindings>,
) -> Option<Bindings> {
    let ast::Expr::Call(c) = test else {
        return None;
    };
    let ast::Expr::Name(name) = c.args.first()? else {
        return None;
    };
    module_hasattr(test, name.id.as_str())?;
    let Binding::Module(parent) = bindings.get(name.id.as_str())? else {
        return None;
    };
    if bindings.contains_key("hasattr")
        || locals.contains("hasattr")
        || locals.contains(name.id.as_str())
        || !(builtin_namespace(parent) || modules.get(parent)?.contains_key("__file__"))
    {
        return None;
    }
    let mut fallback = bindings.clone();
    fallback.insert(
        format!("@feature-fallback:{parent}"),
        Binding::Module(parent.clone()),
    );
    Some(fallback)
}

fn guarded_branch_bindings(
    test: &ast::Expr,
    bindings: &Bindings,
    locals: &BTreeSet<String>,
    modules: &BTreeMap<String, Bindings>,
) -> Option<Bindings> {
    let mut guarded = None;
    if let ast::Expr::Call(c) = test {
        if let Some(receiver @ ast::Expr::Name(name)) = c.args.first() {
            if !bindings.contains_key("hasattr") && !locals.contains("hasattr") {
                guarded = module_hasattr(test, name.id.as_str()).and_then(|field| {
                    optional_field_bindings(receiver, field, bindings, locals, modules)
                });
            }
        }
    }
    if tests_target_platform(test, bindings, locals) {
        guarded
            .get_or_insert_with(|| bindings.clone())
            .insert("@platform-branch".into(), Binding::Module("os".into()));
    }
    guarded
}

fn rewrite_module_branch(
    stmt: &mut ast::Stmt,
    bindings: &Bindings,
    module: &str,
    modules: &BTreeMap<String, Bindings>,
) -> Result<(), String> {
    match stmt {
        ast::Stmt::If(i) => {
            let locals = BTreeSet::new();
            let guarded = guarded_branch_bindings(&i.test, bindings, &locals, modules);
            let fallback = feature_fallback(&i.test, bindings, &locals, modules);
            rewrite_expr(&mut i.test, bindings, module, &locals, modules)?;
            for node in &mut i.body {
                rewrite_module_branch(node, guarded.as_ref().unwrap_or(bindings), module, modules)?;
            }
            for node in &mut i.orelse {
                rewrite_module_branch(
                    node,
                    fallback.as_ref().unwrap_or(bindings),
                    module,
                    modules,
                )?;
            }
            Ok(())
        }
        ast::Stmt::Assign(a) => {
            rewrite_expr(&mut a.value, bindings, module, &BTreeSet::new(), modules)?;
            for t in &mut a.targets {
                rewrite_assignment_target(t, bindings, module, modules)?;
            }
            Ok(())
        }
        ast::Stmt::While(w) => {
            rewrite_expr(&mut w.test, bindings, module, &BTreeSet::new(), modules)?;
            for n in &mut w.body {
                rewrite_module_branch(n, bindings, module, modules)?;
            }
            Ok(())
        }
        ast::Stmt::For(f) => {
            rewrite_expr(&mut f.iter, bindings, module, &BTreeSet::new(), modules)?;
            rename_target(&mut f.target, module)?;
            for n in f.body.iter_mut().chain(&mut f.orelse) {
                rewrite_module_branch(n, bindings, module, modules)?;
            }
            Ok(())
        }
        ast::Stmt::AugAssign(a) => {
            rewrite_expr(&mut a.value, bindings, module, &BTreeSet::new(), modules)?;
            rewrite_assignment_target(&mut a.target, bindings, module, modules)
        }
        ast::Stmt::Delete(d) => {
            for target in &mut d.targets {
                rewrite_assignment_target(target, bindings, module, modules)?;
            }
            Ok(())
        }
        _ => rewrite_stmt(stmt, bindings, module, &BTreeSet::new(), modules, false),
    }
}

fn possible_assignments(suite: &[ast::Stmt]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for stmt in suite {
        match stmt {
            ast::Stmt::Assign(_) => {
                names.extend(compiler::assigned_names(std::slice::from_ref(stmt)))
            }
            ast::Stmt::If(i) => {
                let literal = match i.test.as_ref() {
                    ast::Expr::Constant(c) => match c.value {
                        ast::Constant::Bool(b) => Some(b),
                        _ => None,
                    },
                    _ => None,
                };
                if literal != Some(false) {
                    names.extend(possible_assignments(&i.body));
                }
                if literal != Some(true) {
                    names.extend(possible_assignments(&i.orelse));
                }
            }
            _ => (),
        }
    }
    names
}
fn builtin_globals_call(expr: &ast::Expr) -> bool {
    matches!(expr, ast::Expr::Call(c) if c.args.is_empty() && c.keywords.is_empty()
        && matches!(&*c.func, ast::Expr::Name(n) if n.id.as_str() == "globals"))
}

fn rewrite_expr(
    expr: &mut ast::Expr,
    bindings: &Bindings,
    module: &str,
    locals: &BTreeSet<String>,
    modules: &BTreeMap<String, Bindings>,
) -> Result<(), String> {
    match expr {
        ast::Expr::NamedExpr(n) => rewrite_expr(&mut n.value, bindings, module, locals, modules)?,
        ast::Expr::Await(y) => rewrite_expr(&mut y.value, bindings, module, locals, modules)?,
        ast::Expr::YieldFrom(y) => rewrite_expr(&mut y.value, bindings, module, locals, modules)?,
        ast::Expr::Yield(y) => {
            if let Some(value) = &mut y.value {
                rewrite_expr(value, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::Name(n) => {
            if n.id.as_str() == "@coroutine-body"
                || n.id.as_str().starts_with("@load-module:")
                || locals.contains(n.id.as_str())
                || (matches!(n.id.as_str(), "print" | "str" | "len" | "divmod")
                    && !bindings.contains_key(n.id.as_str()))
            {
                return Ok(());
            }
            if matches!(
                n.id.as_str(),
                "ValueError"
                    | "NotImplementedError"
                    | "TypeError"
                    | "KeyError"
                    | "LookupError"
                    | "AttributeError"
                    | "UnicodeError"
                    | "UnicodeDecodeError"
                    | "RuntimeError"
                    | "StopAsyncIteration"
                    | "StopIteration"
                    | "InterruptedError"
                    | "ChildProcessError"
                    | "OSError"
                    | "EOFError"
                    | "ArithmeticError"
                    | "OverflowError"
                    | "ModuleNotFoundError"
                    | "ImportError"
                    | "IndexError"
                    | "NameError"
            ) && !bindings.contains_key(n.id.as_str())
            {
                n.id = format!("@exc:{}", n.id).into();
                return Ok(());
            }
            n.id = match bindings.get(n.id.as_str()) {
                Some(Binding::Name(name)) => name.clone().into(),
                Some(Binding::Module(name))
                    if (name.as_str() == "sys" || builtin_namespace(name.as_str()))
                        || modules
                            .get(name)
                            .is_some_and(|b| b.contains_key("__file__")) =>
                {
                    format!("@source-module:{name}").into()
                }
                Some(Binding::Module(name)) => {
                    return Err(format!("runtime module {name} requires a linked source namespace in {module} at byte {}", u32::from(n.range.start())))
                }
                None if n.id.as_str() == "NotImplemented" => "@builtin.NotImplemented".into(),
                None if matches!(
                    n.id.as_str(),
                    "bool"
                        | "set"
                        | "bytearray"
                        | "bytes"
                        | "sum"
                        | "max"
                        | "min"
                        | "frozenset"
                        | "float"
                        | "list"
                        | "tuple"
                        | "dict"
                        | "open"
                        | "object"
                        | "Exception"
                        | "SystemExit"
                        | "BaseException"
                        | "Warning"
                        | "ResourceWarning"
                        | "UserWarning"
                        | "DeprecationWarning"
                        | "isinstance"
                        | "issubclass"
                        | "setattr"
                        | "getattr"
                        | "hasattr"
                        | "enumerate"
                        | "zip"
                        | "super"
                        | "range"
                        | "type"
                        | "int"
                        | "next"
                        | "iter"
                        | "callable"
                        | "slice"
                        | "repr"
                        | "abs"
                        | "any"
                        | "all"
                        | "map"
                        | "filter"
                ) =>
                {
                    format!("@builtin.{}", n.id).into()
                }
                None => symbol(module, n.id.as_str()).into(),
            };
        }
        ast::Expr::Attribute(a) => {
            if matches!(a.attr.as_str(), "readline" | "read" | "buffer")
                && matches!(lookup(&a.value, bindings, modules), Some(Binding::Name(slot)) if slot == "@sys.stdin" || slot == "@sys.stdin.buffer")
            {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if matches!(a.attr.as_str(), "fileno" | "isatty")
                && matches!(lookup(&a.value,bindings,modules),Some(Binding::Name(slot)) if matches!(slot.as_str(),"@sys.stdin"|"@sys.stdout"|"@sys.stderr"|"@sys.stdin.buffer"|"@sys.stdout.buffer"|"@sys.stderr.buffer"))
            {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if matches!(a.attr.as_str(), "write" | "buffer" | "flush")
                && matches!(lookup(&a.value,bindings,modules),Some(Binding::Name(slot)) if matches!(slot.as_str(),"@sys.stdout"|"@sys.stderr"|"@sys.stdout.buffer"|"@sys.stderr.buffer"))
            {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if matches!(
                a.attr.as_str(),
                "join" | "maketrans" | "lower" | "capitalize" | "strip" | "lstrip" | "rstrip"
            ) && matches!(a.value.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="str" && !locals.contains("str") && !bindings.contains_key("str"))
            {
                return Ok(());
            }
            if matches!(a.value.as_ref(), ast::Expr::Constant(c) if matches!(c.value, ast::Constant::Str(_)))
                && matches!(
                    a.attr.as_str(),
                    "format" | "lower" | "strip" | "lstrip" | "rstrip" | "capitalize"
                )
            {
                return Ok(());
            }
            // An attribute of a call result belongs to the returned object. Link
            // the call normally, then let lowering validate the member access.
            if matches!(a.value.as_ref(), ast::Expr::Call(_)) {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if let Some(Binding::Name(slot)) = lookup(&a.value, bindings, modules) {
                let mut root = a.value.as_ref();
                while let ast::Expr::Attribute(attr) = root {
                    root = attr.value.as_ref();
                }
                if slot.starts_with("__pyr_")
                    && !matches!(root,ast::Expr::Name(n) if locals.contains(n.id.as_str()))
                {
                    return rewrite_expr(&mut a.value, bindings, module, locals, modules);
                }
                if slot.starts_with("@class:")
                    && !matches!(root,ast::Expr::Name(n) if locals.contains(n.id.as_str()))
                {
                    *expr = ast::Expr::Name(ast::ExprName {
                        range: a.range,
                        id: format!("@classfield:{slot}:{}", a.attr).into(),
                        ctx: ast::ExprContext::Load,
                    });
                    return Ok(());
                }
            }
            if matches!(a.attr.as_str(), "copy" | "fromkeys")
                && matches!(a.value.as_ref(), ast::Expr::Name(n) if matches!(n.id.as_str(), "list" | "dict" | "set" | "bytearray") && !locals.contains(n.id.as_str()) && !bindings.contains_key(n.id.as_str()))
            {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if matches!(
                a.attr.as_str(),
                "__name__"
                    | "__all__"
                    | "__dict__"
                    | "__file__"
                    | "__package__"
                    | "__module__"
                    | "__qualname__"
                    | "__doc__"
                    | "__annotations__"
                    | "__type_params__"
                    | "__wrapped__"
                    | "__func__"
                    | "__mro__"
                    | "__bases__"
                    | "__class__"
                    | "args"
                    | "__await__"
                    | "__next__"
                    | "__self__"
                    | "__init__"
                    | "__str__"
                    | "old_value"
                    | "var"
                    | "cr_code"
                    | "cr_running"
                    | "__code__"
                    | "__new__"
                    | "fromhex"
                    | "from_bytes"
                    | "bit_length"
                    | "to_bytes"
                    | "fromkeys"
                    | "maketrans"
                    | "__enter__"
                    | "__exit__"
                    | "__missing__"
                    | "__setstate__"
                    | "__repr__"
                    | "__getattribute__"
                    | "__setattr__"
                    | "__getstate__"
                    | "__flags__"
                    | "__args__"
                    | "__origin__"
                    | "__unpacked__"
                    | "__members__"
                    | "__globals__"
                    | "__cause__"
                    | "__context__"
                    | "__suppress_context__"
                    | "__traceback__"
                    | "__callback__"
                    | "__get__"
                    | "__set__"
                    | "fget"
                    | "fset"
                    | "__closure__"
                    | "__add__"
                    | "__objclass__"
                    | "__subclasses__"
                    | "__prepare__"
                    | "__isub__"
                    | "__iand__"
                    | "__ixor__"
                    | "__mro_entries__"
                    | "__fspath__"
                    | "__lt__"
                    | "__le__"
                    | "__gt__"
                    | "__ge__"
                    | "__eq__"
                    | "__ne__"
                    | "__contains__"
                    | "append"
                    | "appendleft"
                    | "extendleft"
                    | "popleft"
                    | "pop"
                    | "maxlen"
                    | "rotate"
                    | "reverse"
                    | "year"
                    | "month"
                    | "day"
                    | "hour"
                    | "minute"
                    | "second"
                    | "microsecond"
                    | "fold"
                    | "tzinfo"
                    | "days"
                    | "seconds"
                    | "microseconds"
                    | "major"
                    | "minor"
                    | "micro"
                    | "releaselevel"
                    | "serial"
                    | "tm_year"
                    | "tm_mon"
                    | "tm_mday"
                    | "tm_hour"
                    | "tm_min"
                    | "tm_sec"
                    | "tm_wday"
                    | "tm_yday"
                    | "tm_isdst"
                    | "tm_zone"
                    | "tm_gmtoff"
            ) && !matches!(
                lookup(&a.value, bindings, modules),
                Some(Binding::Module(_))
            ) {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if a.attr.as_str() == "execute"
                && matches!(a.value.as_ref(), ast::Expr::Name(n) if !locals.contains(n.id.as_str()))
                && matches!(lookup(&a.value, bindings, modules), Some(Binding::Name(slot)) if slot == "@sqlite3.Connection")
            {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            // A qualified source-data slot can itself hold an object. Resolve
            // the module prefix statically and read the object's fields at runtime.
            let mut parent = a.value.as_ref();
            while let ast::Expr::Attribute(field) = parent {
                if matches!(lookup(parent, bindings, modules), Some(Binding::Name(slot)) if slot.starts_with("__pyr_") || slot.starts_with("@class:"))
                {
                    return rewrite_expr(&mut a.value, bindings, module, locals, modules);
                }
                if let Some(Binding::Module(owner)) = lookup(&field.value, bindings, modules) {
                    if modules.get(&owner).is_some_and(|fields| {
                        fields.contains_key(&format!("@pending:{}", field.attr))
                    }) {
                        return rewrite_expr(&mut a.value, bindings, module, locals, modules);
                    }
                }
                parent = &field.value;
            }
            // A local with the same spelling must not resolve to a module alias.
            let mut root = a.value.as_ref();
            while let ast::Expr::Attribute(parent) = root {
                root = &parent.value;
            }
            if matches!(
                a.value.as_ref(),
                ast::Expr::Attribute(_) | ast::Expr::Subscript(_)
            ) && matches!(root,ast::Expr::Name(n) if !locals.contains(n.id.as_str()) && matches!(bindings.get(n.id.as_str()),Some(Binding::Name(slot)) if slot.starts_with("@class:")))
            {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if matches!(
                root,
                ast::Expr::Call(_) | ast::Expr::Subscript(_) | ast::Expr::BinOp(_)
            ) {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if matches!(root, ast::Expr::Name(n) if (locals.contains(n.id.as_str()) && !matches!(bindings.get(n.id.as_str()),Some(Binding::Module(_)))) || matches!(bindings.get(n.id.as_str()),Some(Binding::Name(slot)) if !slot.starts_with('@') || slot.starts_with("@member:")))
            {
                return rewrite_expr(&mut a.value, bindings, module, locals, modules);
            }
            if matches!(root, ast::Expr::Name(n) if locals.contains(n.id.as_str())) {
                return Err(format!(
                    "unsupported local attribute .{} in {module} at byte {}",
                    a.attr,
                    u32::from(a.range.start())
                ));
            }
            if let Some(Binding::Module(parent)) = lookup(&a.value, bindings, modules) {
                if (parent == "sys"
                    && matches!(
                        a.attr.as_str(),
                        "last_traceback"
                            | "last_value"
                            | "last_type"
                            | "ps1"
                            | "ps2"
                            | "excepthook"
                            | "__excepthook__"
                    ))
                    || (parent == "builtins" && a.attr.as_str() == "_")
                    || bindings.contains_key(&format!("@hasattr:{parent}.{}", a.attr))
                    || modules.get(&parent).is_some_and(|fields| {
                        fields.contains_key(&format!("@lazy-global:{}", a.attr))
                            || (fields.contains_key(&format!("@pending:{}", a.attr))
                                || fields.contains_key("__getattr__")
                                || (bindings.contains_key("@platform-branch")
                                    && (parent == "sys" || fields.contains_key("__file__"))))
                                && !fields.contains_key(a.attr.as_str())
                    })
                {
                    *a.value = ast::Expr::Name(ast::ExprName {
                        range: a.range,
                        ctx: ast::ExprContext::Load,
                        id: format!("@source-module:{parent}").into(),
                    });
                    return Ok(());
                }
            }
            if let ast::Expr::Name(n) = root {
                if let Some(Binding::Module(parent)) = bindings.get(n.id.as_str()) {
                    if bindings.contains_key(&format!("@feature-fallback:{parent}"))
                        && lookup(&a.value, bindings, modules)
                            .and_then(|base| match base {
                                Binding::Module(m) => modules.get(&m)?.get(a.attr.as_str()),
                                _ => None,
                            })
                            .is_none()
                    {
                        return rewrite_expr(&mut a.value, bindings, module, locals, modules);
                    }
                }
            }
            if a.attr.as_str() == "__dict__" && a.ctx == ast::ExprContext::Load {
                if let Some(Binding::Module(parent)) = lookup(&a.value, bindings, modules) {
                    *expr = ast::Expr::Name(ast::ExprName {
                        range: a.range,
                        id: format!("@globals:{parent}").into(),
                        ctx: ast::ExprContext::Load,
                    });
                    return Ok(());
                }
            }
            let attr = a.attr.clone();
            let offset = u32::from(a.range.start());
            let linked = match lookup(expr, bindings, modules) {
                Some(Binding::Name(slot)) => Some(slot),
                Some(Binding::Module(m))
                    if (m.as_str() == "sys" || builtin_namespace(m.as_str()))
                        || modules.get(&m).is_some_and(|b| b.contains_key("__file__")) =>
                {
                    Some(format!("@source-module:{m}"))
                }
                _ => None,
            };
            if let Some(name) = linked {
                *expr = ast::Expr::Name(ast::ExprName {
                    range: expr.range(),
                    id: name.into(),
                    ctx: ast::ExprContext::Load,
                });
            } else {
                return Err(format!(
                    "unresolved or unsupported attribute .{} in {module} at byte {}",
                    attr, offset
                ));
            }
        }
        e if builtin_globals_call(e)
            && !bindings.contains_key("globals")
            && !locals.contains("globals") =>
        {
            *e = ast::Expr::Name(ast::ExprName {
                range: e.range(),
                id: format!("@globals:{module}").into(),
                ctx: ast::ExprContext::Load,
            });
        }
        ast::Expr::Call(c) => {
            if let ast::Expr::Attribute(a) = c.func.as_mut() {
                if a.attr.as_str() == "append"
                    && !matches!(
                        lookup(&a.value, bindings, modules),
                        Some(Binding::Module(_))
                    )
                {
                    rewrite_expr(&mut a.value, bindings, module, locals, modules)?;
                    for kw in &mut c.keywords {
                        rewrite_expr(&mut kw.value, bindings, module, locals, modules)?;
                    }
                    for arg in &mut c.args {
                        rewrite_expr(arg, bindings, module, locals, modules)?;
                    }
                    return Ok(());
                }
            }
            if let ast::Expr::Attribute(a) = c.func.as_ref() {
                if a.attr.as_str() == "join" && matches!(a.value.as_ref(), ast::Expr::Constant(_)) {
                    // IR lowering checks the generator body and its private induction variable.
                    if let [ast::Expr::GeneratorExp(g)] = c.args.as_mut_slice() {
                        for clause in &mut g.generators {
                            rewrite_expr(&mut clause.iter, bindings, module, locals, modules)?;
                        }
                        return Ok(());
                    }
                }
            }
            let linked_method = lookup(&c.func, bindings, modules).is_some();
            if let ast::Expr::Attribute(a) = c.func.as_mut() {
                if compiler::native_method(a.attr.as_str())
                    && !linked_method
                    && !matches!(
                        lookup(&a.value, bindings, modules),
                        Some(Binding::Module(_))
                    )
                {
                    rewrite_expr(&mut a.value, bindings, module, locals, modules)?;
                    for kw in &mut c.keywords {
                        rewrite_expr(&mut kw.value, bindings, module, locals, modules)?;
                    }
                    for arg in &mut c.args {
                        rewrite_expr(arg, bindings, module, locals, modules)?;
                    }
                    return Ok(());
                }
            }
            rewrite_expr(&mut c.func, bindings, module, locals, modules)?;
            for kw in &mut c.keywords {
                rewrite_expr(&mut kw.value, bindings, module, locals, modules)?;
            }
            for arg in &mut c.args {
                rewrite_expr(arg, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::Starred(s) => rewrite_expr(&mut s.value, bindings, module, locals, modules)?,
        ast::Expr::Set(s) => {
            for item in &mut s.elts {
                rewrite_expr(item, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::JoinedStr(s) => {
            for part in &mut s.values {
                rewrite_expr(part, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::FormattedValue(v) => {
            rewrite_expr(&mut v.value, bindings, module, locals, modules)?
        }
        ast::Expr::Dict(d) => {
            for key in d.keys.iter_mut().flatten() {
                rewrite_expr(key, bindings, module, locals, modules)?;
            }
            for value in &mut d.values {
                rewrite_expr(value, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::List(l) => {
            for e in &mut l.elts {
                rewrite_expr(e, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::Tuple(t) => {
            for e in &mut t.elts {
                rewrite_expr(e, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::ListComp(_)
        | ast::Expr::SetComp(_)
        | ast::Expr::DictComp(_)
        | ast::Expr::GeneratorExp(_) => {
            let (generators, elements) = match expr {
                ast::Expr::ListComp(c) => (&mut c.generators, vec![&mut c.elt]),
                ast::Expr::SetComp(c) => (&mut c.generators, vec![&mut c.elt]),
                ast::Expr::GeneratorExp(c) => (&mut c.generators, vec![&mut c.elt]),
                ast::Expr::DictComp(c) => (&mut c.generators, vec![&mut c.key, &mut c.value]),
                _ => unreachable!(),
            };
            let mut nested = locals.clone();
            let mut visible = bindings.clone();
            for clause in generators {
                rewrite_expr(&mut clause.iter, &visible, module, &nested, modules)?;
                let mut names = BTreeSet::new();
                compiler::target_names(&clause.target, &mut names);
                for name in names {
                    visible.remove(&name);
                    nested.insert(name);
                }
                for test in &mut clause.ifs {
                    rewrite_expr(test, &visible, module, &nested, modules)?;
                }
            }
            for elt in elements {
                rewrite_expr(elt, &visible, module, &nested, modules)?;
            }
        }
        ast::Expr::Subscript(s) => {
            rewrite_expr(&mut s.value, bindings, module, locals, modules)?;
            rewrite_expr(&mut s.slice, bindings, module, locals, modules)?;
        }
        ast::Expr::Slice(s) => {
            for bound in [&mut s.lower, &mut s.upper, &mut s.step]
                .into_iter()
                .flatten()
            {
                rewrite_expr(bound, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::IfExp(i) => {
            rewrite_expr(&mut i.test, bindings, module, locals, modules)?;
            rewrite_expr(&mut i.body, bindings, module, locals, modules)?;
            rewrite_expr(&mut i.orelse, bindings, module, locals, modules)?;
        }
        ast::Expr::BinOp(b) => {
            rewrite_expr(&mut b.left, bindings, module, locals, modules)?;
            rewrite_expr(&mut b.right, bindings, module, locals, modules)?;
        }
        ast::Expr::UnaryOp(u) => rewrite_expr(&mut u.operand, bindings, module, locals, modules)?,
        ast::Expr::BoolOp(b) => {
            for value in &mut b.values {
                rewrite_expr(value, bindings, module, locals, modules)?;
            }
        }
        ast::Expr::Compare(c) => {
            rewrite_expr(&mut c.left, bindings, module, locals, modules)?;
            for value in &mut c.comparators {
                rewrite_expr(value, bindings, module, locals, modules)?;
            }
        }
        _ => (), // Unsupported syntax is rejected by the checked IR lowering.
    }
    Ok(())
}
fn rewrite_stmt(
    stmt: &mut ast::Stmt,
    bindings: &Bindings,
    module: &str,
    locals: &BTreeSet<String>,
    modules: &BTreeMap<String, Bindings>,
    in_function: bool,
) -> Result<(), String> {
    match stmt {
        ast::Stmt::FunctionDef(f) if in_function => {
            for arg in f
                .args
                .posonlyargs
                .iter_mut()
                .chain(&mut f.args.args)
                .chain(&mut f.args.kwonlyargs)
            {
                if let Some(default) = arg.default.as_deref_mut() {
                    rewrite_expr(default, bindings, module, locals, modules)?;
                }
            }
            let mut lexical = locals.clone();
            lexical.extend(function_locals(f));
            for s in &mut f.body {
                rewrite_stmt(s, bindings, module, &lexical, modules, in_function)?;
            }
            Ok(())
        }
        ast::Stmt::With(w) => {
            for item in &mut w.items {
                rewrite_expr(&mut item.context_expr, bindings, module, locals, modules)?;
            }
            for stmt in &mut w.body {
                rewrite_stmt(stmt, bindings, module, locals, modules, in_function)?;
            }
            Ok(())
        }
        ast::Stmt::Delete(d) => {
            for target in &mut d.targets {
                if matches!(target, ast::Expr::Subscript(_) | ast::Expr::Attribute(_)) {
                    rewrite_expr(target, bindings, module, locals, modules)?;
                }
            }
            Ok(())
        }
        ast::Stmt::While(w) => {
            rewrite_expr(&mut w.test, bindings, module, locals, modules)?;
            for n in &mut w.body {
                rewrite_stmt(n, bindings, module, locals, modules, in_function)?;
            }
            Ok(())
        }
        ast::Stmt::Raise(r) => {
            if let Some(v) = &mut r.exc {
                rewrite_expr(v, bindings, module, locals, modules)?;
            }
            Ok(())
        }
        ast::Stmt::Try(t) => {
            let catches_missing = !bindings.contains_key("AttributeError")
                && !locals.contains("AttributeError")
                && t.handlers.iter().any(|ast::ExceptHandler::ExceptHandler(h)|
                    matches!(h.type_.as_deref(), Some(ast::Expr::Name(n)) if n.id.as_str() == "AttributeError"));
            for n in &mut t.body {
                // For an optional attribute, execute the lookup at the protected
                // assignment so the handler sees the module's actual AttributeError.
                let protected = match n {
                    ast::Stmt::Assign(a) if catches_missing => {
                        let mut receiver = a.value.as_ref();
                        if let ast::Expr::Call(call) = receiver {
                            receiver = &call.func;
                        }
                        let mut protected = None;
                        while let ast::Expr::Attribute(field) = receiver {
                            protected = optional_field_bindings(
                                &field.value,
                                field.attr.as_str(),
                                bindings,
                                locals,
                                modules,
                            );
                            if protected.is_some() {
                                break;
                            }
                            receiver = &field.value;
                        }
                        protected
                    }
                    _ => None,
                };
                rewrite_stmt(
                    n,
                    protected.as_ref().unwrap_or(bindings),
                    module,
                    locals,
                    modules,
                    in_function,
                )?;
            }
            for n in t.orelse.iter_mut().chain(&mut t.finalbody) {
                rewrite_stmt(n, bindings, module, locals, modules, in_function)?;
            }
            for ast::ExceptHandler::ExceptHandler(h) in &mut t.handlers {
                if let Some(v) = &mut h.type_ {
                    rewrite_expr(v, bindings, module, locals, modules)?;
                }
                for n in &mut h.body {
                    rewrite_stmt(n, bindings, module, locals, modules, in_function)?;
                }
            }
            Ok(())
        }
        ast::Stmt::If(i) => {
            let guarded = guarded_branch_bindings(&i.test, bindings, locals, modules);
            let fallback = feature_fallback(&i.test, bindings, locals, modules);
            rewrite_expr(&mut i.test, bindings, module, locals, modules)?;
            for stmt in &mut i.body {
                rewrite_stmt(
                    stmt,
                    guarded.as_ref().unwrap_or(bindings),
                    module,
                    locals,
                    modules,
                    in_function,
                )?;
            }
            for stmt in &mut i.orelse {
                rewrite_stmt(
                    stmt,
                    fallback.as_ref().unwrap_or(bindings),
                    module,
                    locals,
                    modules,
                    in_function,
                )?;
            }
            Ok(())
        }
        ast::Stmt::For(f) => {
            rewrite_expr(&mut f.iter, bindings, module, locals, modules)?;
            for n in f.body.iter_mut().chain(&mut f.orelse) {
                rewrite_stmt(n, bindings, module, locals, modules, in_function)?;
            }
            Ok(())
        }
        ast::Stmt::AugAssign(a) => {
            if matches!(
                a.target.as_ref(),
                ast::Expr::Subscript(_) | ast::Expr::Attribute(_)
            ) {
                rewrite_expr(&mut a.target, bindings, module, locals, modules)?;
            }
            rewrite_expr(&mut a.value, bindings, module, locals, modules)
        }
        ast::Stmt::Assert(a) => {
            rewrite_expr(&mut a.test, bindings, module, locals, modules)?;
            if let Some(v) = &mut a.msg {
                rewrite_expr(v, bindings, module, locals, modules)?;
            }
            Ok(())
        }
        ast::Stmt::Expr(e) => rewrite_expr(&mut e.value, bindings, module, locals, modules),
        ast::Stmt::Return(r) => {
            if let Some(value) = &mut r.value {
                rewrite_expr(value, bindings, module, locals, modules)?;
            }
            Ok(())
        }
        ast::Stmt::Assign(a) => {
            for t in &mut a.targets {
                if let ast::Expr::Attribute(attr) = t {
                    rewrite_expr(&mut attr.value, bindings, module, locals, modules)?
                }
                if matches!(t, ast::Expr::Subscript(_)) {
                    rewrite_expr(t, bindings, module, locals, modules)?;
                }
            }
            rewrite_expr(&mut a.value, bindings, module, locals, modules)
        }
        _ => Ok(()),
    }
}

pub fn compile(entry: &Path, resolver: &Resolver) -> Result<compiler::Module, Vec<String>> {
    let entry = fs::canonicalize(entry).map_err(|e| vec![e.to_string()])?;
    let mut linker = Linker {
        bootstrap_aliases: crate::bootstrap_aliases::target_aliases(resolver),
        opcodes: None,
        ssl_contexts: vec![],
        resolver,
        code_strings: BTreeMap::new(),
        star_exports: BTreeMap::new(),
        star_sources: BTreeMap::new(),
        reflected_reexports: BTreeSet::new(),
        child_publications: BTreeMap::new(),
        active: BTreeMap::new(),
        late_imports: BTreeSet::new(),
        nested_sources: Default::default(),
        local_from_slots: BTreeSet::new(),
        global_import_slots: BTreeSet::new(),
        declared_classes: BTreeMap::new(),
        cycle_functions: BTreeMap::new(),
        imported_cycle_functions: BTreeSet::new(),
        declared_fields: BTreeMap::new(),
        dynamic_exports: BTreeSet::new(),
        relative_import_names: BTreeSet::new(),
        late_module_aliases: BTreeSet::new(),
        cache: BTreeMap::new(),
        flat: vec![],
        origins: vec![],
        entry: entry.clone(),
    };
    // An entry file is executed as a script, not imported as its enclosing package.
    linker.active.insert("__main__".into(), Bindings::new());
    let main_exports = linker
        .module("__main__", "", &entry)
        .map_err(|e| vec![format!("source linking blocked: {e}")])?;
    linker.active.remove("__main__");
    linker.cache.insert("__main__".into(), main_exports);
    linker
        .link_nested_sources()
        .map_err(|e| vec![format!("source linking blocked: {e}")])?;
    if linker.cache.contains_key("importlib")
        && resolver.stdlib.as_ref().is_some_and(|root| {
            resolver.resolve("importlib").path == Some(root.join("importlib/__init__.py"))
        })
    {
        linker
            .link_literal_module_calls()
            .map_err(|e| vec![format!("source linking blocked: {e}")])?;
    }
    let assigned = compiler::assigned_names(&linker.flat);
    for (base, attr) in &linker.late_imports {
        let slot = symbol(base, attr);
        if !matches!(linker.cache.get(base).and_then(|b| b.get(attr)), Some(Binding::Name(n)) if n == &slot)
            || !assigned.contains(&slot)
        {
            return Err(vec![format!(
                "deferred import requires an exported data binding: {base}.{attr}"
            )]);
        }
    }
    #[derive(Default)]
    struct FrameUse(bool, bool, bool);
    impl rustpython_ast::Visitor for FrameUse {
        fn visit_comprehension(&mut self, n: ast::Comprehension) {
            self.visit_expr(n.iter);
            for condition in n.ifs {
                self.visit_expr(condition);
            }
        }
        fn visit_expr_attribute(&mut self, a: ast::ExprAttribute) {
            self.2 |= a.attr.as_str() == "__subclasses__";
            self.0 |= matches!(
                a.attr.as_str(),
                "__traceback__" | "__new__" | "__args__" | "__globals__" | "co_firstlineno"
            );
            self.generic_visit_expr_attribute(a);
        }
        fn visit_expr_name(&mut self, n: ast::ExprName) {
            self.1 |= matches!(
                n.id.as_str(),
                "@sys.call_tracing"
                    | "@sys.settrace"
                    | "@sys.gettrace"
                    | "@sys.setprofile"
                    | "@sys.getprofile"
                    | "@source-module:sys"
                    | "@sys.__dict__"
            );
            self.0 |= self.1
                || n.id.starts_with("@globals:")
                || matches!(
                    n.id.as_str(),
                    "@inspect.source_location"
                        | "@traceback.print_exception"
                        | "@traceback.format_exception"
                        | "@traceback.print_stack"
                        | "@sys.displayhook"
                        | "@sys.excepthook"
                        | "@sys.exc_info"
                        | "@sys._getframe"
                        | "@sys.__dict__"
                        | "@source-module:sys"
                );
        }
    }
    let mut frames = FrameUse::default();
    {
        for stmt in &linker.flat {
            rustpython_ast::Visitor::visit_stmt(&mut frames, stmt.clone());
            if frames.1 {
                break;
            }
        }
    }
    let mut result = compiler::lower_named(
        &linker.flat,
        &linker.origins,
        linker.cache.contains_key("tracemalloc") && linker.namespace_adapter("tracemalloc"),
        frames.0,
        linker.cache.contains_key("_weakref"),
        &linker.local_from_slots,
        &linker.global_import_slots,
    )?;
    result.uses_sqlite = matches!(linker.cache.get("sqlite3").and_then(|fields| fields.get("connect")),
        Some(Binding::Name(name)) if name == "@sqlite3.connect");
    if linker.cache.contains_key("sys") {
        result.code_strings = std::mem::take(&mut linker.code_strings);
    }
    if linker
        .cache
        .get("_tokenize")
        .and_then(|m| m.get("TokenizerIter"))
        == Some(&Binding::Name("@_tokenize.TokenizerIter".into()))
    {
        result.tokenizer_tables = Some(resolver.tokenizer_metadata().map_err(|e| vec![e])?);
    }
    result.opcode_metadata = linker.opcodes.take();
    result.bootstrap_aliases = std::mem::take(&mut linker.bootstrap_aliases);
    result.child_publications = linker.child_publications.clone();
    result.hooks = frames.1;
    result.track_subclasses = frames.2;
    if frames.2 && resolver.version.is_some() {
        result.builtin_subclasses = resolver.builtin_subclasses().map_err(|e| vec![e])?;
    }
    result.ssl_contexts = std::mem::take(&mut linker.ssl_contexts);
    result.flag_names = resolver
        .sys_flags
        .iter()
        .map(|(key, _)| key.clone())
        .collect();
    result.fcntl_commands = resolver
        .fcntl_constants
        .iter()
        .filter(|(k, _)| k.starts_with("F_"))
        .map(|(_, v)| *v)
        .collect();
    if linker.cache.contains_key("time") && resolver.version.is_some() {
        result.clock_info = resolver.clock_info().map_err(|e| vec![e])?;
    }
    if linker.cache.contains_key("_imp") {
        result.frozen_codes = resolver.frozen_code_metadata().map_err(|e| vec![e])?;
    }
    result.target_builtins = resolver.builtin_module_names().clone();
    result.recursion_limit = resolver.recursion_limit;
    result.unwrap_stops_at_class = resolver.unwrap_stops_at_class;
    result.flag_composite_aliases = resolver.flag_composite_aliases;
    result.type_flags = resolver.type_flags.clone();
    if linker.cache.contains_key("inspect") {
        result.type_members = resolver.type_members.clone();
    }
    result.io_encodings = resolver.io_encodings.clone().unwrap_or_default();
    result.namespace_positional = resolver
        .version
        .as_ref()
        .is_some_and(|v| (v.0, v.1) >= (3, 13));
    result.has_object_getstate = resolver
        .version
        .as_ref()
        .is_some_and(|v| (v.0, v.1) >= (3, 11));
    result.errno_echild = resolver.errno_constants.get("ECHILD").copied();
    result.lock_truthy_blocking = resolver
        .version
        .as_ref()
        .is_some_and(|v| (v.0, v.1) >= (3, 12));
    result.has_type_params = resolver
        .version
        .as_ref()
        .is_some_and(|v| (v.0, v.1) >= (3, 12));
    if result.trace_frames {
        result.trace_plain_instances = resolver.traces_plain_instances().map_err(|e| vec![e])?;
    }
    if linker.cache.contains_key("linecache") || linker.cache.contains_key("sys") {
        result.source_roots = resolver
            .roots
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
    }
    if linker.cache.contains_key("unicodedata") && resolver.stdlib_extension("unicodedata") {
        result.normalization = Some(resolver.normalization_tables().map_err(|e| vec![e])?);
    }
    if linker.cache.contains_key("re") && linker.namespace_adapter("re") {
        result.regex_unicode = Some(resolver.regex_unicode().map_err(|e| vec![e])?);
    }
    if linker.cache.contains_key("_string")
        || result.regex_unicode.is_some()
        || result.uses_decimal_digits && resolver.version.is_some()
    {
        result.decimal_zeroes = resolver.decimal_zeroes().map_err(|e| vec![e])?;
    }
    if linker.cache.contains_key("_codecs") {
        result.standard_encodings = resolver.standard_codec_names().map_err(|e| vec![e])?;
    }
    for origin in &linker.origins {
        result
            .source_paths
            .entry(origin.module.clone())
            .or_insert_with(|| origin.path.clone());
    }
    for (name, exports) in &linker.cache {
        if !builtin_namespace(name.as_str())
            && !exports.contains_key("__file__")
            && !(frames.0 && matches!(name.as_str(), "__main__" | "sys"))
        {
            continue;
        }
        if let Some(path) = resolver.resolve(name).path {
            result
                .source_paths
                .entry(name.clone())
                .or_insert_with(|| path.display().to_string());
        }
        for (attr, binding) in exports {
            if attr.starts_with("@lazy-global:") {
                continue;
            }
            let slot = match binding {
                _ if linker
                    .reflected_reexports
                    .contains(&(name.clone(), attr.clone()))
                    && assigned.contains(&symbol(name, attr)) =>
                {
                    symbol(name, attr)
                }
                Binding::Name(s) => s.clone(),
                Binding::Module(m)
                    if (m.as_str() == "sys" || builtin_namespace(m.as_str()))
                        || linker
                            .cache
                            .get(m)
                            .is_some_and(|b| b.contains_key("__file__")) =>
                {
                    format!("@source-module:{m}")
                }
                Binding::Module(_) => continue,
            };
            result
                .exports
                .entry(name.clone())
                .or_default()
                .insert(attr.clone(), slot);
        }
    }
    Ok(result)
}
