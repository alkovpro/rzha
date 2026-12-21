//! A restricted Python subset lowered to native Rust with explicit value helpers.
use rustpython_parser::ast::{self, Ranged};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub enum Expr {
    ContextMissing,
    Await(Box<Expr>),
    Class(String, Vec<(String, Expr)>, Box<Expr>),
    ClassLocal(String),
    Enum(String, String, Vec<(String, String)>),
    DelimiterPattern(crate::delimiter_pattern::Pattern),
    ReadStdin,
    ReadBinaryStdin,
    Argv,
    CurrentExecutable,
    GetFrame(Box<Expr>),
    SysNamespace,
    ModuleRegistry,
    PosixEnviron,
    WarnOptions,
    InputStream,
    Stream(bool),
    ReadFile(Box<Expr>),
    Regex(String, Vec<Expr>),
    LocalBind(String, Box<Expr>),
    ToFloat(Box<Expr>),
    SortByIndex(Box<Expr>, Box<Expr>, Option<String>, Box<Expr>),
    DigitSearch(String, bool, Box<Expr>),
    JsonLoads(Box<Expr>),
    JsonDumps(Box<Expr>, Vec<(String, Expr)>),
    SqliteConnect(String),
    SqliteExecute(Box<Expr>, Box<Expr>, Box<Expr>, bool),
    SqliteRows(String, bool, bool, Box<Expr>, Box<Expr>),
    RangeIterator(Vec<Expr>),
    Codec(String, Box<Expr>),
    Repr(Box<Expr>),
    Next(Box<Expr>, Option<Box<Expr>>),
    SliceArgs(Box<Expr>, Box<Expr>),
    SuperAttr(Box<Expr>, Box<Expr>, String),
    TypeName(Box<Expr>),
    Set(Vec<Expr>),
    Interpolate(Vec<(Expr, bool)>),
    BuiltinType(String),
    IterCall(String, Vec<Expr>),
    TypeOperation(String, Vec<Expr>),
    NewInstance(String, Option<String>, Vec<Expr>),
    MethodDescriptor(String, String, String, Vec<(String, String)>),
    CallValue(Box<Expr>, Vec<Expr>),
    FunctionValue(String, String),
    PackedCall(Box<Expr>, Vec<CallArgument>),
    ObjectCall(Box<Expr>, String, Vec<Expr>),
    NewException(Box<Expr>, Vec<Expr>),
    BindAppend(Box<Expr>),
    ParseInt(Box<Expr>),
    AllMap(String, Box<Expr>),
    AllEqual(Box<Expr>, Box<Expr>),
    Invoke(Box<Expr>, Box<Expr>),
    Native(String, Vec<(String, Expr)>),
    Delta(Vec<(String, Expr)>),
    List(Vec<Expr>),
    TrueDivide(Box<Expr>, Box<Expr>),
    IntegerOp(Box<Expr>, String, Box<Expr>),
    Dict(Vec<(Option<Expr>, Expr)>),
    Uuid(Box<Expr>),
    Stringify(Box<Expr>),
    Tuple(Vec<Expr>),
    Record(String, Box<Expr>),
    RecordField(Box<Expr>, String),
    UtcTimeFields(Box<Expr>),
    Len(Box<Expr>),
    Select(Box<Condition>, Box<Expr>, Box<Expr>),
    JoinStrings(String, Box<Expr>),
    Remainder(Box<Expr>, Box<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Slice(Box<Expr>, Option<Box<Expr>>, Option<Box<Expr>>),
    String(String, String),
    Bytes(Vec<u8>),
    Float(f64),
    Modf(Box<Expr>),
    IndexInt(Box<Expr>),
    Int(String),
    Signed(bool, Box<Expr>),
    Invert(Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
    Bool(bool),
    NotImplemented,
    None,
    Predicate(Box<Condition>),
    BooleanOp(bool, Vec<Expr>),
    SourceModule(String),
    LoadModule(String),
    FromChild(String),
    FromField(String),
    ModuleGlobals(String),
    SourceEntry(Box<Expr>, Box<Expr>),
    SourceStamp(Box<Expr>),
    PosixPath(String, Box<Expr>, Option<Box<Expr>>),
    TraceQuery(String, Vec<Expr>),
    AtLine([usize; 4], Box<Expr>),
    AfterWeakCall(Box<Expr>),
    BytesCodingMatch(Box<Expr>),
    DecodeBytes(Vec<Expr>),
    Extremum(bool, Vec<Expr>),
    Comprehension(Collect, Box<Expr>, Vec<Clause>),
    GeneratorExpression(Box<Expr>, Box<Clause>, Vec<String>),
    Induction(String),
    Inspect(String, Vec<Expr>),
    Free(String),
    Local(String),
    Global(String),
    Imported(String),
    Add(Box<Expr>, Box<Expr>),
    AugAdd(Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}
#[derive(Serialize)]
pub enum Collect {
    Dict(Box<Expr>),
    List,
    Set,
    Any,
    All,
}
#[derive(Serialize)]
enum ComprehensionTarget {
    Name(String),
    Unpack(Vec<ComprehensionTarget>),
}
impl ComprehensionTarget {
    fn parse(target: &ast::Expr) -> Result<Self, String> {
        let items = match target {
            ast::Expr::Name(n) => return Ok(Self::Name(n.id.to_string())),
            ast::Expr::Tuple(t) => &t.elts,
            ast::Expr::List(l) => &l.elts,
            _ => return Err(diagnostic(target, "unsupported comprehension target")),
        };
        Ok(Self::Unpack(
            items.iter().map(Self::parse).collect::<Result<_, _>>()?,
        ))
    }
    fn emit(&self, value: &str, depth: usize, code: &mut String) {
        match self {
            Self::Name(name) => code.push_str(&format!("let iter_{}={value};", ident(name))),
            Self::Unpack(children) => {
                code.push_str(&format!(
                    "let mut unpack_{depth}=({value}).unpack_in(state, {})?.into_iter();",
                    children.len()
                ));
                for child in children {
                    child.emit(&format!("unpack_{depth}.next().unwrap()"), depth + 1, code);
                }
            }
        }
    }
}
#[derive(Serialize)]
pub struct Clause {
    target: ComprehensionTarget,
    iterable: Expr,
    filters: Vec<Condition>,
}
#[derive(Serialize)]
pub enum CallArgument {
    Positional(Expr),
    Spread(Expr),
    Keyword(String, Expr),
    Mapping(Expr),
}
#[derive(Serialize)]
pub enum LoopSource {
    Value(Expr),
    Enumerate(Vec<Expr>),
    Zip(Vec<Expr>),
}
#[derive(Serialize)]
pub struct ExceptionHandler {
    kinds: Vec<String>,
    alias: Option<(String, bool)>,
    body: Vec<Stmt>,
}
impl ExceptionHandler {
    fn guard(&self, error: &str) -> String {
        if self.kinds.is_empty() {
            return "false".to_string();
        }
        self.kinds
            .iter()
            .map(|kind| {
                if kind.starts_with("@class:") {
                    format!("{error}.matches_class(state,{kind:?})?")
                } else {
                    format!("{error}.matches_kind({kind:?})")
                }
            })
            .collect::<Vec<_>>()
            .join(" || ")
    }
    fn emitted_body(&self, error: &str) -> String {
        let bind = self.alias.as_ref().map_or(String::new(), |(key, local)| {
            let store = if *local { "locals" } else { "state" };
            format!("let _cleanup={store}.catch({key:?},state.handled_error().into_value()?);")
        });
        format!(
            "let _handler=state.enter_handler(&{error});{bind}{}",
            emit_body(&self.body)
        )
    }
}
#[derive(Serialize)]
pub enum Stmt {
    Nested(Box<Function>),
    Initialize(String),
    Raise(String, Expr),
    RaiseInstance(Expr),
    Reraise,
    TryFinally(Vec<Stmt>, Vec<Stmt>),
    DeleteItem(Expr, Expr),
    ClearCell(Expr),
    WithFile(String, Expr, Vec<Stmt>),
    WithLock(Expr, Vec<Stmt>),
    Try(Vec<Stmt>, Vec<ExceptionHandler>, Vec<Stmt>),
    While(Condition, Vec<Stmt>),
    Break(Option<usize>),
    LoopElse(usize, Box<Stmt>, Vec<Stmt>),
    Continue,
    SetField(Expr, String, Expr),
    AddToField(Expr, String, Expr),
    SetClass(Expr, String, Expr),
    ForRange(String, Vec<Expr>, Vec<Stmt>, bool),
    StoreItem(Expr, Expr, Expr, bool),
    StoreSlice(Expr, Expr, Expr, Expr),
    Assert(Condition, Option<Expr>),
    ForUnpack(Vec<String>, LoopSource, Vec<Stmt>, bool),
    For(String, Expr, Vec<Stmt>, bool),
    Unpack(Vec<String>, Expr, bool),
    UnpackFields(Vec<(Expr, String)>, Expr),
    Delete(Vec<String>, bool),
    Pass,
    FrameLine(usize),
    WeakCallbacks,
    Assign(String, Expr),
    SetGlobal(String, Expr),
    Print(Expr),
    Discard(Expr),
    Return(Expr),
    Yield(Expr),
    YieldFrom(Expr),
    If(Condition, Vec<Stmt>, Vec<Stmt>),
}
#[derive(Serialize)]
pub enum Condition {
    Bool(bool),
    Truth(Expr),
    Not(Box<Condition>),
    And(Vec<Condition>),
    Or(Vec<Condition>),
    Compare(Expr, String, Expr),
    Chain(Expr, Vec<(String, Expr)>),
    SameBinding(Expr, bool),
}
#[derive(Serialize)]
pub struct Function {
    coroutine: bool,
    offset: u32,
    first_line: usize,
    captures: Vec<String>,
    name: String,
    module: String,
    qualname: String,
    doc: Option<String>,
    annotations: Vec<Option<String>>,
    return_annotation: Option<String>,
    cache_size: Option<usize>,
    params: Vec<String>,
    positional: usize,
    positional_only: usize,
    defaults: Vec<Option<Expr>>,
    varargs: bool,
    kwargs: bool,
    body: Vec<Stmt>,
}
#[derive(Default, Serialize)]
pub struct Module {
    pub property_setters: BTreeMap<String, String>,
    pub clock_info: Vec<crate::resolver::ClockInfo>,
    pub ssl_contexts: Vec<(i32, u64, u64, i32, i32)>,
    pub trace_frames: bool,
    pub execution_frames: bool,
    pub hooks: bool,
    pub code_strings: BTreeMap<String, BTreeSet<String>>,
    pub trace_plain_instances: bool,
    pub normalization: Option<crate::resolver::NormalizationTables>,
    #[serde(skip)]
    pub tokenizer_tables: Option<String>,
    #[serde(skip)]
    pub opcode_metadata: Option<crate::resolver::OpcodeMetadata>,
    pub regex_unicode: Option<crate::resolver::RegexUnicode>,
    pub source_roots: Vec<String>,
    #[serde(skip)]
    pub uses_decimal_digits: bool,
    pub uses_sqlite: bool,
    pub decimal_zeroes: Vec<u32>,
    pub has_type_params: bool,
    pub lock_truthy_blocking: bool,
    pub recursion_limit: usize,
    pub unwrap_stops_at_class: bool,
    pub flag_composite_aliases: bool,
    pub errno_echild: Option<i64>,
    pub has_object_getstate: bool,
    pub namespace_positional: bool,
    pub flag_names: Vec<String>,
    pub fcntl_commands: BTreeSet<i32>,
    pub bootstrap_aliases: crate::bootstrap_aliases::Aliases,
    pub frozen_codes: BTreeMap<String, (String, usize, u32)>,
    pub target_builtins: BTreeSet<String>,
    pub type_flags: BTreeMap<String, u64>,
    pub child_publications: BTreeMap<String, String>,
    pub track_subclasses: bool,
    pub builtin_subclasses: BTreeMap<String, Vec<String>>,
    pub type_members: BTreeMap<String, Vec<String>>,
    pub io_encodings: (String, String),
    pub standard_encodings: Vec<String>,
    pub class_locations: BTreeMap<String, (String, usize)>,
    pub source_paths: BTreeMap<String, String>,
    pub exports: BTreeMap<String, BTreeMap<String, String>>,
    functions: Vec<Function>,
    initializers: BTreeMap<String, Vec<Stmt>>,
    body: Vec<Stmt>,
}

#[derive(Default, Clone)]
struct Scope {
    module: String,
    qualname: String,
    captures: BTreeSet<String>,
    execution_frames: bool,
    weak_callbacks: bool,
    uses_decimal_digits: std::rc::Rc<std::cell::Cell<bool>>,
    line_starts: Option<std::rc::Rc<Vec<usize>>>,
    exception_classes: BTreeSet<String>,
    methods: BTreeSet<String>,
    module_callables: BTreeSet<String>,
    own_callable: Option<String>,
    local_modules: BTreeSet<String>,
    constructors: BTreeMap<String, Option<(String, usize, Vec<ast::Expr>)>>,
    method_context: Option<(String, String)>,
    flexible: BTreeSet<String>,
    locals: BTreeSet<String>,
    functions: BTreeMap<String, (usize, Vec<ast::Expr>)>,
    declared_globals: BTreeSet<String>,
    globals: BTreeSet<String>,
    induction: BTreeSet<String>,
    lexical: BTreeSet<String>,
    coroutine: bool,
    in_function: bool,
    in_loop: bool,
    break_label: Option<usize>,
    handling: bool,
}

fn condition(node: &ast::Expr, scope: &Scope) -> Result<Condition, String> {
    match node {
        ast::Expr::Constant(c) if matches!(c.value, ast::Constant::Bool(_)) => {
            if let ast::Constant::Bool(value) = c.value {
                Ok(Condition::Bool(value))
            } else {
                unreachable!()
            }
        }
        ast::Expr::UnaryOp(u) if matches!(u.op, ast::UnaryOp::Not) => {
            Ok(Condition::Not(Box::new(condition(&u.operand, scope)?)))
        }
        ast::Expr::BoolOp(b) => {
            let values = b
                .values
                .iter()
                .map(|v| condition(v, scope))
                .collect::<Result<_, _>>()?;
            Ok(if matches!(b.op, ast::BoolOp::And) {
                Condition::And(values)
            } else {
                Condition::Or(values)
            })
        }
        ast::Expr::Compare(c) if c.ops.len() > 1 => {
            let mut pairs = Vec::new();
            for (op, other) in c.ops.iter().zip(&c.comparators) {
                let op = match op {
                    ast::CmpOp::Lt => "<",
                    ast::CmpOp::LtE => "<=",
                    ast::CmpOp::Gt => ">",
                    ast::CmpOp::GtE => ">=",
                    ast::CmpOp::Eq => "==",
                    ast::CmpOp::NotEq => "!=",
                    _ => return Err(diagnostic(node, "unsupported chained comparison operator")),
                };
                pairs.push((op.into(), expression(other, scope)?));
            }
            Ok(Condition::Chain(expression(&c.left, scope)?, pairs))
        }
        ast::Expr::Compare(c) if c.ops.len() == 1 => {
            let op = match c.ops[0] {
                ast::CmpOp::In => "in",
                ast::CmpOp::NotIn => "not in",
                ast::CmpOp::Eq => "==",
                ast::CmpOp::NotEq => "!=",
                ast::CmpOp::Lt => "<",
                ast::CmpOp::LtE => "<=",
                ast::CmpOp::Gt => ">",
                ast::CmpOp::GtE => ">=",
                ast::CmpOp::Is => "is",
                ast::CmpOp::IsNot => "is not",
            };
            if matches!(op, "is" | "is not")
                && matches!((c.left.as_ref(), &c.comparators[0]),(ast::Expr::Name(a),ast::Expr::Name(b)) if a.id == b.id)
            {
                return Ok(Condition::SameBinding(
                    expression(&c.left, scope)?,
                    op == "is",
                ));
            }
            Ok(Condition::Compare(
                expression(&c.left, scope)?,
                op.into(),
                expression(&c.comparators[0], scope)?,
            ))
        }
        _ => Ok(Condition::Truth(expression(node, scope)?)),
    }
}

pub(crate) fn target_names(target: &ast::Expr, names: &mut BTreeSet<String>) {
    match target {
        ast::Expr::Name(n) => {
            names.insert(n.id.to_string());
        }
        ast::Expr::Tuple(ast::ExprTuple { elts, .. })
        | ast::Expr::List(ast::ExprList { elts, .. }) => {
            for e in elts {
                target_names(e, names);
            }
        }
        _ => {}
    }
}

// These local bindings can be conditional. The generated locals lookup raises
// UnboundLocalError if execution reaches a read before the binding is made.
pub fn conditional_locals(body: &[ast::Stmt]) -> BTreeSet<String> {
    conditional_bindings(body).0
}
pub(crate) fn conditional_bindings(body: &[ast::Stmt]) -> (BTreeSet<String>, BTreeSet<String>) {
    use rustpython_ast::Visitor;
    #[derive(Default)]
    struct Conditional(BTreeSet<String>, BTreeSet<String>);
    impl Visitor for Conditional {
        fn visit_stmt_for(&mut self, f: ast::StmtFor) {
            if !f.orelse.is_empty() {
                target_names(&f.target, &mut self.0);
                self.0.extend(assigned_names(&f.body));
                self.0.extend(assigned_names(&f.orelse));
            }
            self.generic_visit_stmt_for(f);
        }
        fn visit_expr_named_expr(&mut self, n: ast::ExprNamedExpr) {
            target_names(&n.target, &mut self.0);
            self.visit_expr(*n.value);
        }
        fn visit_stmt_assign(&mut self, a: ast::StmtAssign) {
            if matches!(&*a.value,ast::Expr::Name(n) if n.id.starts_with("@load-module:")) {
                for t in &a.targets {
                    target_names(t, &mut self.0);
                    target_names(t, &mut self.1);
                }
            }
            self.generic_visit_stmt_assign(a);
        }
        fn visit_stmt_class_def(&mut self, _: ast::StmtClassDef) {}
        fn visit_stmt_function_def(&mut self, _: ast::StmtFunctionDef) {}
        fn visit_expr_lambda(&mut self, _: ast::ExprLambda) {}
    }
    let mut visitor = Conditional::default();
    for s in body {
        visitor.visit_stmt(s.clone());
    }
    (visitor.0, visitor.1)
}
pub fn assigned_names(suite: &[ast::Stmt]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for stmt in suite {
        match stmt {
            ast::Stmt::With(w) => {
                for item in &w.items {
                    if let Some(t) = &item.optional_vars {
                        target_names(t, &mut names);
                    }
                }
                names.extend(assigned_names(&w.body));
            }
            ast::Stmt::ClassDef(c) => {
                names.insert(c.name.to_string());
            }
            ast::Stmt::ImportFrom(i) => {
                for a in &i.names {
                    names.insert(a.asname.as_ref().unwrap_or(&a.name).to_string());
                }
            }
            ast::Stmt::Assign(a) => {
                for target in &a.targets {
                    target_names(target, &mut names);
                }
            }
            ast::Stmt::AugAssign(a) => target_names(&a.target, &mut names),
            ast::Stmt::Delete(d) => {
                for t in &d.targets {
                    target_names(t, &mut names);
                }
            }
            ast::Stmt::While(w) => {
                names.extend(assigned_names(&w.body));
                names.extend(assigned_names(&w.orelse));
            }
            ast::Stmt::Try(t) => {
                names.extend(assigned_names(&t.body));
                names.extend(assigned_names(&t.orelse));
                names.extend(assigned_names(&t.finalbody));
                for ast::ExceptHandler::ExceptHandler(h) in &t.handlers {
                    names.extend(h.name.iter().map(|n| n.to_string()));
                    names.extend(assigned_names(&h.body));
                }
            }
            ast::Stmt::For(f) => {
                target_names(&f.target, &mut names);
                names.extend(assigned_names(&f.body));
                names.extend(assigned_names(&f.orelse));
            }
            ast::Stmt::If(i) => {
                names.extend(assigned_names(&i.body));
                names.extend(assigned_names(&i.orelse));
            }
            _ => (),
        }
    }
    names
}

fn returns(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::Return(_) | Stmt::Reraise | Stmt::RaiseInstance(_) | Stmt::Raise(_, _) => true,
        Stmt::Try(_, handlers, ok) => {
            handlers.iter().all(|h| h.body.last().is_some_and(returns))
                && ok.last().is_some_and(returns)
        }
        Stmt::If(_, yes, no) => yes.last().is_some_and(returns) && no.last().is_some_and(returns),
        _ => false,
    }
}
fn block(nodes: &[ast::Stmt], scope: &mut Scope, in_function: bool) -> Result<Vec<Stmt>, String> {
    let mut body = Vec::new();
    for node in nodes {
        if body.last().is_some_and(returns) {
            return Err(diagnostic(
                node,
                "statements after unconditional return are unsupported",
            ));
        }
        if scope.weak_callbacks {
            body.push(Stmt::WeakCallbacks);
        }
        if scope.execution_frames {
            if let Some(lines) = &scope.line_starts {
                body.push(Stmt::FrameLine(
                    lines.partition_point(|n| *n <= usize::from(node.range().start())),
                ));
            }
        }
        body.push(statement(node, scope, in_function)?);
    }
    Ok(body)
}

fn diagnostic(node: &impl Ranged, message: &str) -> String {
    format!("{message} at byte {}", u32::from(node.range().start()))
}
fn supported_annotation(expr: Option<&ast::Expr>) -> bool {
    expr.is_none()
        || matches!(expr, Some(ast::Expr::Name(name)) if matches!(name.id.as_str(), "str" | "bool" | "int"))
        || matches!(expr, Some(ast::Expr::Constant(v)) if matches!(v.value, ast::Constant::None))
}
pub fn native_method(name: &str) -> bool {
    matches!(
        name,
        "add"
            | "read"
            | "readline"
            | "tell"
            | "getvalue"
            | "truncate"
            | "fileno"
            | "seek"
            | "readable"
            | "writable"
            | "seekable"
            | "set"
            | "reset"
            | "run"
            | "send"
            | "close"
            | "write"
            | "flush"
            | "isatty"
            | "encode"
            | "decode"
            | "discard"
            | "items"
            | "keys"
            | "values"
            | "pop"
            | "setdefault"
            | "update"
            | "copy"
            | "clear"
            | "get"
            | "register"
            | "modify"
            | "unregister"
            | "poll"
            | "appendleft"
            | "extendleft"
            | "popleft"
            | "rotate"
            | "reverse"
            | "extend"
            | "capitalize"
            | "casefold"
            | "center"
            | "count"
            | "endswith"
            | "format"
            | "remove"
            | "move_to_end"
            | "popitem"
            | "insert"
            | "match"
            | "search"
            | "fullmatch"
            | "groups"
            | "group"
            | "start"
            | "end"
            | "findall"
            | "finditer"
            | "span"
            | "find"
            | "index"
            | "isascii"
            | "isdecimal"
            | "isdigit"
            | "isidentifier"
            | "isprintable"
            | "isspace"
            | "isupper"
            | "join"
            | "ljust"
            | "lower"
            | "lstrip"
            | "partition"
            | "replace"
            | "rfind"
            | "rindex"
            | "rjust"
            | "rpartition"
            | "rsplit"
            | "rstrip"
            | "split"
            | "expandtabs"
            | "splitlines"
            | "startswith"
            | "strip"
            | "title"
            | "upper"
            | "utcoffset"
            | "tzname"
            | "dst"
            | "weekday"
            | "isoweekday"
            | "toordinal"
            | "timetuple"
            | "utctimetuple"
            | "isoformat"
            | "date"
            | "time"
            | "timetz"
            | "timestamp"
            | "total_seconds"
    )
}

pub fn supported_method_name(name: &str) -> bool {
    !name.starts_with("__")
        || !name.ends_with("__")
        || matches!(
            name,
            "__init__"
                | "__truediv__"
                | "__rtruediv__"
                | "__add__"
                | "__radd__"
                | "__call__"
                | "__lt__"
                | "__le__"
                | "__gt__"
                | "__ge__"
                | "__eq__"
                | "__ne__"
                | "__ceil__"
                | "__getattr__"
                | "__dir__"
                | "__enter__"
                | "__exit__"
                | "__missing__"
                | "__setattr__"
                | "__get__"
                | "__set__"
                | "__delete__"
                | "__setstate__"
                | "__getstate__"
                | "__prepare__"
                | "__isub__"
                | "__iand__"
                | "__ixor__"
                | "__mro_entries__"
                | "__fspath__"
                | "__index__"
                | "__int__"
                | "__abs__"
                | "__repr__"
                | "__str__"
                | "__getitem__"
                | "__iter__"
                | "__next__"
                | "__await__"
                | "__delitem__"
                | "__setitem__"
                | "__len__"
                | "__contains__"
        )
}
fn method_kind(f: &ast::StmtFunctionDef) -> Option<&'static str> {
    if !supported_method_name(f.name.as_str()) {
        return None;
    }
    if f.name.as_str() == "__init__" && !f.decorator_list.is_empty() {
        return None;
    }
    match f.decorator_list.as_slice() {
        [] => Some("function"),
        [ast::Expr::Name(n)] => match n.id.as_str() {
            "@coroutine-body" => Some("function"),
            "@decorator:property" => Some("property"),
            "@decorator:property_setter" => Some("property_setter"),
            "@decorator:staticmethod" => Some("staticmethod"),
            "@decorator:classmethod" => Some("classmethod"),
            _ => None,
        },
        _ => None,
    }
}
fn method_slot(class: &str, method: &str) -> String {
    format!("@method:{class}:{method}")
}
fn has_flexible_parameters(f: &ast::StmtFunctionDef) -> bool {
    !f.decorator_list.is_empty()
        || f.args.vararg.is_some()
        || f.args.kwarg.is_some()
        || !f.args.kwonlyargs.is_empty()
}

fn packed_call(c: &ast::ExprCall, scope: &Scope) -> Result<Expr, String> {
    let mut args = Vec::new();
    for arg in &c.args {
        args.push(match arg {
            ast::Expr::Starred(s) => CallArgument::Spread(expression(&s.value, scope)?),
            _ => CallArgument::Positional(expression(arg, scope)?),
        });
    }
    for kw in &c.keywords {
        let value = expression(&kw.value, scope)?;
        args.push(match &kw.arg {
            Some(key) => CallArgument::Keyword(key.to_string(), value),
            None => CallArgument::Mapping(value),
        });
    }
    Ok(Expr::PackedCall(
        Box::new(expression(&c.func, scope)?),
        args,
    ))
}
fn comprehension(
    kind: Collect,
    element: &ast::Expr,
    generators: &[ast::Comprehension],
    scope: &Scope,
) -> Result<Expr, String> {
    let (inner, clauses) = comprehension_scope(element, generators, scope)?;
    Ok(Expr::Comprehension(
        kind,
        Box::new(expression(element, &inner)?),
        clauses,
    ))
}
fn comprehension_scope(
    element: &ast::Expr,
    generators: &[ast::Comprehension],
    scope: &Scope,
) -> Result<(Scope, Vec<Clause>), String> {
    let mut inner = scope.clone();
    let mut clauses = Vec::new();
    for clause in generators {
        let target = ComprehensionTarget::parse(&clause.target)?;
        if clause.is_async {
            return Err(diagnostic(element, "async comprehension is unsupported"));
        }
        let iterable = match &clause.iter {
            ast::Expr::Call(c)
                if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.range")
                    && (1..=3).contains(&c.args.len())
                    && c.keywords.is_empty() =>
            {
                Expr::RangeIterator(
                    c.args
                        .iter()
                        .map(|arg| expression(arg, &inner))
                        .collect::<Result<_, _>>()?,
                )
            }
            v => expression(v, &inner)?,
        };
        let mut names = BTreeSet::new();
        target_names(&clause.target, &mut names);
        for name in names {
            inner.induction.insert(name.clone());
            inner.lexical.insert(name.clone());
            inner.functions.remove(&name);
            inner.flexible.remove(&name);
            inner.constructors.remove(&name);
        }
        let filters = clause
            .ifs
            .iter()
            .map(|v| condition(v, &inner))
            .collect::<Result<_, _>>()?;
        clauses.push(Clause {
            target,
            iterable,
            filters,
        });
    }
    Ok((inner, clauses))
}

fn expression(node: &ast::Expr, scope: &Scope) -> Result<Expr, String> {
    if let ast::Expr::Name(name) = node {
        if scope.declared_globals.contains(name.id.as_str()) {
            return Ok(Expr::Global(crate::linker::symbol(
                &scope.module,
                name.id.as_str(),
            )));
        }
    }
    if matches!(node, ast::Expr::Call(c) if matches!(c.func.as_ref(), ast::Expr::Attribute(a) if a.attr.as_str() == "isdecimal"))
    {
        scope.uses_decimal_digits.set(true);
    }
    let value = lower_expression(node, scope)?;
    if matches!(node, ast::Expr::Call(_)) {
        let value = if scope.weak_callbacks {
            Expr::AfterWeakCall(Box::new(value))
        } else {
            value
        };
        if let Some(starts) = &scope.line_starts {
            let offset = usize::from(node.range().start());
            let end = usize::from(node.range().end());
            let line = starts.partition_point(|i| *i <= offset);
            let end_line = starts.partition_point(|i| *i <= end);
            return Ok(Expr::AtLine(
                [
                    line,
                    end_line,
                    offset - starts[line - 1],
                    end - starts[end_line - 1],
                ],
                Box::new(value),
            ));
        }
        return Ok(value);
    }
    Ok(value)
}
fn sqlite_method<'a>(call: &'a ast::ExprCall, method: &str, argc: usize) -> Option<&'a ast::Expr> {
    let ast::Expr::Attribute(attr) = call.func.as_ref() else {
        return None;
    };
    (attr.attr.as_str() == method && call.args.len() == argc && call.keywords.is_empty())
        .then_some(attr.value.as_ref())
}

fn sqlite_execution(node: &ast::Expr) -> Option<(&ast::ExprCall, &ast::ExprCall, bool, bool)> {
    let (cursor, rowcount) = match node {
        ast::Expr::Call(fetch) => (sqlite_method(fetch, "fetchall", 0)?, false),
        ast::Expr::Attribute(attr) if attr.attr.as_str() == "rowcount" => {
            (attr.value.as_ref(), true)
        }
        _ => return None,
    };
    let ast::Expr::Call(execute) = cursor else {
        return None;
    };
    if rowcount
        && !matches!(&execute.args.first(), Some(ast::Expr::Constant(c)) if matches!(&c.value, ast::Constant::Str(sql) if sql.starts_with("UPDATE ") || sql.starts_with("DELETE ")))
    {
        return None;
    }
    let source = sqlite_method(execute, "execute", 2)?;
    let (source, writable) = if let ast::Expr::Attribute(cursor) = source {
        if cursor.attr.as_str() != "connection" {
            return None;
        }
        let ast::Expr::Call(setup) = cursor.value.as_ref() else {
            return None;
        };
        let connection = sqlite_method(setup, "execute", 1)?;
        if !matches!(&setup.args[0], ast::Expr::Constant(c) if matches!(&c.value, ast::Constant::Str(sql) if sql == "PRAGMA foreign_keys = ON"))
        {
            return None;
        }
        (connection, true)
    } else {
        (source, false)
    };
    let ast::Expr::Call(connect) = source else {
        return None;
    };
    matches!(connect.func.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "@sqlite3.connect")
        .then_some((connect, execute, writable, rowcount))
}

fn lower_expression(node: &ast::Expr, scope: &Scope) -> Result<Expr, String> {
    // The unbound Connection.execute() spelling identifies SQLite without
    // changing how execute() on an application class is dispatched.
    let cursor = match node {
        ast::Expr::Call(c) => sqlite_method(c, "fetchall", 0).map(|v| (v, false)),
        ast::Expr::Attribute(a) if a.attr.as_str() == "rowcount" => Some((a.value.as_ref(), true)),
        _ => None,
    };
    if let Some((ast::Expr::Call(call), count)) = cursor {
        if matches!(sqlite_method(call, "execute", 3), Some(ast::Expr::Name(n)) if n.id.as_str() == "@sqlite3.Connection")
        {
            return Ok(Expr::SqliteExecute(
                Box::new(expression(&call.args[0], scope)?),
                Box::new(expression(&call.args[1], scope)?),
                Box::new(expression(&call.args[2], scope)?),
                count,
            ));
        }
    }
    if let ast::Expr::Call(connect) = node {
        if matches!(connect.func.as_ref(), ast::Expr::Name(n) if n.id.as_str()=="@sqlite3.connect")
            && connect.args.len() == 1
            && connect.keywords.len() == 2 && connect.keywords.iter().any(|k| {
            k.arg.as_ref().is_some_and(|a| a.as_str() == "uri")
                && matches!(&k.value,ast::Expr::Constant(c) if c.value == ast::Constant::Bool(true))
        }) && connect.keywords.iter().any(|k| {
            k.arg
                .as_ref()
                .is_some_and(|a| a.as_str() == "isolation_level")
                && matches!(&k.value,ast::Expr::Constant(c) if c.value == ast::Constant::None)
        }) {
            if let ast::Expr::Constant(c) = &connect.args[0] {
                if let ast::Constant::Str(uri) = &c.value {
                    if (uri.starts_with("file:") || uri.starts_with("postgresql:?"))
                        && (uri.ends_with("?mode=rw") || uri.ends_with("?mode=ro"))
                    {
                        return Ok(Expr::SqliteConnect(uri.clone()));
                    }
                }
            }
        }
    }
    if let Some((connect, execute, writable, rowcount)) = sqlite_execution(node) {
        let [ast::Expr::Constant(path)] = connect.args.as_slice() else {
            return Err(diagnostic(node, "SQLite query requires a literal file URI"));
        };
        let ast::Constant::Str(uri) = &path.value else {
            return Err(diagnostic(node, "SQLite query requires a string URI"));
        };
        let uri_kw = connect.keywords.iter().any(|k| {
            k.arg.as_ref().is_some_and(|a| a.as_str() == "uri")
                && matches!(&k.value,ast::Expr::Constant(c) if c.value == ast::Constant::Bool(true))
        });
        let autocommit = connect.keywords.iter().any(|k| {
            k.arg
                .as_ref()
                .is_some_and(|a| a.as_str() == "isolation_level")
                && matches!(&k.value,ast::Expr::Constant(c) if c.value == ast::Constant::None)
        });
        if !uri.starts_with("file:")
            || !uri_kw
            || !(if writable {
                uri.ends_with("?mode=rw") && autocommit && connect.keywords.len() == 2
            } else {
                uri.ends_with("?mode=ro") && connect.keywords.len() == 1
            })
        {
            return Err(diagnostic(
                node,
                "SQLite requires an explicit file URI and supported connection options",
            ));
        }
        return Ok(Expr::SqliteRows(
            uri.clone(),
            writable,
            rowcount,
            Box::new(expression(&execute.args[0], scope)?),
            Box::new(expression(&execute.args[1], scope)?),
        ));
    }
    match node {
        ast::Expr::Name(n) if n.id.as_str() == "@contextvars.MISSING" => Ok(Expr::ContextMissing),
        ast::Expr::Name(n) if n.id.as_str() == "@contextvars.copy_context" => {
            Ok(Expr::FunctionValue(n.id.to_string(), "copy_context".into()))
        }
        ast::Expr::Name(n) if n.id.as_str().starts_with("@contextvars.") => {
            Ok(Expr::BuiltinType(format!("_{}", &n.id.as_str()[1..])))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str().starts_with("@contextvars.")) => {
            packed_call(c, scope)
        }
        ast::Expr::Await(a) if scope.coroutine => {
            Ok(Expr::Await(Box::new(expression(&a.value, scope)?)))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Attribute(a) if a.attr.as_str()=="append" && matches!(a.value.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.list")) => {
            packed_call(c, scope)
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Attribute(a) if matches!(a.attr.as_str(),"__add__"|"__subclasses__"|"__aiter__"|"__anext__"|"__init__"|"__repr__"|"__getattribute__"|"__setattr__"|"__set__"|"__get__"|"__str__"|"fromkeys"|"fromhex"|"from_bytes"|"bit_length"|"to_bytes"|"maketrans") || (matches!(a.attr.as_str(),"join"|"lower"|"capitalize"|"strip"|"lstrip"|"rstrip") && matches!(a.value.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="str" && !scope.lexical.contains("str")))) => {
            packed_call(c, scope)
        }

        ast::Expr::Name(n)
            if scope.captures.contains(n.id.as_str())
                && !scope.induction.contains(n.id.as_str()) =>
        {
            Ok(Expr::Free(n.id.to_string()))
        }
        ast::Expr::NamedExpr(n) if scope.in_function => {
            let target = writable(&n.target, scope)?;
            Ok(Expr::LocalBind(
                target,
                Box::new(expression(&n.value, scope)?),
            ))
        }
        ast::Expr::Call(c)
            if matches!(&*c.func,ast::Expr::Name(n) if n.id.as_str()=="@builtin.float")
                && c.args.len() == 1
                && c.keywords.is_empty() =>
        {
            scope.uses_decimal_digits.set(true);
            Ok(Expr::ToFloat(Box::new(expression(&c.args[0], scope)?)))
        }
        ast::Expr::Call(c)
            if matches!(&*c.func,ast::Expr::Attribute(a) if a.attr.as_str()=="sort")
                && c.args.is_empty()
                && c.keywords
                    .iter()
                    .any(|kw| matches!(&kw.value, ast::Expr::Lambda(_))) =>
        {
            let ast::Expr::Attribute(a) = &*c.func else {
                unreachable!()
            };
            let mut key = None;
            let mut reverse = None;
            for kw in &c.keywords {
                match (kw.arg.as_ref().map(|s| s.as_str()), &kw.value) {
                    (Some("key"), ast::Expr::Lambda(l)) if key.is_none() => {
                        let (body, field) = match &*l.body {
                            ast::Expr::Attribute(a) => (a.value.as_ref(), Some(a.attr.to_string())),
                            body => (body, None),
                        };
                        let ast::Expr::Subscript(sub) = body else {
                            return Err(diagnostic(l, "sort key must index its argument"));
                        };
                        if !matches!(l.args.args.as_slice(),[p] if p.default.is_none() && matches!(&*sub.value,ast::Expr::Name(n) if n.id==p.def.arg))
                            || !l.args.kwonlyargs.is_empty()
                            || !l.args.posonlyargs.is_empty()
                            || l.args.kwarg.is_some()
                            || l.args.vararg.is_some()
                            || !matches!(&*sub.slice, ast::Expr::Constant(_))
                        {
                            return Err(diagnostic(
                                l,
                                "sort key requires a single parameter and constant index",
                            ));
                        }
                        key = Some((expression(&sub.slice, scope)?, field));
                    }
                    (Some("reverse"), v) if reverse.is_none() => {
                        reverse = Some(expression(v, scope)?)
                    }
                    _ => return Err(diagnostic(c, "unsupported sort keyword")),
                }
            }
            let (key, field) = key.ok_or("missing sort key")?;
            Ok(Expr::SortByIndex(
                Box::new(expression(&a.value, scope)?),
                Box::new(key),
                field,
                Box::new(reverse.unwrap_or(Expr::Bool(false))),
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(), ast::Expr::Attribute(a) if a.attr.as_str()=="sort") => {
            packed_call(c, scope)
        }
        ast::Expr::Call(c) if matches!(&*c.func,ast::Expr::Name(n) if n.id.starts_with("@regex.")) =>
        {
            let ast::Expr::Name(n) = &*c.func else {
                unreachable!()
            };
            Ok(Expr::Regex(
                n.id.as_str()[7..].into(),
                c.args
                    .iter()
                    .map(|a| expression(a, scope))
                    .collect::<Result<_, _>>()?,
            ))
        }
        ast::Expr::Call(c) if matches!(&*c.func,ast::Expr::Name(n) if n.id.starts_with("@trace.")) =>
        {
            let ast::Expr::Name(n) = &*c.func else {
                unreachable!()
            };
            Ok(Expr::TraceQuery(
                n.id.as_str()[7..].into(),
                c.args
                    .iter()
                    .map(|v| expression(v, scope))
                    .collect::<Result<_, _>>()?,
            ))
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@native:posix.__name__" | "@native:_locale.__name__"
            ) =>
        {
            let name =
                n.id.as_str()
                    .strip_prefix("@native:")
                    .unwrap()
                    .trim_end_matches(".__name__");
            Ok(Expr::String(scope.module.clone(), name.into()))
        }
        ast::Expr::Name(n) if n.id.as_str().starts_with("@native-bool:") => {
            Ok(Expr::Bool(n.id.as_str() == "@native-bool:true"))
        }
        ast::Expr::Name(n) if n.id.as_str().starts_with("@native-int:") => {
            Ok(Expr::Int(n.id.as_str()["@native-int:".len()..].into()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.starts_with("@posixpath.")) =>
        {
            let ast::Expr::Name(n) = c.func.as_ref() else {
                unreachable!()
            };
            let op = &n.id.as_str()["@posixpath.".len()..];
            if !c.keywords.is_empty()
                || c.args.len()
                    != if matches!(op, "join" | "realpath" | "relpath") {
                        2
                    } else {
                        1
                    }
            {
                return Err(diagnostic(node, "invalid native path call"));
            }
            Ok(Expr::PosixPath(
                op.into(),
                Box::new(expression(&c.args[0], scope)?),
                c.args
                    .get(1)
                    .map(|x| expression(x, scope).map(Box::new))
                    .transpose()?,
            ))
        }
        ast::Expr::Name(n) if n.id.starts_with("@from-field:") => Ok(Expr::FromField(
            n.id.as_str()["@from-field:".len()..].into(),
        )),
        ast::Expr::Name(n) if n.id.starts_with("@globals:") => Ok(Expr::ModuleGlobals(
            n.id.as_str()["@globals:".len()..].into(),
        )),
        ast::Expr::Name(n) if n.id.as_str().starts_with("@from-child:") => Ok(Expr::FromChild(
            n.id.as_str()["@from-child:".len()..].into(),
        )),
        ast::Expr::Name(n) if n.id.as_str().starts_with("@load-module:") => Ok(Expr::LoadModule(
            n.id.as_str()["@load-module:".len()..].into(),
        )),
        ast::Expr::Call(c)
            if matches!(&*c.func,ast::Expr::Name(n) if n.id.as_str()=="@source.entry")
                && c.args.len() == 2
                && c.keywords.is_empty() =>
        {
            Ok(Expr::SourceEntry(
                Box::new(expression(&c.args[0], scope)?),
                Box::new(expression(&c.args[1], scope)?),
            ))
        }
        ast::Expr::Call(c)
            if matches!(&*c.func,ast::Expr::Name(n) if n.id.as_str()=="@source.stamp")
                && c.args.len() == 1
                && c.keywords.is_empty() =>
        {
            Ok(Expr::SourceStamp(Box::new(expression(&c.args[0], scope)?)))
        }
        ast::Expr::Name(n) if scope.induction.contains(n.id.as_str()) => {
            Ok(Expr::Induction(n.id.to_string()))
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@functools.partial" | "@functools.partialmethod"
            ) =>
        {
            Ok(Expr::BuiltinType(n.id.as_str()[1..].into()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@functools.partial"|"@functools.partialmethod")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if matches!(n.id.as_str(), "@builtin.bytes" | "@builtin.bytearray") => {
            Ok(Expr::BuiltinType(n.id.as_str()[9..].into()))
        }
        ast::Expr::Call(c)
            if matches!(&*c.func, ast::Expr::Name(n) if n.id.as_str()=="str")
                && (2..=3).contains(&c.args.len())
                && c.keywords.is_empty() =>
        {
            Ok(Expr::DecodeBytes(
                c.args
                    .iter()
                    .map(|arg| expression(arg, scope))
                    .collect::<Result<_, _>>()?,
            ))
        }
        ast::Expr::Call(c)
            if matches!(&*c.func, ast::Expr::Name(n) if matches!(n.id.as_str(),"@builtin.max"|"@builtin.min"))
                && !c.args.is_empty()
                && c.keywords.is_empty() =>
        {
            Ok(Expr::Extremum(
                matches!(&*c.func, ast::Expr::Name(n) if n.id.as_str()=="@builtin.min"),
                c.args
                    .iter()
                    .map(|arg| expression(arg, scope))
                    .collect::<Result<_, _>>()?,
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@re.search") =>
        {
            if let ([ast::Expr::Constant(pattern), text], []) =
                (c.args.as_slice(), c.keywords.as_slice())
            {
                if matches!(&pattern.value,ast::Constant::Bytes(pattern) if pattern == br"coding[:=]\s*([-\w.]+)")
                {
                    return Ok(Expr::BytesCodingMatch(Box::new(expression(text, scope)?)));
                }
                if let ast::Constant::Str(pattern) = &pattern.value {
                    if let Some(front) = pattern.strip_suffix(r"(\d+)") {
                        let prefix = front.strip_suffix(r"\s*");
                        let literal = prefix.unwrap_or(front);
                        if !literal.contains([
                            '\\', '.', '^', '$', '*', '+', '?', '{', '}', '[', ']', '|', '(', ')',
                        ]) {
                            return Ok(Expr::DigitSearch(
                                literal.to_owned(),
                                prefix.is_some(),
                                Box::new(expression(text, scope)?),
                            ));
                        }
                    }
                }
            }
            Err(diagnostic(
                node,
                "re.search requires a literal prefix and decimal capture",
            ))
        }
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@json.loads")
                && c.args.len() == 1
                && c.keywords.is_empty() =>
        {
            Ok(Expr::JsonLoads(Box::new(expression(&c.args[0], scope)?)))
        }
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@json.dumps")
                && c.args.len() == 1 =>
        {
            let mut options = Vec::new();
            for kw in &c.keywords {
                let Some(name) = &kw.arg else {
                    return Err(diagnostic(node, "JSON keyword unpacking is unsupported"));
                };
                if !matches!(
                    name.as_str(),
                    "ensure_ascii"
                        | "sort_keys"
                        | "allow_nan"
                        | "separators"
                        | "indent"
                        | "skipkeys"
                        | "default"
                ) {
                    return Err(diagnostic(node, "unsupported JSON encoder option"));
                }
                options.push((name.to_string(), expression(&kw.value, scope)?));
            }
            Ok(Expr::JsonDumps(
                Box::new(expression(&c.args[0], scope)?),
                options,
            ))
        }
        ast::Expr::Name(n) if matches!(n.id.as_str(), "@sys.stdout" | "@sys.stderr") => {
            Ok(Expr::Stream(n.id.as_str() == "@sys.stderr"))
        }
        ast::Expr::Call(c)
            if c.args.is_empty()
                && c.keywords.is_empty()
                && matches!(c.func.as_ref(),ast::Expr::Attribute(a) if a.attr.as_str()=="read" && matches!(a.value.as_ref(),ast::Expr::Call(open) if matches!(open.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.open") && open.keywords.is_empty() && matches!(open.args.as_slice(),[_,ast::Expr::Constant(mode)] if matches!(&mode.value,ast::Constant::Str(mode) if mode=="rb")))) =>
        {
            let ast::Expr::Attribute(a) = c.func.as_ref() else {
                unreachable!()
            };
            let ast::Expr::Call(open) = a.value.as_ref() else {
                unreachable!()
            };
            Ok(Expr::ReadFile(Box::new(expression(&open.args[0], scope)?)))
        }
        ast::Expr::Call(c)
            if matches!(&*c.func,ast::Expr::Name(n) if n.id.as_str()=="@sys._getframe")
                && c.keywords.is_empty()
                && c.args.len() <= 1 =>
        {
            Ok(Expr::GetFrame(Box::new(
                c.args
                    .first()
                    .map(|a| expression(a, scope))
                    .transpose()?
                    .unwrap_or_else(|| Expr::Int("0".into())),
            )))
        }
        ast::Expr::Name(n) if n.id.as_str() == "@types.SimpleNamespace" => {
            Ok(Expr::BuiltinType("types.SimpleNamespace".into()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@types.SimpleNamespace") => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@itertools.accumulate"
                    | "@itertools.filterfalse"
                    | "@itertools.count"
                    | "@itertools.islice"
                    | "@itertools.zip_longest"
                    | "@_tokenize.TokenizerIter"
                    | "@itertools.permutations"
                    | "@itertools.product"
            ) =>
        {
            Ok(Expr::BuiltinType(n.id.as_str()[1..].into()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(), ast::Expr::Name(n) if matches!(n.id.as_str(),"@itertools.accumulate" | "@itertools.filterfalse"|"@itertools.count"|"@itertools.islice"|"@itertools.zip_longest" | "@_tokenize.TokenizerIter" | "@itertools.permutations" | "@itertools.product")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n)
            if n.id.as_str().starts_with("@math.")
                || n.id.as_str().starts_with("@traceback.")
                || matches!(
                    n.id.as_str(),
                    "@inspect.isframe"
                        | "@inspect.ismodule"
                        | "@inspect.source_location"
                        | "@inspect.isfunction"
                        | "@inspect.getattr_static"
                        | "@inspect.unwrap"
                        | "@inspect.isawaitable"
                        | "@inspect.isasyncgenfunction"
                        | "@inspect.iscoroutinefunction"
                        | "@inspect.iscoroutine"
                        | "@inspect.markcoroutinefunction"
                )
                || matches!(
                    n.id.as_str(),
                    "@io.bytesio_op"
                        | "@functools.lru_cache"
                        | "@unicodedata.normalize"
                        | "@importlib.cache_path"
                        | "@importlib.load_linked"
                        | "@zlib.checksum"
                        | "@builtin.sum"
                        | "@array.operation"
                        | "@struct.operation"
                        | "@spawn.fork_exec"
                        | "@blake.operation"
                        | "@mmap.operation"
                        | "@shm.operation"
                        | "@mp.semlock"
                        | "@mp.sem_unlink"
                        | "@random.operation"
                        | "@bz2.operation"
                        | "@lzma.operation"
                )
                || n.id.as_str() == "@opcode.stack_effect"
                || n.id.as_str().starts_with("@singledispatch.")
                || n.id.as_str().starts_with("@marshal.")
                || n.id.as_str().starts_with("@imp.")
                || n.id.as_str().starts_with("@implock.")
                || n.id.as_str().starts_with("@readline.")
                || n.id.as_str().starts_with("@hash.")
                || n.id.as_str().starts_with("@binascii.")
                || n.id.as_str().starts_with("@_ssl.")
                || n.id.as_str().starts_with("@asyncio.")
                || n.id.as_str().starts_with("@_socket.")
                || n.id.as_str().starts_with("@_string.")
                || n.id.as_str().starts_with("@select.")
                || matches!(
                    n.id.as_str(),
                    "@math.ceil"
                        | "@grp.getgrnam"
                        | "@pwd.getpwnam"
                        | "@pwd.getpwuid"
                        | "@fcntl.fcntl"
                ) =>
        {
            Ok(Expr::FunctionValue(
                n.id.to_string(),
                n.id.as_str().rsplit('.').next().unwrap().into(),
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str().starts_with("@math.") || n.id.as_str().starts_with("@traceback.") || matches!(n.id.as_str(), "@io.bytesio_op" | "@functools.lru_cache" | "@unicodedata.normalize" | "@importlib.cache_path" | "@importlib.load_linked" | "@zlib.checksum" | "@builtin.sum" | "@array.operation" | "@struct.operation" | "@spawn.fork_exec" | "@blake.operation" | "@mmap.operation" | "@shm.operation" | "@mp.semlock" | "@mp.sem_unlink" | "@random.operation" | "@bz2.operation" | "@lzma.operation") || n.id.as_str() == "@opcode.stack_effect" || n.id.as_str().starts_with("@singledispatch.") || n.id.as_str().starts_with("@marshal.") || n.id.as_str().starts_with("@imp.") || n.id.as_str().starts_with("@implock.") || n.id.as_str().starts_with("@readline.") || n.id.as_str().starts_with("@hash.") || n.id.as_str().starts_with("@binascii.") || n.id.as_str().starts_with("@_ssl.") || n.id.as_str().starts_with("@asyncio.") || n.id.as_str().starts_with("@_socket.") || n.id.as_str().starts_with("@_string.") || n.id.as_str().starts_with("@select.") || matches!(n.id.as_str(),"@math.ceil"|"@grp.getgrnam"|"@pwd.getpwnam"|"@pwd.getpwuid"|"@fcntl.fcntl")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if matches!(n.id.as_str(), "@regex.Pattern" | "@regex.Match") => {
            Ok(Expr::BuiltinType(format!("re.{}", &n.id.as_str()[7..])))
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@collections.deque" | "@collections.defaultdict" | "@collections.OrderedDict"
            ) =>
        {
            Ok(Expr::BuiltinType(n.id.as_str()[1..].into()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@collections.deque"|"@collections.defaultdict"|"@collections.OrderedDict")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.starts_with("@weaktype.") => Ok(Expr::BuiltinType(format!(
            "weakref.{}",
            &n.id.as_str()["@weaktype.".len()..]
        ))),
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@operator.itemgetter" | "@operator.attrgetter"
            ) =>
        {
            Ok(Expr::BuiltinType(n.id.as_str()[1..].into()))
        }
        ast::Expr::Name(n)
            if n.id.starts_with("@operator.") && n.id.as_str() != "@operator.index" =>
        {
            Ok(Expr::FunctionValue(
                n.id.to_string(),
                n.id.as_str()[10..].into(),
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.starts_with("@operator.") && n.id.as_str() != "@operator.index") => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n)
            if matches!(n.id.as_str(), "@functools.reduce" | "@functools.cmp_to_key") =>
        {
            Ok(Expr::FunctionValue(
                n.id.to_string(),
                n.id.rsplit('.').next().unwrap().into(),
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@functools.reduce"|"@functools.cmp_to_key")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.as_str() == "@builtin.abs" || n.id.starts_with("@posix.") => Ok(
            Expr::FunctionValue(n.id.to_string(), n.id.rsplit('.').next().unwrap().into()),
        ),
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.abs" || n.id.starts_with("@posix.")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@time.strptime"
                    | "@time.ctime"
                    | "@time.mktime"
                    | "@time.get_clock_info"
                    | "@time.tzset"
                    | "@time.sleep"
                    | "@time.monotonic"
                    | "@time.perf_counter"
                    | "@time.perf_counter_ns"
                    | "@time.monotonic_ns"
            ) =>
        {
            if n.id.as_str() == "@time.strptime" {
                scope.uses_decimal_digits.set(true);
            }
            Ok(Expr::FunctionValue(
                n.id.to_string(),
                n.id.rsplit('.').next().unwrap().into(),
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@time.strptime"|"@time.ctime"|"@time.mktime"|"@time.get_clock_info"|"@time.tzset"|"@time.sleep"|"@time.monotonic"|"@time.perf_counter"|"@time.perf_counter_ns"|"@time.monotonic_ns")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.starts_with("@gc.") => Ok(Expr::FunctionValue(
            n.id.to_string(),
            n.id.as_str()[4..].into(),
        )),
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.starts_with("@gc.")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.starts_with("@atexit.") => Ok(Expr::FunctionValue(
            n.id.to_string(),
            n.id.as_str()["@atexit.".len()..].into(),
        )),
        ast::Expr::Call(c) if matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.starts_with("@atexit.")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.starts_with("@weakref.") => Ok(Expr::FunctionValue(
            n.id.to_string(),
            n.id.as_str()["@weakref.".len()..].into(),
        )),
        ast::Expr::Call(c) if matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.starts_with("@weaktype.") || n.id.starts_with("@weakref.")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.as_str() == "print" => {
            Ok(Expr::FunctionValue("@builtin.print".into(), "print".into()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="print") => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.as_str() == "@builtin.open" => {
            Ok(Expr::FunctionValue("@io.open".into(), "open".into()))
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@io.StringIO" | "@io.TextIOWrapper" | "@io.FileIO"
            ) =>
        {
            Ok(Expr::BuiltinType(format!("_io.{}", &n.id.as_str()[4..])))
        }
        ast::Expr::Name(n) if n.id.starts_with("@io.") => Ok(Expr::FunctionValue(
            n.id.to_string(),
            n.id.as_str()[4..].into(),
        )),
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.starts_with("@io.") || n.id.as_str()=="@builtin.open") => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.as_str() == "@thread.LockType" => {
            Ok(Expr::BuiltinType("_thread.lock".into()))
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@thread.allocate_lock"
                    | "@thread.stack_size"
                    | "@thread.get_ident"
                    | "@thread.get_native_id"
            ) =>
        {
            Ok(Expr::FunctionValue(
                n.id.to_string(),
                n.id.as_str()[8..].into(),
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@thread.allocate_lock"|"@thread.stack_size"|"@thread.get_ident"|"@thread.get_native_id")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.as_str() == "@posix-field:environ" => Ok(Expr::PosixEnviron),
        ast::Expr::Name(n) if n.id.as_str() == "@sys.modules" => Ok(Expr::ModuleRegistry),
        ast::Expr::Name(n) if n.id.as_str() == "@sys.warnoptions" => Ok(Expr::WarnOptions),
        ast::Expr::Name(n) if n.id.as_str() == "@sys.name" => {
            Ok(Expr::String(scope.module.clone(), "sys".into()))
        }
        ast::Expr::Name(n) if n.id.as_str() == "@sys.package" => {
            Ok(Expr::String(scope.module.clone(), String::new()))
        }
        ast::Expr::Name(n) if n.id.as_str() == "@sys.__dict__" => Ok(Expr::SysNamespace),
        ast::Expr::Call(c) if matches!(c.func.as_ref(), ast::Expr::Name(n) if matches!(n.id.as_str(),"@sys.intern"|"@sys.displayhook"|"@sys.exit"|"@sys.excepthook"|"@sys.exc_info"|"@sys.audit"|"@sys.addaudithook"|"@sys.call_tracing"|"@sys.settrace"|"@sys.gettrace"|"@sys.setprofile"|"@sys.getprofile"|"@sys.get_asyncgen_hooks"|"@sys.set_asyncgen_hooks")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@sys.intern"
                    | "@sys.displayhook"
                    | "@sys.excepthook"
                    | "@sys.exit"
                    | "@sys.exc_info"
                    | "@sys.call_tracing"
                    | "@sys.settrace"
                    | "@sys.gettrace"
                    | "@sys.setprofile"
                    | "@sys.get_asyncgen_hooks"
                    | "@sys.set_asyncgen_hooks"
                    | "@sys.getprofile"
                    | "@sys._getframe"
                    | "@sys.audit"
                    | "@sys.addaudithook"
            ) =>
        {
            Ok(Expr::FunctionValue(
                n.id.to_string(),
                n.id.as_str()["@sys.".len()..].into(),
            ))
        }
        ast::Expr::Name(n) if n.id.as_str() == "@sys.stdin" => Ok(Expr::InputStream),
        ast::Expr::Name(n) if n.id.as_str() == "@sys.current_exe" => Ok(Expr::CurrentExecutable),
        ast::Expr::Name(n) if n.id.as_str() == "@sys.argv" => Ok(Expr::Argv),
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "@sys.stdin.buffer.read")
                && c.args.is_empty()
                && c.keywords.is_empty() =>
        {
            Ok(Expr::ReadBinaryStdin)
        }
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@sys.stdin.read")
                && c.args.is_empty()
                && c.keywords.is_empty() =>
        {
            Ok(Expr::ReadStdin)
        }
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.repr")
                && c.keywords.is_empty()
                && c.args.len() == 1 =>
        {
            Ok(Expr::Repr(Box::new(expression(&c.args[0], scope)?)))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@re.compile") =>
        {
            if let ([ast::Expr::Constant(literal)], []) = (c.args.as_slice(), c.keywords.as_slice())
            {
                if let ast::Constant::Str(pattern) = &literal.value {
                    return crate::delimiter_pattern::Pattern::parse(pattern)
                        .map(Expr::DelimiterPattern)
                        .map_err(|e| diagnostic(node, e));
                }
            }
            Err(diagnostic(
                node,
                "re.compile requires a literal delimiter pattern without flags",
            ))
        }
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.next")
                && c.keywords.is_empty()
                && (1..=2).contains(&c.args.len()) =>
        {
            Ok(Expr::Next(
                Box::new(expression(&c.args[0], scope)?),
                c.args
                    .get(1)
                    .map(|v| expression(v, scope).map(Box::new))
                    .transpose()?,
            ))
        }
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str().starts_with("@codec."))
                && c.keywords.is_empty()
                && c.args.len() == 1 =>
        {
            let ast::Expr::Name(name) = c.func.as_ref() else {
                unreachable!()
            };
            Ok(Expr::Codec(
                name.id.as_str()[7..].into(),
                Box::new(expression(&c.args[0], scope)?),
            ))
        }
        ast::Expr::GeneratorExp(g) if g.generators.len() == 1 && scope.induction.is_empty() => {
            use rustpython_ast::Visitor;
            #[derive(Default)]
            struct Reads(BTreeSet<String>);
            impl Visitor for Reads {
                fn visit_expr_name(&mut self, n: ast::ExprName) {
                    self.0.insert(n.id.to_string());
                }
            }
            let mut reads = Reads::default();
            reads.visit_expr(*g.elt.clone());
            for filter in &g.generators[0].ifs {
                reads.visit_expr(filter.clone());
            }
            let mut targets = BTreeSet::new();
            target_names(&g.generators[0].target, &mut targets);
            let captures = reads
                .0
                .difference(&targets)
                .filter(|n| {
                    scope.in_function && (scope.lexical.contains(*n) || scope.locals.contains(*n))
                })
                .cloned()
                .collect();
            let Expr::Comprehension(_, element, mut clauses) =
                comprehension(Collect::List, &g.elt, &g.generators, scope)?
            else {
                unreachable!()
            };
            Ok(Expr::GeneratorExpression(
                element,
                Box::new(clauses.pop().unwrap()),
                captures,
            ))
        }
        ast::Expr::DictComp(c) => {
            let (inner, clauses) = comprehension_scope(&c.key, &c.generators, scope)?;
            let key = expression(&c.key, &inner)?;
            let value = expression(&c.value, &inner)?;
            Ok(Expr::Comprehension(
                Collect::Dict(Box::new(key)),
                Box::new(value),
                clauses,
            ))
        }
        ast::Expr::SetComp(c) => comprehension(Collect::Set, &c.elt, &c.generators, scope),
        ast::Expr::ListComp(c) => comprehension(Collect::List, &c.elt, &c.generators, scope),
        ast::Expr::Call(c)
            if c.keywords.is_empty()
                && matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@builtin.any" | "@builtin.all"))
                && matches!(c.args.as_slice(), [ast::Expr::GeneratorExp(_)]) =>
        {
            let [ast::Expr::GeneratorExp(g)] = c.args.as_slice() else {
                unreachable!()
            };
            let kind = if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.any")
            {
                Collect::Any
            } else {
                Collect::All
            };
            comprehension(kind, &g.elt, &g.generators, scope)
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@inspect.frame_info" | "@inspect.members" | "@inspect.classify")) =>
        {
            let ast::Expr::Name(name) = c.func.as_ref() else {
                unreachable!()
            };
            Ok(Expr::Inspect(
                name.id.to_string(),
                c.args
                    .iter()
                    .map(|arg| expression(arg, scope))
                    .collect::<Result<_, _>>()?,
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@inspect.signature" | "@inspect.ismethod")) =>
        {
            let ast::Expr::Name(n) = c.func.as_ref() else {
                unreachable!()
            };
            if !c.keywords.is_empty() || c.args.len() != 1 {
                return Err(diagnostic(
                    c,
                    "inspect adapter requires one positional argument",
                ));
            }
            Ok(Expr::Inspect(
                n.id.to_string(),
                vec![expression(&c.args[0], scope)?],
            ))
        }
        ast::Expr::Name(n) if n.id.as_str() == "@inspect._is_coroutine_mark" => {
            Ok(Expr::Inspect(n.id.to_string(), vec![]))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@inspect.isframe" | "@inspect.ismodule" | "@inspect.source_location" | "@inspect.isfunction" | "@inspect.getattr_static" | "@inspect.unwrap"|"@inspect.isawaitable"|"@inspect.isasyncgenfunction" | "@inspect.iscoroutinefunction"|"@inspect.iscoroutine"|"@inspect.markcoroutinefunction")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n)
            if n.id.as_str().starts_with("@parameter.")
                || matches!(n.id.as_str(), "@inspect.Parameter" | "@inspect.Signature") =>
        {
            Ok(Expr::Inspect(n.id.to_string(), vec![]))
        }
        ast::Expr::Attribute(a) if matches!(a.value.as_ref(), ast::Expr::Call(c) if c.args.is_empty() && c.keywords.is_empty() && matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.as_str()=="@builtin.super")) =>
        {
            let (class, receiver) = scope.method_context.as_ref().ok_or_else(|| {
                diagnostic(node, "super() requires an enclosing method and receiver")
            })?;
            Ok(Expr::SuperAttr(
                Box::new(Expr::Global(class.clone())),
                Box::new(Expr::Local(receiver.clone())),
                a.attr.to_string(),
            ))
        }
        ast::Expr::Attribute(a) if matches!(a.value.as_ref(),ast::Expr::Call(c) if c.args.len()==2 && c.keywords.is_empty() && matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.super")) =>
        {
            let ast::Expr::Call(c) = a.value.as_ref() else {
                unreachable!()
            };
            Ok(Expr::SuperAttr(
                Box::new(expression(&c.args[0], scope)?),
                Box::new(expression(&c.args[1], scope)?),
                a.attr.to_string(),
            ))
        }
        ast::Expr::Attribute(a) if a.attr.as_str() == "__contains__" => Ok(Expr::RecordField(
            Box::new(expression(&a.value, scope)?),
            a.attr.to_string(),
        )),
        ast::Expr::Attribute(a)
            if matches!(a.attr.as_str(), "__class__" | "__bases__" | "__mro__") =>
        {
            Ok(Expr::RecordField(
                Box::new(expression(&a.value, scope)?),
                a.attr.to_string(),
            ))
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@enum.Enum" | "@enum.StrEnum" | "@enum.IntEnum" | "@enum.IntFlag"
            ) =>
        {
            Ok(Expr::BuiltinType(n.id.as_str()[1..].into()))
        }
        ast::Expr::Name(n) if n.id.as_str() == "@uuid.UUID" => {
            Ok(Expr::BuiltinType("uuid.UUID".into()))
        }
        ast::Expr::Name(n) if n.id.as_str() == "@builtin.NotImplemented" => {
            Ok(Expr::NotImplemented)
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str().starts_with("@exc:")) => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.as_str().starts_with("@runtime-type:") => Ok(Expr::BuiltinType(
            n.id.as_str()["@runtime-type:".len()..].into(),
        )),
        ast::Expr::Name(n) if n.id.as_str().starts_with("@exc:") => {
            Ok(Expr::BuiltinType(n.id.as_str()[5..].into()))
        }
        ast::Expr::Name(n)
            if matches!(
                n.id.as_str(),
                "@builtin.list"
                    | "@builtin.tuple"
                    | "@builtin.bool"
                    | "@builtin.int"
                    | "@builtin.float"
                    | "@builtin.type"
                    | "@builtin.set"
                    | "@builtin.frozenset"
                    | "@builtin.dict"
                    | "@builtin.object"
                    | "@builtin.Exception"
                    | "@builtin.SystemExit"
                    | "@builtin.BaseException"
                    | "@builtin.Warning"
                    | "@builtin.ResourceWarning"
                    | "@builtin.UserWarning"
                    | "@builtin.DeprecationWarning"
                    | "str"
            ) && !scope.locals.contains(n.id.as_str())
                && !scope.lexical.contains(n.id.as_str()) =>
        {
            Ok(Expr::BuiltinType(
                n.id.as_str().trim_start_matches("@builtin.").into(),
            ))
        }
        ast::Expr::Name(n) if n.id.as_str() == "@builtin.callable" => {
            Ok(Expr::FunctionValue(n.id.to_string(), "callable".into()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.callable") => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.as_str() == "@builtin.enumerate" => {
            Ok(Expr::BuiltinType("enumerate".into()))
        }
        ast::Expr::Call(c) if matches!(&*c.func, ast::Expr::Name(n) if n.id.as_str()=="@builtin.enumerate") => {
            packed_call(c, scope)
        }
        ast::Expr::Name(n) if n.id.as_str() == "@builtin.iter" => {
            Ok(Expr::FunctionValue(n.id.to_string(), "iter".into()))
        }
        ast::Expr::Call(c) if matches!(&*c.func, ast::Expr::Name(n) if n.id.as_str()=="@builtin.iter") => {
            packed_call(c, scope)
        }
        ast::Expr::Call(c)
            if c.keywords.is_empty()
                && matches!(&*c.func, ast::Expr::Name(n) if n.id.as_str()=="@builtin.map")
                && matches!(c.args.as_slice(),[ast::Expr::Name(f),_] if f.id.as_str()=="@builtin.iter") =>
        {
            Ok(Expr::IterCall(
                "map_iter".into(),
                vec![expression(&c.args[1], scope)?],
            ))
        }
        ast::Expr::Attribute(a) if a.attr.as_str() == "capitalize" => Ok(Expr::RecordField(
            Box::new(expression(&a.value, scope)?),
            "capitalize".into(),
        )),
        ast::Expr::Call(c)
            if c.keywords.is_empty()
                && matches!(&*c.func, ast::Expr::Name(n) if n.id.as_str()=="@builtin.map")
                && matches!(c.args.as_slice(),[ast::Expr::Attribute(a),_] if a.attr.as_str()=="capitalize" && matches!(&*a.value,ast::Expr::Name(n) if n.id.as_str()=="str" && !scope.lexical.contains("str") && !scope.locals.contains("str"))) =>
        {
            Ok(Expr::IterCall(
                "map_capitalize".into(),
                vec![expression(&c.args[1], scope)?],
            ))
        }
        ast::Expr::Call(c)
            if c.keywords.is_empty()
                && matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.as_str()=="@builtin.map")
                && matches!(c.args.as_slice(), [ast::Expr::Name(f), _] if f.id.as_str()=="@sys.intern") =>
        {
            Ok(Expr::IterCall(
                "map_intern".into(),
                vec![expression(&c.args[1], scope)?],
            ))
        }
        ast::Expr::Name(n) if matches!(n.id.as_str(), "@builtin.map" | "@builtin.filter") => {
            Ok(Expr::BuiltinType(n.id.as_str()[9..].into()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@builtin.map"|"@builtin.filter")) => {
            packed_call(c, scope)
        }
        ast::Expr::Call(c)
            if c.keywords.is_empty()
                && matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str().starts_with("@itertools.")) =>
        {
            let ast::Expr::Name(n) = c.func.as_ref() else {
                unreachable!()
            };
            let op = n.id.as_str().trim_start_matches("@itertools.");
            let args = if op == "starmap" {
                if !matches!(c.args.as_slice(),[ast::Expr::Name(f),_] if f.id.as_str()=="@itertools.repeat")
                {
                    return Err(diagnostic(
                        node,
                        "starmap requires the native repeat callable",
                    ));
                }
                &c.args[1..]
            } else {
                &c.args[..]
            };
            Ok(Expr::IterCall(
                op.into(),
                args.iter()
                    .map(|x| expression(x, scope))
                    .collect::<Result<_, _>>()?,
            ))
        }
        ast::Expr::Call(c)
            if c.args.is_empty()
                && c.keywords.is_empty()
                && matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@time.time") =>
        {
            Ok(Expr::Native("wall_clock".into(), Vec::new()))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str().starts_with("@native:")) =>
        {
            let ast::Expr::Name(n) = c.func.as_ref() else {
                unreachable!()
            };
            Err(diagnostic(
                node,
                &format!(
                    "native call requires implementation: {}",
                    &n.id.as_str()[8..]
                ),
            ))
        }
        ast::Expr::Call(c)
            if c.keywords.is_empty()
                && matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),"@builtin.set"|"@builtin.frozenset"|"@builtin.isinstance"|"@builtin.issubclass"|"@builtin.type"|"@builtin.bool"|"@builtin.list"|"@builtin.tuple")) =>
        {
            let ast::Expr::Name(n) = c.func.as_ref() else {
                unreachable!()
            };
            Ok(Expr::TypeOperation(
                n.id.as_str().trim_start_matches("@builtin.").into(),
                c.args
                    .iter()
                    .map(|a| expression(a, scope))
                    .collect::<Result<_, _>>()?,
            ))
        }
        ast::Expr::Attribute(a) if a.attr.as_str() == "__name__" => {
            if let ast::Expr::Call(call) = a.value.as_ref() {
                if matches!(call.func.as_ref(), ast::Expr::Name(n) if n.id.as_str()=="@builtin.type")
                    && call.keywords.is_empty()
                {
                    if let [arg] = call.args.as_slice() {
                        return Ok(Expr::TypeName(Box::new(expression(arg, scope)?)));
                    }
                }
            }
            Ok(Expr::RecordField(
                Box::new(expression(&a.value, scope)?),
                "__name__".into(),
            ))
        }
        ast::Expr::Attribute(a)
            if matches!(
                a.attr.as_str(),
                "args"
                    | "__all__"
                    | "__dict__"
                    | "__file__"
                    | "__package__"
                    | "__module__"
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
                    | "copy"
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
                    | "__add__"
                    | "__objclass__"
                    | "__subclasses__"
                    | "__getattribute__"
                    | "__set__"
                    | "__get__"
                    | "fget"
                    | "fset"
                    | "__closure__"
                    | "__lt__"
                    | "__le__"
                    | "__gt__"
                    | "__ge__"
                    | "__eq__"
                    | "__ne__"
                    | "__ceil__"
                    | "__enter__"
                    | "__exit__"
                    | "__missing__"
                    | "__setstate__"
                    | "__getstate__"
                    | "__prepare__"
                    | "__isub__"
                    | "__iand__"
                    | "__ixor__"
                    | "__mro_entries__"
                    | "__fspath__"
                    | "__qualname__"
                    | "__next__"
                    | "__self__"
                    | "__doc__"
                    | "__annotations__"
                    | "__type_params__"
                    | "__wrapped__"
                    | "__func__"
            ) =>
        {
            Ok(Expr::RecordField(
                Box::new(expression(&a.value, scope)?),
                a.attr.to_string(),
            ))
        }
        ast::Expr::Call(c)
            if matches!(
                c.func.as_ref(),
                ast::Expr::Subscript(_) | ast::Expr::Call(_)
            ) =>
        {
            packed_call(c, scope)
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.as_str().starts_with("@member:")) => {
            packed_call(c, scope)
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if scope.flexible.contains(n.id.as_str()) || matches!(n.id.as_str(),"@builtin.dict" | "@builtin.bytes" | "@builtin.bytearray" | "@builtin.object")) => {
            packed_call(c, scope)
        }
        ast::Expr::Call(c)
            if (!c.keywords.is_empty()
                || c.args.iter().any(|a| matches!(a, ast::Expr::Starred(_))))
                && (matches!(c.func.as_ref(),ast::Expr::Name(n) if scope.functions.contains_key(n.id.as_str()) || scope.constructors.contains_key(n.id.as_str()) || scope.locals.contains(n.id.as_str()) || scope.globals.contains(n.id.as_str()) || n.id.as_str().starts_with("@classfield:"))
                    || matches!(c.func.as_ref(), ast::Expr::Attribute(_))) =>
        {
            packed_call(c, scope)
        }
        ast::Expr::Name(n)
            if (scope.functions.contains_key(n.id.as_str())
                || scope.own_callable.as_deref() == Some(n.id.as_str()))
                && !scope.lexical.contains(n.id.as_str()) =>
        {
            let slot = n.id.as_str();
            let name = slot
                .strip_prefix("__pyr_")
                .and_then(|s| s.split_once('_'))
                .map_or(slot, |(_, s)| s);
            Ok(Expr::FunctionValue(slot.into(), name.into()))
        }
        ast::Expr::Call(c)
            if c.keywords.is_empty()
                && matches!(c.func.as_ref(),ast::Expr::Name(n) if scope.constructors.contains_key(n.id.as_str())) =>
        {
            let ast::Expr::Name(n) = c.func.as_ref() else {
                unreachable!()
            };
            let mut args = c
                .args
                .iter()
                .map(|v| expression(v, scope))
                .collect::<Result<Vec<_>, _>>()?;
            let mut init = None;
            if let Some((slot, required, defaults)) = &scope.constructors[n.id.as_str()] {
                let supplied = args.len() + 1;
                if supplied < *required || supplied > required + defaults.len() {
                    return Err(diagnostic(node, "incorrect constructor argument count"));
                }
                for v in &defaults[supplied - required..] {
                    args.push(expression(v, scope)?)
                }
                init = Some(slot.clone());
            } else if !args.is_empty() {
                return Err(diagnostic(
                    node,
                    "class without __init__ takes no arguments",
                ));
            }
            Ok(Expr::NewInstance(n.id.to_string(), init, args))
        }
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(),ast::Expr::Name(n) if scope.exception_classes.contains(n.id.as_str()) || n.id.as_str()=="@builtin.SystemExit")
                && c.keywords.is_empty() =>
        {
            Ok(Expr::NewException(
                Box::new(expression(&c.func, scope)?),
                c.args
                    .iter()
                    .map(|a| expression(a, scope))
                    .collect::<Result<_, _>>()?,
            ))
        }
        ast::Expr::Attribute(a) if a.attr.as_str() == "append" => {
            Ok(Expr::BindAppend(Box::new(expression(&a.value, scope)?)))
        }
        ast::Expr::IfExp(i) => Ok(Expr::Select(
            Box::new(condition(&i.test, scope)?),
            Box::new(expression(&i.body, scope)?),
            Box::new(expression(&i.orelse, scope)?),
        )),
        ast::Expr::Set(s) => Ok(Expr::Set(
            s.elts
                .iter()
                .map(|v| expression(v, scope))
                .collect::<Result<_, _>>()?,
        )),
        ast::Expr::JoinedStr(s) => {
            let mut parts = Vec::new();
            for v in &s.values {
                match v {
                    ast::Expr::FormattedValue(f)
                        if f.format_spec.is_none()
                            && matches!(f.conversion.to_char(), None | Some('s' | 'r')) =>
                    {
                        parts.push((
                            expression(&f.value, scope)?,
                            f.conversion.to_char() == Some('r'),
                        ))
                    }
                    ast::Expr::Constant(_) => parts.push((expression(v, scope)?, false)),
                    _ => {
                        return Err(diagnostic(
                            v,
                            "unsupported f-string format specification or conversion",
                        ))
                    }
                }
            }
            Ok(Expr::Interpolate(parts))
        }
        ast::Expr::List(l) => Ok(Expr::List(
            l.elts
                .iter()
                .map(|v| expression(v, scope))
                .collect::<Result<_, _>>()?,
        )),
        ast::Expr::Dict(d) => {
            let mut entries = Vec::new();
            for (key, value) in d.keys.iter().zip(&d.values) {
                let Some(key) = key else {
                    entries.push((None, expression(value, scope)?));
                    continue;
                };
                entries.push((Some(expression(key, scope)?), expression(value, scope)?));
            }
            Ok(Expr::Dict(entries))
        }
        ast::Expr::Tuple(t) => Ok(Expr::Tuple(
            t.elts
                .iter()
                .map(|e| expression(e, scope))
                .collect::<Result<_, _>>()?,
        )),
        ast::Expr::Subscript(s) => {
            let value = Box::new(expression(&s.value, scope)?);
            if let ast::Expr::Call(c) = s.slice.as_ref() {
                if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.slice")
                    && c.keywords.is_empty()
                {
                    if let [ast::Expr::Starred(arg)] = c.args.as_slice() {
                        return Ok(Expr::SliceArgs(
                            value,
                            Box::new(expression(&arg.value, scope)?),
                        ));
                    }
                }
            }
            if let ast::Expr::Slice(bounds) = s.slice.as_ref() {
                if bounds.step.is_some() {
                    let mut args = Vec::new();
                    for part in [&bounds.lower, &bounds.upper, &bounds.step] {
                        args.push(match part {
                            Some(expr) => expression(expr, scope)?,
                            None => Expr::None,
                        });
                    }
                    return Ok(Expr::SliceArgs(value, Box::new(Expr::Tuple(args))));
                }
                let bound = |e: Option<&ast::Expr>| {
                    e.map(|v| expression(v, scope).map(Box::new)).transpose()
                };
                Ok(Expr::Slice(
                    value,
                    bound(bounds.lower.as_deref())?,
                    bound(bounds.upper.as_deref())?,
                ))
            } else {
                Ok(Expr::Index(value, Box::new(expression(&s.slice, scope)?)))
            }
        }
        ast::Expr::Attribute(a)
            if matches!(
                a.attr.as_str(),
                "year"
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
                    | "firstiter"
                    | "finalizer"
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
            ) =>
        {
            Ok(Expr::RecordField(
                Box::new(expression(&a.value, scope)?),
                a.attr.to_string(),
            ))
        }
        ast::Expr::Constant(c) => match &c.value {
            ast::Constant::Str(s) => Ok(Expr::String(scope.module.clone(), s.clone())),
            ast::Constant::Bytes(bytes) => Ok(Expr::Bytes(bytes.clone())),
            ast::Constant::Float(n) if n.is_finite() => Ok(Expr::Float(*n)),
            ast::Constant::Int(n) => Ok(Expr::Int(n.to_string())),
            ast::Constant::Bool(b) => Ok(Expr::Bool(*b)),
            ast::Constant::None => Ok(Expr::None),
            _ => Err(diagnostic(
                node,
                "only string, integer, boolean and None values are supported",
            )),
        },
        ast::Expr::BoolOp(b) => Ok(Expr::BooleanOp(
            matches!(b.op, ast::BoolOp::And),
            b.values
                .iter()
                .map(|v| expression(v, scope))
                .collect::<Result<_, _>>()?,
        )),
        ast::Expr::Compare(_) => Ok(Expr::Predicate(Box::new(condition(node, scope)?))),
        ast::Expr::UnaryOp(u) if matches!(u.op, ast::UnaryOp::Not) => {
            Ok(Expr::Predicate(Box::new(condition(node, scope)?)))
        }
        ast::Expr::Name(n)
            if scope.in_loop && scope.in_function && scope.lexical.contains(n.id.as_str()) =>
        {
            Ok(Expr::Local(n.id.to_string()))
        }
        ast::Expr::Name(n) if n.id.as_str().starts_with("@source-module:") => Ok(
            Expr::SourceModule(n.id.as_str()["@source-module:".len()..].into()),
        ),
        ast::Expr::Name(n) if n.id.starts_with("@default:") || n.id.starts_with("@time-field:") => {
            Ok(Expr::Global(n.id.to_string()))
        }
        ast::Expr::Name(n) if n.id.as_str().starts_with("@member:") => {
            Ok(Expr::ClassLocal(n.id.as_str()["@member:".len()..].into()))
        }
        ast::Expr::Name(n) if n.id.as_str().starts_with("@classfield:") => {
            let (slot, key) = n.id.as_str()[12..]
                .rsplit_once(':')
                .ok_or_else(|| diagnostic(node, "invalid class field"))?;
            if !scope.globals.contains(slot) {
                return Err(diagnostic(node, "unresolved class slot"));
            }
            Ok(Expr::RecordField(
                Box::new(Expr::Global(slot.into())),
                key.into(),
            ))
        }
        ast::Expr::Name(n) if n.id.as_str().starts_with("@import:") => {
            let slot = &n.id.as_str()["@import:".len()..];
            if !scope.globals.contains(slot) {
                return Err(diagnostic(node, "local import requires a data binding"));
            }
            Ok(Expr::Imported(slot.into()))
        }
        ast::Expr::Name(n) if scope.locals.contains(n.id.as_str()) => Ok(if scope.in_function {
            Expr::Local(n.id.to_string())
        } else {
            Expr::Global(n.id.to_string())
        }),
        ast::Expr::Name(n)
            if !scope.lexical.contains(n.id.as_str()) && scope.globals.contains(n.id.as_str()) =>
        {
            Ok(Expr::Global(n.id.to_string()))
        }
        ast::Expr::UnaryOp(u) if u.op == ast::UnaryOp::Invert => {
            Ok(Expr::Invert(Box::new(expression(&u.operand, scope)?)))
        }
        ast::Expr::UnaryOp(u) if matches!(u.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd) => {
            Ok(Expr::Signed(
                matches!(u.op, ast::UnaryOp::USub),
                Box::new(expression(&u.operand, scope)?),
            ))
        }
        ast::Expr::BinOp(b) if b.op == ast::Operator::Div => Ok(Expr::TrueDivide(
            Box::new(expression(&b.left, scope)?),
            Box::new(expression(&b.right, scope)?),
        )),
        ast::Expr::BinOp(b) if matches!(b.op, ast::Operator::Mod) => Ok(Expr::Remainder(
            Box::new(expression(&b.left, scope)?),
            Box::new(expression(&b.right, scope)?),
        )),
        ast::Expr::BinOp(b)
            if matches!(
                b.op,
                ast::Operator::Mult
                    | ast::Operator::FloorDiv
                    | ast::Operator::LShift
                    | ast::Operator::BitAnd
                    | ast::Operator::BitXor
                    | ast::Operator::RShift
                    | ast::Operator::BitOr
            ) =>
        {
            let op = match b.op {
                ast::Operator::Mult => "*",
                ast::Operator::FloorDiv => "//",
                ast::Operator::LShift => "<<",
                ast::Operator::BitAnd => "&",
                ast::Operator::BitXor => "^",
                ast::Operator::BitOr => "|",
                _ => ">>",
            };
            Ok(Expr::IntegerOp(
                Box::new(expression(&b.left, scope)?),
                op.into(),
                Box::new(expression(&b.right, scope)?),
            ))
        }
        ast::Expr::BinOp(b) if matches!(b.op, ast::Operator::Sub) => Ok(Expr::Subtract(
            Box::new(expression(&b.left, scope)?),
            Box::new(expression(&b.right, scope)?),
        )),
        ast::Expr::BinOp(b) if matches!(b.op, ast::Operator::Add) => Ok(Expr::Add(
            Box::new(expression(&b.left, scope)?),
            Box::new(expression(&b.right, scope)?),
        )),
        ast::Expr::Name(n) if n.id.as_str() == "@_datetime.utc" => {
            Ok(Expr::Native("utc".into(), Vec::new()))
        }
        ast::Expr::Call(c)
            if matches!(c.func.as_ref(),ast::Expr::Name(n) if matches!(n.id.as_str(),
            "@_datetime.date"|"@_datetime.time"|"@_datetime.datetime"|"@_datetime.timezone"|"@time.strftime"|"@time.localtime"|"@builtin.setattr"|"@builtin.hasattr"|"@builtin.getattr")) =>
        {
            let ast::Expr::Name(n) = c.func.as_ref() else {
                unreachable!()
            };
            let mut args = Vec::new();
            for arg in &c.args {
                args.push((String::new(), expression(arg, scope)?));
            }
            for kw in &c.keywords {
                let key = kw
                    .arg
                    .as_ref()
                    .ok_or_else(|| diagnostic(node, "keyword expansion is unsupported"))?;
                args.push((key.to_string(), expression(&kw.value, scope)?));
            }
            Ok(Expr::Native(
                n.id.as_str().split('.').next_back().unwrap().into(),
                args,
            ))
        }
        ast::Expr::Call(c) if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@_datetime.timedelta") =>
        {
            let fields = [
                "days",
                "seconds",
                "microseconds",
                "milliseconds",
                "minutes",
                "hours",
                "weeks",
            ];
            if c.args.len() > fields.len() {
                return Err(diagnostic(node, "too many duration arguments"));
            }
            let mut args = Vec::new();
            for (key, arg) in fields.iter().zip(&c.args) {
                args.push((key.to_string(), expression(arg, scope)?));
            }
            for kw in &c.keywords {
                let key = kw
                    .arg
                    .as_ref()
                    .ok_or_else(|| diagnostic(node, "unsupported keyword expansion"))?
                    .as_str();
                if !fields.contains(&key) || args.iter().any(|(k, _)| k == key) {
                    return Err(diagnostic(node, "invalid or repeated duration argument"));
                }
                args.push((key.into(), expression(&kw.value, scope)?));
            }
            Ok(Expr::Delta(args))
        }
        ast::Expr::Call(c) if c.keywords.is_empty() => {
            if let ast::Expr::Attribute(a) = c.func.as_ref() {
                if matches!(a.value.as_ref(), ast::Expr::Call(call) if matches!(call.func.as_ref(), ast::Expr::Name(n) if n.id.as_str()=="@builtin.super"))
                    || matches!(
                        a.attr.as_str(),
                        "__contains__"
                            | "__func__"
                            | "acquire"
                            | "release"
                            | "locked"
                            | "__wrapped__"
                            | "__lt__"
                            | "__le__"
                            | "__gt__"
                            | "__ge__"
                            | "__eq__"
                            | "__ne__"
                            | "__next__"
                            | "__ceil__"
                            | "__enter__"
                            | "__exit__"
                            | "__missing__"
                            | "__setstate__"
                            | "__getstate__"
                            | "__prepare__"
                            | "__isub__"
                            | "__iand__"
                            | "__ixor__"
                            | "__new__"
                            | "__mro_entries__"
                            | "__fspath__"
                    )
                {
                    return Ok(Expr::CallValue(
                        Box::new(expression(&c.func, scope)?),
                        c.args
                            .iter()
                            .map(|v| expression(v, scope))
                            .collect::<Result<_, _>>()?,
                    ));
                }
                if scope.methods.contains(a.attr.as_str())
                    || matches!(a.value.as_ref(),ast::Expr::Name(n) if scope.method_context.as_ref().is_some_and(|(_,receiver)|receiver==n.id.as_str()))
                {
                    return Ok(Expr::ObjectCall(
                        Box::new(expression(&a.value, scope)?),
                        a.attr.to_string(),
                        c.args
                            .iter()
                            .map(|v| expression(v, scope))
                            .collect::<Result<_, _>>()?,
                    ));
                }
            }
            if let ast::Expr::Name(n) = c.func.as_ref() {
                if n.id.as_str().starts_with("@classfield:")
                    || (scope.locals.contains(n.id.as_str())
                        || scope.globals.contains(n.id.as_str()))
                        && !scope.functions.contains_key(n.id.as_str())
                {
                    return Ok(Expr::CallValue(
                        Box::new(expression(&c.func, scope)?),
                        c.args
                            .iter()
                            .map(|v| expression(v, scope))
                            .collect::<Result<_, _>>()?,
                    ));
                }
            }

            // Fuse immediate consumption of a single generator by a literal separator.
            // The loop variable stays private; evaluate the iterable in the outer scope.
            if let ast::Expr::Attribute(method) = c.func.as_ref() {
                if let (ast::Expr::Constant(sep), [ast::Expr::GeneratorExp(gen)]) =
                    (method.value.as_ref(), c.args.as_slice())
                {
                    if let (ast::Constant::Str(separator), [clause], ast::Expr::Call(convert)) =
                        (&sep.value, gen.generators.as_slice(), gen.elt.as_ref())
                    {
                        if method.attr.as_str() == "join"
                            && !clause.is_async
                            && clause.ifs.is_empty()
                            && convert.keywords.is_empty()
                            && matches!(convert.func.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "str")
                            && matches!((&clause.target, convert.args.as_slice()), (ast::Expr::Name(t), [ast::Expr::Name(x)]) if t.id == x.id && t.id.as_str() != "str")
                        {
                            return Ok(Expr::JoinStrings(
                                separator.clone(),
                                Box::new(expression(&clause.iter, scope)?),
                            ));
                        }
                    }
                }
            }
            if let ast::Expr::Attribute(a) = c.func.as_ref() {
                if native_method(a.attr.as_str())
                    || a.attr.as_str() == "append"
                    || scope.module_callables.contains(a.attr.as_str())
                    || matches!(a.value.as_ref(), ast::Expr::Name(n) if scope.local_modules.contains(n.id.as_str()))
                {
                    return Ok(Expr::ObjectCall(
                        Box::new(expression(&a.value, scope)?),
                        a.attr.to_string(),
                        c.args
                            .iter()
                            .map(|e| expression(e, scope))
                            .collect::<Result<_, _>>()?,
                    ));
                }
            }
            if let ast::Expr::Name(n) = c.func.as_ref() {
                if scope.locals.contains(n.id.as_str()) && c.args.len() == 1 {
                    return Ok(Expr::Invoke(
                        Box::new(expression(&c.func, scope)?),
                        Box::new(expression(&c.args[0], scope)?),
                    ));
                }
                if !scope.locals.contains(n.id.as_str()) {
                    if n.id.as_str() == "divmod"
                        && !scope.globals.contains("divmod")
                        && !scope.lexical.contains("divmod")
                        && c.args.len() == 2
                    {
                        return Ok(Expr::IntegerOp(
                            Box::new(expression(&c.args[0], scope)?),
                            "divmod".into(),
                            Box::new(expression(&c.args[1], scope)?),
                        ));
                    }
                    if n.id.as_str() == "@builtin.all" {
                        if let [ast::Expr::Call(map)] = c.args.as_slice() {
                            if matches!(map.func.as_ref(),ast::Expr::Name(m) if m.id.as_str()=="@builtin.map")
                                && map.keywords.is_empty()
                            {
                                if let [ast::Expr::Name(f), iter] = map.args.as_slice() {
                                    if scope
                                        .functions
                                        .get(f.id.as_str())
                                        .is_some_and(|(r, d)| *r == 1 && d.is_empty())
                                        && !scope.flexible.contains(f.id.as_str())
                                        && !scope.lexical.contains(f.id.as_str())
                                    {
                                        return Ok(Expr::AllMap(
                                            f.id.to_string(),
                                            Box::new(expression(iter, scope)?),
                                        ));
                                    }
                                }
                            }
                        }
                        if let [ast::Expr::GeneratorExp(g)] = c.args.as_slice() {
                            if let ([clause], ast::Expr::Compare(test)) =
                                (g.generators.as_slice(), g.elt.as_ref())
                            {
                                if !clause.is_async
                                    && clause.ifs.is_empty()
                                    && matches!(test.ops.as_slice(), [ast::CmpOp::Eq])
                                    && matches!((&clause.target,test.left.as_ref()),(ast::Expr::Name(a),ast::Expr::Name(b)) if a.id==b.id)
                                    && matches!(
                                        test.comparators.as_slice(),
                                        [ast::Expr::Constant(_)]
                                    )
                                {
                                    return Ok(Expr::AllEqual(
                                        Box::new(expression(&clause.iter, scope)?),
                                        Box::new(expression(&test.comparators[0], scope)?),
                                    ));
                                }
                            }
                        }
                    }
                    if let [arg] = c.args.as_slice() {
                        match n.id.as_str() {
                            "@builtin.int" => {
                                return Ok(Expr::ParseInt(Box::new(expression(arg, scope)?)))
                            }
                            "@uuid.UUID" => {
                                return Ok(Expr::Uuid(Box::new(expression(arg, scope)?)))
                            }
                            "@time.gmtime" => {
                                return Ok(Expr::UtcTimeFields(Box::new(expression(arg, scope)?)))
                            }
                            "@time.struct_time" | "@sys.version_info" | "@sys.flags" => {
                                return Ok(Expr::Record(
                                    n.id.as_str()[1..].into(),
                                    Box::new(expression(arg, scope)?),
                                ))
                            }
                            "@math.modf" => {
                                return Ok(Expr::Modf(Box::new(expression(arg, scope)?)))
                            }
                            "@operator.index" => {
                                return Ok(Expr::IndexInt(Box::new(expression(arg, scope)?)))
                            }
                            _ => {}
                        }
                    }
                    if n.id.as_str() == "str"
                        && c.args.len() == 1
                        && !scope.lexical.contains("str")
                        && !scope.globals.contains("str")
                    {
                        return Ok(Expr::Stringify(Box::new(expression(&c.args[0], scope)?)));
                    }
                    if n.id.as_str() == "len"
                        && c.args.len() == 1
                        && !scope.lexical.contains("len")
                        && !scope.globals.contains("len")
                    {
                        return Ok(Expr::Len(Box::new(expression(&c.args[0], scope)?)));
                    }
                    if let Some((required, defaults)) = scope.functions.get(n.id.as_str()) {
                        let required = *required;
                        let arity = required + defaults.len();
                        if !(required..=arity).contains(&c.args.len()) {
                            return Err(diagnostic(node, "incorrect positional argument count"));
                        }
                        return Ok(Expr::Call(
                            n.id.to_string(),
                            c.args
                                .iter()
                                .map(|a| expression(a, scope))
                                .chain(
                                    defaults[c.args.len() - required..]
                                        .iter()
                                        .map(|v| expression(v, scope)),
                                )
                                .collect::<Result<_, _>>()?,
                        ));
                    }
                }
            }
            if matches!(c.func.as_ref(),ast::Expr::Attribute(a) if !a.attr.as_str().starts_with("__"))
            {
                return packed_call(c, scope);
            }
            Err(diagnostic(
                node,
                "call target must be a previously defined supported function",
            ))
        }
        ast::Expr::Attribute(a) => Ok(Expr::RecordField(
            Box::new(expression(&a.value, scope)?),
            a.attr.to_string(),
        )),
        _ => Err(diagnostic(node, "unsupported expression or unbound name")),
    }
}

fn writable(target: &ast::Expr, scope: &Scope) -> Result<String, String> {
    let ast::Expr::Name(n) = target else {
        return Err(diagnostic(target, "requires a simple assignment target"));
    };
    if scope.declared_globals.contains(n.id.as_str()) {
        return Err(diagnostic(
            target,
            "this global binding requires a simple assignment",
        ));
    }
    if matches!(n.id.as_str(), "print" | "str" | "len" | "divmod")
        || scope.functions.contains_key(n.id.as_str())
    {
        return Err(diagnostic(target, "cannot rebind builtin or function"));
    }
    Ok(n.id.to_string())
}
fn lower_for(
    f: &ast::StmtFor,
    scope: &Scope,
    in_function: bool,
    label: Option<usize>,
) -> Result<Stmt, String> {
    if let ast::Expr::Tuple(targets) = f.target.as_ref() {
        let names = targets
            .elts
            .iter()
            .map(|e| writable(e, scope))
            .collect::<Result<Vec<_>, _>>()?;
        let mut inside = scope.clone();
        inside.in_loop = true;
        inside.break_label = label;
        inside.locals.extend(names.iter().cloned());
        let source = match f.iter.as_ref() {
            ast::Expr::Call(c)
                if c.keywords.is_empty()
                    && matches!(c.func.as_ref(), ast::Expr::Name(n) if matches!(n.id.as_str(),"@builtin.enumerate"|"@builtin.zip")) =>
            {
                let args = c
                    .args
                    .iter()
                    .map(|v| expression(v, scope))
                    .collect::<Result<Vec<_>, _>>()?;
                if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.zip") {
                    LoopSource::Zip(args)
                } else {
                    LoopSource::Enumerate(args)
                }
            }
            v => LoopSource::Value(expression(v, scope)?),
        };
        return Ok(Stmt::ForUnpack(
            names,
            source,
            block(&f.body, &mut inside, in_function)?,
            in_function,
        ));
    }
    let name = writable(&f.target, scope)?;

    let mut inside = scope.clone();
    inside.in_loop = true;
    inside.break_label = label;
    inside.locals.insert(name.clone());
    let body = block(&f.body, &mut inside, in_function)?;
    if let ast::Expr::Call(c) = f.iter.as_ref() {
        if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@builtin.range")
            && c.keywords.is_empty()
            && (1..=3).contains(&c.args.len())
        {
            return Ok(Stmt::ForRange(
                name,
                c.args
                    .iter()
                    .map(|v| expression(v, scope))
                    .collect::<Result<_, _>>()?,
                body,
                in_function,
            ));
        }
    }
    Ok(Stmt::For(
        name,
        expression(&f.iter, scope)?,
        body,
        in_function,
    ))
}
fn statement(node: &ast::Stmt, scope: &mut Scope, in_function: bool) -> Result<Stmt, String> {
    match node {
        ast::Stmt::Global(g)
            if in_function
                && g.names
                    .iter()
                    .all(|n| scope.declared_globals.contains(n.as_str())) =>
        {
            Ok(Stmt::Pass)
        }
        ast::Stmt::Nonlocal(n)
            if in_function && n.names.iter().all(|n| scope.captures.contains(n.as_str())) =>
        {
            Ok(Stmt::Pass)
        }
        ast::Stmt::FunctionDef(f) if in_function => {
            if !f.decorator_list.is_empty() {
                return Err(diagnostic(f, "nested function decorators are unsupported"));
            }
            let qualname = format!("{}.<locals>.{}", scope.qualname, f.name);
            let nested = function(f, scope, &scope.module, qualname)?;
            if contains_yield(&nested.body) {
                return Err(diagnostic(f, "nested generators are unsupported"));
            }
            scope.locals.insert(f.name.to_string());
            Ok(Stmt::Nested(Box::new(nested)))
        }
        ast::Stmt::Expr(e) if matches!(e.value.as_ref(),ast::Expr::Name(n) if n.id.as_str().starts_with("@initialize:")) =>
        {
            let ast::Expr::Name(n) = e.value.as_ref() else {
                unreachable!()
            };
            Ok(Stmt::Initialize(
                n.id.as_str()["@initialize:".len()..].into(),
            ))
        }
        ast::Stmt::ClassDef(c)
            if !in_function
                && matches!(c.bases.as_slice(), [ast::Expr::Name(n)] if matches!(n.id.as_str(),"@enum.Enum"|"@enum.StrEnum"|"@enum.IntEnum"|"@enum.IntFlag"))
                && c.keywords.is_empty()
                && c.decorator_list.is_empty()
                && c.type_params.is_empty() =>
        {
            let ast::Expr::Name(base) = &c.bases[0] else {
                unreachable!()
            };
            let kind = base.id.as_str().trim_start_matches("@enum.");
            let mut members = Vec::new();
            for (i, stmt) in c.body.iter().enumerate() {
                if matches!(stmt, ast::Stmt::Pass(_))
                    || i == 0
                        && matches!(stmt,ast::Stmt::Expr(e) if matches!(e.value.as_ref(),ast::Expr::Constant(k) if matches!(k.value,ast::Constant::Str(_))))
                {
                    continue;
                }
                let ast::Stmt::Assign(a) = stmt else {
                    return Err(diagnostic(stmt, "Enum requires integer member definitions"));
                };
                let [ast::Expr::Name(name)] = a.targets.as_slice() else {
                    return Err(diagnostic(stmt, "Enum requires named members"));
                };
                let (negative, literal) = match a.value.as_ref() {
                    ast::Expr::UnaryOp(u)
                        if matches!(u.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd) =>
                    {
                        (matches!(u.op, ast::UnaryOp::USub), u.operand.as_ref())
                    }
                    value => (false, value),
                };
                let ast::Expr::Constant(k) = literal else {
                    return Err(diagnostic(stmt, "Enum requires literal integer members"));
                };
                let value = match (&k.value, kind) {
                    (ast::Constant::Str(value), "StrEnum")
                        if matches!(a.value.as_ref(), ast::Expr::Constant(_)) =>
                    {
                        value.clone()
                    }
                    (ast::Constant::Int(n), kind) if kind != "StrEnum" => {
                        if negative {
                            (-n).to_string()
                        } else {
                            n.to_string()
                        }
                    }
                    _ => {
                        return Err(diagnostic(
                            stmt,
                            "enum member literal does not match its base type",
                        ))
                    }
                };
                if name.id.as_str().starts_with('_')
                    || members.iter().any(|(n, _)| n == name.id.as_str())
                {
                    return Err(diagnostic(
                        stmt,
                        "unsupported or duplicate Enum member name",
                    ));
                }
                if kind == "IntFlag" && value.parse::<u64>().is_err() {
                    return Err(diagnostic(
                        stmt,
                        "IntFlag declarations require unsigned 64-bit members",
                    ));
                }
                members.push((name.id.to_string(), value));
            }
            let slot = c.name.to_string();
            scope.locals.insert(slot.clone());
            Ok(Stmt::SetGlobal(
                slot.clone(),
                Expr::Enum(
                    slot.trim_start_matches("@class:").into(),
                    kind.into(),
                    members,
                ),
            ))
        }
        ast::Stmt::ClassDef(c)
            if !in_function
                && (scope.constructors.contains_key(c.name.as_str())
                    || scope.exception_classes.contains(c.name.as_str()))
                && c.keywords.is_empty()
                && c.type_params.is_empty() =>
        {
            let mut fields = Vec::new();
            for (idx, s) in c.body.iter().enumerate() {
                match s {
                    ast::Stmt::FunctionDef(f)
                        if scope.constructors.contains_key(c.name.as_str())
                            && method_kind(f).is_some() =>
                    {
                        if method_kind(f) == Some("property_setter") {
                            let key = crate::private_names::key(c.name.as_str(), f.name.as_str());
                            fields.push((
                                key,
                                Expr::MethodDescriptor(
                                    method_slot(c.name.as_str(), f.name.as_str()),
                                    f.name.to_string(),
                                    "readwrite_property".into(),
                                    vec![],
                                ),
                            ));
                            continue;
                        }
                        let name = f.name.as_str();
                        fields.push((
                            crate::private_names::key(c.name.as_str(), name),
                            Expr::MethodDescriptor(
                                method_slot(c.name.as_str(), name),
                                name.into(),
                                method_kind(f).unwrap().into(),
                                f.args
                                    .posonlyargs
                                    .iter()
                                    .chain(&f.args.args)
                                    .chain(&f.args.kwonlyargs)
                                    .filter_map(|arg| match arg.default.as_deref() {
                                        Some(ast::Expr::Name(n))
                                            if n.id.starts_with("@default:") =>
                                        {
                                            Some((
                                                n.id.to_string(),
                                                n.id.rsplit(':').next().unwrap().to_owned(),
                                            ))
                                        }
                                        _ => None,
                                    })
                                    .collect(),
                            ),
                        ))
                    }
                    ast::Stmt::Pass(_) => {}
                    ast::Stmt::Expr(e)
                        if idx == 0
                            && matches!(e.value.as_ref(),ast::Expr::Constant(k) if matches!(k.value,ast::Constant::Str(_))) =>
                    {
                        fields.push(("__doc__".into(), expression(&e.value, scope)?))
                    }
                    ast::Stmt::Assign(a) => {
                        let [ast::Expr::Name(key)] = a.targets.as_slice() else {
                            return Err(diagnostic(s, "requires a named class field"));
                        };
                        if key.id.as_str().starts_with("__")
                            && !(key.id.ends_with("__") && supported_method_name(key.id.as_str()))
                            && !matches!(key.id.as_str(), "__slots__" | "__module__")
                        {
                            return Err(diagnostic(s, "special class fields are unsupported"));
                        }
                        fields.push((key.id.to_string(), expression(&a.value, scope)?));
                    }
                    _ => {
                        return Err(diagnostic(
                            s,
                            "class body requires method or descriptor support",
                        ))
                    }
                }
            }
            let slot = c.name.to_string();
            scope.locals.insert(slot.clone());
            let mut class = Expr::Class(
                slot.trim_start_matches("@class:").into(),
                fields,
                Box::new(match c.bases.as_slice() {
                    [ast::Expr::Name(n)] if n.id.as_str().starts_with("@exc:") => {
                        Expr::BuiltinType(n.id.as_str()[5..].into())
                    }
                    [ast::Expr::Name(n)]
                        if matches!(n.id.as_str(), "@builtin.list" | "@builtin.object") =>
                    {
                        Expr::BuiltinType(n.id.as_str()[9..].into())
                    }
                    [ast::Expr::Name(n)] => Expr::Global(n.id.to_string()),
                    [ast::Expr::Name(first), ast::Expr::Name(second)]
                        if scope.exception_classes.contains(&slot) =>
                    {
                        Expr::Tuple(vec![
                            if let Some(base) = first.id.strip_prefix("@exc:") {
                                Expr::BuiltinType(base.into())
                            } else {
                                Expr::Global(first.id.to_string())
                            },
                            Expr::BuiltinType(second.id.as_str()[5..].into()),
                        ])
                    }
                    bases if bases.len() > 1 => Expr::Tuple(
                        bases
                            .iter()
                            .map(|base| expression(base, scope))
                            .collect::<Result<_, _>>()?,
                    ),
                    _ => Expr::BuiltinType("object".into()),
                }),
            );
            // Direct constructors use the statically known class layout. A
            // decorator returning a replacement object needs dynamic construction.
            for decorator in c.decorator_list.iter().rev() {
                if !matches!(decorator, ast::Expr::Name(n) if n.id.as_str() == crate::linker::symbol("functools", "total_ordering"))
                {
                    return Err(diagnostic(
                        decorator,
                        "class decorator may replace its class",
                    ));
                }
                class = Expr::PackedCall(
                    Box::new(expression(decorator, scope)?),
                    vec![CallArgument::Positional(class)],
                );
            }
            Ok(Stmt::SetGlobal(slot, class))
        }
        ast::Stmt::While(w) if w.orelse.is_empty() => {
            let test = condition(&w.test, scope)?;
            let mut inside = scope.clone();
            inside.in_loop = true;
            inside.break_label = None;
            Ok(Stmt::While(test, block(&w.body, &mut inside, in_function)?))
        }
        ast::Stmt::Break(_) if scope.in_loop => Ok(Stmt::Break(scope.break_label)),
        ast::Stmt::Continue(_) if scope.in_loop => Ok(Stmt::Continue),
        ast::Stmt::Raise(r) if scope.handling && r.exc.is_none() && r.cause.is_none() => {
            Ok(Stmt::Reraise)
        }
        ast::Stmt::Raise(r)
            if r.cause.is_none()
                || matches!(r.cause.as_deref(), Some(ast::Expr::Constant(c)) if c.value == ast::Constant::None) =>
        {
            if let Some(ast::Expr::Call(c)) = r.exc.as_deref() {
                if let ast::Expr::Name(n) = c.func.as_ref() {
                    if scope.exception_classes.contains(n.id.as_str())
                        || n.id.as_str() == "@builtin.SystemExit"
                    {
                        return Ok(Stmt::RaiseInstance(expression(
                            r.exc.as_deref().unwrap(),
                            scope,
                        )?));
                    }
                    if matches!(
                        n.id.as_str(),
                        "@exc:ValueError"
                            | "@exc:NameError"
                            | "@exc:TypeError"
                            | "@exc:KeyError"
                            | "@exc:RuntimeError"
                    ) && c.keywords.is_empty()
                        && c.args.len() == 1
                    {
                        return Ok(Stmt::Raise(
                            n.id.as_str()[5..].into(),
                            expression(&c.args[0], scope)?,
                        ));
                    }
                }
            }
            if let Some(ast::Expr::Name(n)) = r.exc.as_deref() {
                let value = if let Some(kind) =
                    n.id.as_str().strip_prefix("@exc:").or_else(|| {
                        (n.id.as_str() == "@builtin.SystemExit").then_some("SystemExit")
                    }) {
                    Expr::NewException(Box::new(Expr::BuiltinType(kind.into())), vec![])
                } else {
                    expression(r.exc.as_deref().unwrap(), scope)?
                };
                return Ok(Stmt::RaiseInstance(value));
            }
            let operand = r
                .exc
                .as_deref()
                .ok_or_else(|| diagnostic(node, "bare raise requires an active exception"))?;
            Ok(Stmt::RaiseInstance(expression(operand, scope)?))
        }
        ast::Stmt::With(w) if in_function && w.items.len() == 1 => {
            let item = &w.items[0];
            if item.optional_vars.is_none() {
                let context = expression(&item.context_expr, scope)?;
                let mut inside = scope.clone();
                inside.in_loop = false;
                inside.break_label = None;
                let body = block(&w.body, &mut inside, true)?;
                if !body.iter().all(stays_in_finally_region) {
                    return Err(diagnostic(
                        node,
                        "return or yield across an unnamed with block is unsupported",
                    ));
                }
                scope.locals.extend(inside.locals);
                return Ok(Stmt::WithLock(context, body));
            }
            let Some(ast::Expr::Name(name)) = item.optional_vars.as_deref() else {
                return Err(diagnostic(node, "with requires a local file binding"));
            };
            let context = expression(&item.context_expr, scope)?;
            scope.locals.insert(name.id.to_string());
            Ok(Stmt::WithFile(
                name.id.to_string(),
                context,
                block(&w.body, scope, true)?,
            ))
        }
        ast::Stmt::Try(t) if in_function && t.handlers.is_empty() && !t.finalbody.is_empty() => {
            let mut inside = scope.clone();
            inside.in_loop = false;
            inside.break_label = None;
            let protected = block(&t.body, &mut inside, true)?;
            if !protected.iter().all(stays_in_finally_region) {
                return Err(diagnostic(
                    node,
                    "return or yield across try/finally is unsupported",
                ));
            }
            let mut cleanup = scope.clone();
            cleanup.locals.extend(inside.locals.iter().cloned());
            cleanup.handling = true;
            let finalbody = block(&t.finalbody, &mut cleanup, true)?;
            scope.locals.extend(cleanup.locals);
            Ok(Stmt::TryFinally(protected, finalbody))
        }
        ast::Stmt::Try(t)
            if (in_function
                || matches!(t.body.as_slice(), [ast::Stmt::Assign(_)])
                || matches!(t.body.as_slice(), [ast::Stmt::Raise(_)])
                || matches!(t.body.as_slice(), [ast::Stmt::Assign(a), ..] if matches!(a.value.as_ref(),ast::Expr::Name(n) if n.id.starts_with("@load-module:"))))
                && t.finalbody.is_empty()
                && !t.handlers.is_empty() =>
        {
            let mut success = scope.clone();
            let mut protected = block(&t.body, &mut success, in_function)?;
            let mut returning = None;
            if matches!(protected.last(), Some(Stmt::Return(_))) {
                let Some(Stmt::Return(v)) = protected.pop() else {
                    unreachable!()
                };
                let target = format!("@try_return_{}", u32::from(t.range.start()));
                protected.push(Stmt::Assign(target.clone(), v));
                returning = Some(target);
            }
            // This region becomes a fallible Rust closure. Nonlocal Python
            // control flow must never accidentally return from that closure.
            fn falls_through(s: &Stmt) -> bool {
                match s {
                    Stmt::Try(body, handlers, otherwise) => body
                        .iter()
                        .chain(handlers.iter().flat_map(|h| &h.body))
                        .chain(otherwise)
                        .all(falls_through),
                    Stmt::TryFinally(body, cleanup) => {
                        body.iter().chain(cleanup).all(falls_through)
                    }
                    Stmt::If(_, a, b) => a.iter().chain(b).all(falls_through),
                    Stmt::ForRange(_, _, body, _)
                    | Stmt::For(_, _, body, _)
                    | Stmt::ForUnpack(_, _, body, _)
                    | Stmt::While(_, body)
                    | Stmt::WithLock(_, body)
                    | Stmt::WithFile(_, _, body) => body.iter().all(falls_through),
                    Stmt::Assign(..)
                    | Stmt::SetGlobal(..)
                    | Stmt::Nested(_)
                    | Stmt::Print(_)
                    | Stmt::Initialize(_)
                    | Stmt::Discard(_)
                    | Stmt::WeakCallbacks
                    | Stmt::FrameLine(_)
                    | Stmt::Pass
                    | Stmt::SetField(..)
                    | Stmt::AddToField(..)
                    | Stmt::StoreItem(..)
                    | Stmt::StoreSlice(..)
                    | Stmt::Raise(..)
                    | Stmt::RaiseInstance(_)
                    | Stmt::Reraise
                    | Stmt::Unpack(..)
                    | Stmt::Assert(..) => true,
                    _ => false,
                }
            }
            if !protected.iter().all(falls_through) {
                return Err(diagnostic(
                    node,
                    "unsupported transfer of control in try body",
                ));
            }
            let mut handlers = Vec::new();
            let mut exits = Vec::new();
            for ast::ExceptHandler::ExceptHandler(h) in &t.handlers {
                let types = match h.type_.as_deref() {
                    Some(ast::Expr::Tuple(t)) => t.elts.as_slice(),
                    Some(e) => std::slice::from_ref(e),
                    None => return Err(diagnostic(node, "requires named exception type")),
                };
                let kinds = types
                    .iter()
                    .map(|e| {
                        let ast::Expr::Name(n) = e else {
                            return Err(diagnostic(e, "unsupported except clause"));
                        };
                        match n.id.as_str() {
                            "@exc:ValueError"
                            | "@exc:NameError"
                            | "@exc:RuntimeError"
                            | "@exc:TypeError"
                            | "@exc:AttributeError"
                            | "@builtin.BaseException"
                            | "@builtin.SystemExit"
                            | "@builtin.Exception"
                            | "@builtin.UserWarning"
                            | "@builtin.ResourceWarning"
                            | "@builtin.Warning"
                            | "@builtin.DeprecationWarning"
                            | "@exc:StopAsyncIteration"
                            | "@exc:StopIteration"
                            | "@exc:InterruptedError"
                            | "@exc:ChildProcessError"
                            | "@exc:OSError"
                            | "@exc:EOFError"
                            | "@exc:ModuleNotFoundError"
                            | "@exc:ArithmeticError"
                            | "@exc:OverflowError"
                            | "@exc:ImportError"
                            | "@exc:IndexError"
                            | "@exc:LookupError"
                            | "@exc:KeyError"
                            | "@exc:UnicodeError"
                            | "@exc:sqlite3.DatabaseError"
                            | "@exc:sqlite3.IntegrityError"
                            | "@exc:sqlite3.OperationalError"
                            | "@exc:UnicodeDecodeError" => {
                                Ok(n.id.as_str().split_once([':', '.']).unwrap().1.to_owned())
                            }
                            slot if scope.exception_classes.contains(slot) => Ok(slot.to_owned()),
                            _ => Err(diagnostic(e, "unsupported except clause")),
                        }
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let mut failure = scope.clone();
                failure.handling = true;
                let alias = h.name.as_ref().map(ToString::to_string);
                failure.locals.extend(alias.iter().cloned());
                let mut caught = block(&h.body, &mut failure, in_function)?;
                if scope.execution_frames {
                    if let Some(lines) = &scope.line_starts {
                        caught.insert(
                            0,
                            Stmt::FrameLine(
                                lines.partition_point(|n| *n <= usize::from(h.range.start())),
                            ),
                        );
                    }
                }
                if let Some(alias) = &alias {
                    failure.locals.remove(alias);
                }
                if !caught.last().is_some_and(returns) {
                    exits.push(failure.locals);
                }
                handlers.push(ExceptionHandler {
                    kinds,
                    alias: alias.map(|n| (n, in_function)),
                    body: caught,
                });
            }
            let ok = if let Some(target) = returning {
                vec![Stmt::Return(Expr::Local(target.clone()))]
            } else {
                block(&t.orelse, &mut success, in_function)?
            };
            if !ok.last().is_some_and(returns) {
                exits.push(success.locals);
            }
            if let Some(mut common) = exits.pop() {
                common.retain(|name| exits.iter().all(|path| path.contains(name)));
                scope.locals = common;
            }
            Ok(Stmt::Try(protected, handlers, ok))
        }
        ast::Stmt::Assert(a) => Ok(Stmt::Assert(
            condition(&a.test, scope)?,
            a.msg.as_deref().map(|v| expression(v, scope)).transpose()?,
        )),
        ast::Stmt::For(f) => {
            let label = (!f.orelse.is_empty()).then(|| usize::from(f.range.start()));
            let iteration = lower_for(f, scope, in_function, label)?;
            match label {
                Some(label) => Ok(Stmt::LoopElse(
                    label,
                    Box::new(iteration),
                    block(&f.orelse, scope, in_function)?,
                )),
                None => Ok(iteration),
            }
        }
        ast::Stmt::Delete(d) => {
            if let [ast::Expr::Attribute(a)] = d.targets.as_slice() {
                if a.attr.as_str() == "cell_contents" {
                    return Ok(Stmt::ClearCell(expression(&a.value, scope)?));
                }
            }
            if let [ast::Expr::Subscript(s)] = d.targets.as_slice() {
                if let ast::Expr::Slice(slice) = s.slice.as_ref() {
                    if slice.step.is_some() {
                        return Err(diagnostic(slice, "extended slice deletion is unsupported"));
                    }
                    let bound = |v: Option<&ast::Expr>| {
                        v.map(|e| expression(e, scope))
                            .transpose()
                            .map(|e| e.unwrap_or(Expr::None))
                    };
                    return Ok(Stmt::StoreSlice(
                        expression(&s.value, scope)?,
                        bound(slice.lower.as_deref())?,
                        bound(slice.upper.as_deref())?,
                        Expr::Tuple(vec![]),
                    ));
                }
                return Ok(Stmt::DeleteItem(
                    expression(&s.value, scope)?,
                    expression(&s.slice, scope)?,
                ));
            }
            let mut names = Vec::new();
            for t in &d.targets {
                let name = writable(t, scope)?;
                scope.locals.remove(&name);
                names.push(name);
            }
            Ok(Stmt::Delete(names, in_function))
        }
        ast::Stmt::AugAssign(a) => {
            if let ast::Expr::Attribute(field) = a.target.as_ref() {
                if matches!(a.op, ast::Operator::Add) {
                    return Ok(Stmt::AddToField(
                        expression(&field.value, scope)?,
                        field.attr.to_string(),
                        expression(&a.value, scope)?,
                    ));
                }
            }
            if let ast::Expr::Subscript(s) = a.target.as_ref() {
                if matches!(a.op, ast::Operator::Mult) {
                    return Ok(Stmt::StoreItem(
                        expression(&s.value, scope)?,
                        expression(&s.slice, scope)?,
                        expression(&a.value, scope)?,
                        true,
                    ));
                }
            }
            let global = match a.target.as_ref() {
                ast::Expr::Name(n) if scope.declared_globals.contains(n.id.as_str()) => {
                    Some(crate::linker::symbol(&scope.module, n.id.as_str()))
                }
                _ => None,
            };
            let name = match &global {
                Some(name) => name.clone(),
                None => writable(&a.target, scope)?,
            };
            let left = Box::new(expression(&a.target, scope)?);
            let right = Box::new(expression(&a.value, scope)?);
            let value = match a.op {
                ast::Operator::Add => Expr::AugAdd(left, right),
                ast::Operator::Sub => Expr::Subtract(left, right),
                ast::Operator::Mod => Expr::Remainder(left, right),
                ast::Operator::BitOr => Expr::IntegerOp(left, "|".into(), right),
                ast::Operator::Mult => Expr::IntegerOp(left, "*".into(), right),
                ast::Operator::FloorDiv => Expr::IntegerOp(left, "//".into(), right),
                _ => return Err(diagnostic(node, "unsupported augmented assignment")),
            };
            if global.is_some() {
                return Ok(Stmt::SetGlobal(name, value));
            }
            scope.locals.insert(name.clone());
            Ok(if in_function {
                Stmt::Assign(name, value)
            } else {
                Stmt::SetGlobal(name, value)
            })
        }
        ast::Stmt::Pass(_) => Ok(Stmt::Pass),
        ast::Stmt::If(i) => {
            let test = condition(&i.test, scope)?;
            let mut yes_scope = scope.clone();
            let mut no_scope = scope.clone();
            let yes = block(&i.body, &mut yes_scope, in_function)?;
            let no = block(&i.orelse, &mut no_scope, in_function)?;
            scope.locals = if yes.last().is_some_and(returns) {
                no_scope.locals
            } else if no.last().is_some_and(returns) {
                yes_scope.locals
            } else {
                yes_scope
                    .locals
                    .intersection(&no_scope.locals)
                    .cloned()
                    .collect()
            };
            Ok(Stmt::If(test, yes, no))
        }
        ast::Stmt::Assign(a) if a.targets.len() == 1 => {
            if let ast::Expr::Attribute(field) = &a.targets[0] {
                if matches!(field.value.as_ref(),ast::Expr::Name(n) if n.id.as_str().starts_with("@class:"))
                    && !field.attr.as_str().starts_with("__")
                {
                    return Ok(Stmt::SetClass(
                        expression(&field.value, scope)?,
                        field.attr.to_string(),
                        expression(&a.value, scope)?,
                    ));
                }
            }
            if let ast::Expr::Attribute(field) = &a.targets[0] {
                return Ok(Stmt::SetField(
                    expression(&field.value, scope)?,
                    field.attr.to_string(),
                    expression(&a.value, scope)?,
                ));
            }
            if let ast::Expr::Subscript(s) = &a.targets[0] {
                if let ast::Expr::Slice(slice) = s.slice.as_ref() {
                    if slice.step.is_some() {
                        return Err(diagnostic(
                            slice,
                            "extended slice assignment is unsupported",
                        ));
                    }
                    let bound = |v: Option<&ast::Expr>| {
                        v.map(|e| expression(e, scope))
                            .transpose()
                            .map(|v| v.unwrap_or(Expr::None))
                    };
                    return Ok(Stmt::StoreSlice(
                        expression(&s.value, scope)?,
                        bound(slice.lower.as_deref())?,
                        bound(slice.upper.as_deref())?,
                        expression(&a.value, scope)?,
                    ));
                }
                return Ok(Stmt::StoreItem(
                    expression(&s.value, scope)?,
                    expression(&s.slice, scope)?,
                    expression(&a.value, scope)?,
                    false,
                ));
            }
            if let ast::Expr::Tuple(t) = &a.targets[0] {
                let value = expression(&a.value, scope)?;
                if t.elts.iter().all(
                    |e| matches!(e,ast::Expr::Attribute(a) if !a.attr.as_str().starts_with("__")),
                ) {
                    let fields = t
                        .elts
                        .iter()
                        .map(|e| {
                            let ast::Expr::Attribute(a) = e else {
                                unreachable!()
                            };
                            Ok((expression(&a.value, scope)?, a.attr.to_string()))
                        })
                        .collect::<Result<_, String>>()?;
                    return Ok(Stmt::UnpackFields(fields, value));
                }
                let names: Vec<_> = t
                    .elts
                    .iter()
                    .map(|e| writable(e, scope))
                    .collect::<Result<_, _>>()?;
                scope.locals.extend(names.iter().cloned());
                return Ok(Stmt::Unpack(names, value, in_function));
            }
            if let ast::Expr::Name(n) = &a.targets[0] {
                let name = n.id.to_string();
                if scope.declared_globals.contains(&name) {
                    return Ok(Stmt::SetGlobal(
                        crate::linker::symbol(&scope.module, &name),
                        expression(&a.value, scope)?,
                    ));
                }
                if matches!(name.as_str(), "print" | "str" | "len" | "divmod")
                    || scope.functions.contains_key(&name)
                {
                    return Err(diagnostic(
                        node,
                        "rebinding builtins or function names is unsupported",
                    ));
                }
                let value = expression(&a.value, scope)?;
                scope.locals.insert(name.clone());
                return Ok(if in_function {
                    Stmt::Assign(name, value)
                } else {
                    Stmt::SetGlobal(name, value)
                });
            }
            Err(diagnostic(node, "assignment requires one local name"))
        }
        ast::Stmt::Expr(e)
            if in_function && matches!(e.value.as_ref(), ast::Expr::YieldFrom(_)) =>
        {
            let ast::Expr::YieldFrom(y) = e.value.as_ref() else {
                unreachable!()
            };
            Ok(Stmt::YieldFrom(expression(&y.value, scope)?))
        }
        ast::Stmt::Expr(e) if in_function && matches!(e.value.as_ref(), ast::Expr::Yield(_)) => {
            let ast::Expr::Yield(y) = e.value.as_ref() else {
                unreachable!()
            };
            Ok(Stmt::Yield(
                y.value
                    .as_deref()
                    .map(|v| expression(v, scope))
                    .transpose()?
                    .unwrap_or(Expr::None),
            ))
        }
        ast::Stmt::Expr(e) => {
            if let ast::Expr::Call(c) = e.value.as_ref() {
                if matches!(c.func.as_ref(), ast::Expr::Name(n) if n.id.as_str() == "print")
                    && c.args.len() == 1
                    && c.keywords.is_empty()
                {
                    return Ok(Stmt::Print(expression(&c.args[0], scope)?));
                }
            }
            // Dropped values still execute their side effects.
            Ok(Stmt::Discard(expression(&e.value, scope)?))
        }
        ast::Stmt::Return(r) if in_function => Ok(Stmt::Return(match r.value.as_deref() {
            Some(value) => expression(value, scope)?,
            None => Expr::None,
        })),
        _ => {
            let debug = format!("{node:?}");
            Err(diagnostic(
                node,
                &format!(
                    "unsupported {} statement",
                    debug.split('(').next().unwrap_or("unknown")
                ),
            ))
        }
    }
}

pub struct Origin {
    pub module: String,
    pub path: String,
}

impl Origin {
    pub fn new(module: &str, path: impl ToString) -> Self {
        Self {
            module: module.into(),
            path: path.to_string(),
        }
    }
}

pub fn lower(suite: &[ast::Stmt]) -> Result<Module, Vec<String>> {
    lower_named(
        suite,
        &[],
        false,
        false,
        false,
        &BTreeSet::new(),
        &BTreeSet::new(),
    )
}

pub fn lower_named(
    suite: &[ast::Stmt],
    origins: &[Origin],
    trace_frames: bool,
    execution_frames: bool,
    weak_callbacks: bool,
    local_from_slots: &BTreeSet<String>,
    global_import_slots: &BTreeSet<String>,
) -> Result<Module, Vec<String>> {
    let mut module = Module::default();
    let mut scope = Scope {
        globals: assigned_names(suite),
        ..Scope::default()
    };
    scope.globals.extend(global_import_slots.iter().cloned());
    // Callable attributes on first-class linked source modules use the same
    // lookup-and-bind dispatch as methods on instances.
    for stmt in suite {
        if let ast::Stmt::FunctionDef(f) = stmt {
            if let Some((_, member)) = f
                .name
                .as_str()
                .strip_prefix("__pyr_")
                .and_then(|s| s.split_once('_'))
            {
                scope.module_callables.insert(member.into());
            }
        }
    }

    let mut plain_classes = BTreeSet::new();
    for stmt in suite {
        if let ast::Stmt::ClassDef(c) = stmt {
            let parent = match c.bases.as_slice() {
                [ast::Expr::Name(n)] => scope.constructors.get(n.id.as_str()).cloned(),
                _ => None,
            };
            let list_base =
                matches!(c.bases.as_slice(),[ast::Expr::Name(n)] if n.id.as_str()=="@builtin.list");
            let object_base = matches!(c.bases.as_slice(),[ast::Expr::Name(n)] if n.id.as_str()=="@builtin.object");
            let plain_bases = c.bases.iter().all(|base| {
                matches!(base, ast::Expr::Name(n)
                if n.id.as_str()=="@builtin.object" || plain_classes.contains(n.id.as_str()))
            });
            let multiple = c.bases.len() > 1 && plain_bases;
            if plain_bases && !assigned_names(&c.body).contains("__slots__") {
                plain_classes.insert(c.name.to_string());
            }
            if multiple {
                scope.flexible.insert(c.name.to_string());
            }
            if c.bases.is_empty() || parent.is_some() || list_base || object_base || multiple {
                let mut init = None;
                for stmt in &c.body {
                    if let ast::Stmt::FunctionDef(f) = stmt {
                        if f.name.as_str() == "__init__" {
                            if init.is_some() {
                                return Err(vec![diagnostic(
                                    f,
                                    "multiple constructor definitions are unsupported",
                                )]);
                            }
                            if has_flexible_parameters(f) {
                                scope
                                    .flexible
                                    .insert(method_slot(c.name.as_str(), "__init__"));
                            }
                            let (required, defaults) = arity(f);
                            init = Some((
                                method_slot(c.name.as_str(), "__init__"),
                                required,
                                defaults,
                            ));
                        } else if method_kind(f).is_some() {
                            scope.methods.insert(crate::private_names::key(
                                c.name.as_str(),
                                f.name.as_str(),
                            ));
                        }
                    }
                }
                let constructor = init.or(parent.flatten());
                if constructor.is_none()
                    && (list_base
                        || matches!(c.bases.as_slice(),[ast::Expr::Name(n)] if scope.flexible.contains(n.id.as_str())))
                {
                    scope.flexible.insert(c.name.to_string());
                }
                if constructor
                    .as_ref()
                    .is_some_and(|(slot, _, _)| scope.flexible.contains(slot))
                {
                    scope.flexible.insert(c.name.to_string());
                }
                scope.constructors.insert(c.name.to_string(), constructor);
            }
            // Secondary ValueError has the base exception layout. Other native
            // exception pairs can have incompatible C instance layouts.
            if matches!(c.bases.as_slice(), [ast::Expr::Name(n)] if n.id.as_str().starts_with("@exc:") || scope.exception_classes.contains(n.id.as_str()))
                || matches!(c.bases.as_slice(), [ast::Expr::Name(first), ast::Expr::Name(extra)] if (scope.exception_classes.contains(first.id.as_str()) || first.id.as_str()=="@exc:OSError") && extra.id.as_str()=="@exc:ValueError")
            {
                scope.exception_classes.insert(c.name.to_string());
            }
        }
    }
    let mut errors = Vec::new();
    module.trace_frames = trace_frames;
    module.execution_frames = execution_frames;
    scope.execution_frames = execution_frames;
    scope.weak_callbacks = weak_callbacks;
    let mut locations = BTreeMap::new();
    for (index, node) in suite.iter().enumerate() {
        let owner = origins.get(index).map_or("__main__", |o| o.module.as_str());
        scope.module = owner.to_owned();
        if module.trace_frames || execution_frames {
            if let Some(origin) = origins.get(index) {
                scope.line_starts = if matches!(owner, "tracemalloc" | "linecache") {
                    None
                } else {
                    locations
                        .entry(origin.path.clone())
                        .or_insert_with(|| {
                            std::fs::read(&origin.path).ok().map(|data| {
                                let starts = std::iter::once(0)
                                    .chain(
                                        data.iter()
                                            .enumerate()
                                            .filter_map(|(i, b)| (*b == b'\n').then_some(i + 1)),
                                    )
                                    .collect::<Vec<_>>();
                                std::rc::Rc::new(starts)
                            })
                        })
                        .clone()
                };
            }
        }
        if let ast::Stmt::ClassDef(c) = node {
            if let (Some(lines), Some(origin), Some(class)) = (
                &scope.line_starts,
                origins.get(index),
                c.name.as_str().strip_prefix("@class:"),
            ) {
                let offset = c
                    .decorator_list
                    .first()
                    .map_or(c.range.start(), |e| e.range().start());
                let first = lines.partition_point(|i| *i <= usize::from(offset));
                module
                    .class_locations
                    .insert(class.to_owned(), (origin.path.clone(), first));
            }
            if scope.constructors.contains_key(c.name.as_str()) {
                for member in &c.body {
                    if let ast::Stmt::FunctionDef(f) = member {
                        if let Some(kind) = method_kind(f) {
                            let mut method = f.clone();
                            let getter = method_slot(c.name.as_str(), f.name.as_str());
                            let slot = if kind == "property_setter" {
                                let setter = format!("{getter}:setter");
                                module.property_setters.insert(getter, setter.clone());
                                setter
                            } else {
                                getter
                            };
                            method.name = slot.clone().into();
                            method.decorator_list.retain(|d| matches!(d,ast::Expr::Name(n) if n.id.as_str()=="@coroutine-body"));
                            if kind != "staticmethod"
                                && method.args.posonlyargs.is_empty()
                                && method.args.args.is_empty()
                            {
                                errors.push(diagnostic(f, "method requires receiver"))
                            }
                            if module.functions.iter().any(|func| func.name == slot) {
                                errors.push(diagnostic(f, "duplicate method definition"));
                                continue;
                            }
                            let mut method_scope = scope.clone();
                            if let Some(first) =
                                f.args.posonlyargs.iter().chain(&f.args.args).next()
                            {
                                method_scope.method_context =
                                    Some((c.name.to_string(), first.def.arg.to_string()));
                            }
                            let class_name = c.name.as_str().rsplit('.').next().unwrap();
                            let qualname = format!("{class_name}.{}", f.name);
                            match function(&method, &method_scope, owner, qualname) {
                                Ok(compiled) => module.functions.push(compiled),
                                Err(e) => errors.push(e),
                            }
                        }
                    }
                }
            }
        }
        let result = if let ast::Stmt::FunctionDef(f) = node {
            // No executable statement can run between adjacent definitions.
            let mut definition_scope = scope.clone();
            for next in &suite[index + 1..] {
                let ast::Stmt::FunctionDef(next) = next else {
                    break;
                };
                if has_flexible_parameters(next) {
                    definition_scope.flexible.insert(next.name.to_string());
                }
                definition_scope
                    .functions
                    .insert(next.name.to_string(), arity(next));
            }
            let name = f.name.as_str();
            let qualname = name
                .strip_prefix("__pyr_")
                .and_then(|s| s.split_once('_'))
                .map_or(name, |(_, s)| s);
            let qualname = qualname
                .strip_prefix("$guard_")
                .and_then(|rest| rest.split_once('_'))
                .map_or(qualname, |(_, name)| name);
            let qualname = qualname
                .strip_prefix("$decorated_")
                .and_then(|s| s.split_once('_'))
                .map_or(qualname, |(_, s)| s);
            let qualname = qualname.strip_prefix("$definition_").unwrap_or(qualname);
            function(f, &definition_scope, owner, qualname.into()).map(|function| {
                if has_flexible_parameters(f) {
                    scope.flexible.insert(function.name.clone());
                }
                scope.functions.insert(function.name.clone(), arity(f));
                if local_from_slots.contains(name) {
                    let init = if let Some(owner) =
                        origins.get(index).filter(|o| o.module != "__main__")
                    {
                        module.initializers.entry(owner.module.clone()).or_default()
                    } else {
                        &mut module.body
                    };
                    init.push(Stmt::SetGlobal(
                        name.into(),
                        Expr::FunctionValue(name.into(), qualname.into()),
                    ));
                    scope.globals.insert(name.into());
                }
                module.functions.push(function);
            })
        } else {
            statement(node, &mut scope, false).map(|s| {
                let line = scope
                    .line_starts
                    .as_ref()
                    .filter(|_| execution_frames)
                    .map(|lines| {
                        Stmt::FrameLine(
                            lines.partition_point(|n| *n <= usize::from(node.range().start())),
                        )
                    });
                if let Some(owner) = origins.get(index).filter(|o| o.module != "__main__") {
                    let init = module.initializers.entry(owner.module.clone()).or_default();
                    if weak_callbacks {
                        init.push(Stmt::WeakCallbacks);
                    }
                    init.extend(line);
                    init.push(s);
                } else {
                    if weak_callbacks {
                        module.body.push(Stmt::WeakCallbacks);
                    }
                    module.body.extend(line);
                    module.body.push(s);
                }
            })
        };
        if let Err(error) = result {
            errors.push(match origins.get(index) {
                Some(origin) => format!("{}: {error}", origin.path),
                None => error,
            });
        }
    }
    if errors.is_empty() {
        module.uses_decimal_digits = scope.uses_decimal_digits.get();
        Ok(module)
    } else {
        Err(errors)
    }
}

fn arity(f: &ast::StmtFunctionDef) -> (usize, Vec<ast::Expr>) {
    let params = f.args.posonlyargs.iter().chain(&f.args.args);
    (
        params.clone().filter(|a| a.default.is_none()).count(),
        params
            .filter_map(|a| a.default.as_deref().cloned())
            .collect(),
    )
}

fn function(
    f: &ast::StmtFunctionDef,
    outer: &Scope,
    module: &str,
    qualname: String,
) -> Result<Function, String> {
    let fail = |message: &str| diagnostic(f, message);
    let name = f.name.to_string();
    if matches!(name.as_str(), "print" | "str" | "len" | "divmod")
        || (!outer.in_function
            && (outer.functions.contains_key(&name)
                || outer.locals.contains(&name)
                || outer.globals.contains(&name)))
    {
        return Err(fail("function rebinding is unsupported"));
    }
    let coroutine = matches!(f.decorator_list.as_slice(),[ast::Expr::Name(n)] if n.id.as_str()=="@coroutine-body");
    let cache_size = match f.decorator_list.as_slice() {
        _ if coroutine => None,
        [] => None,
        [ast::Expr::Name(n)] if n.id.as_str() == "@functools.lru_cache" => Some(128),
        [ast::Expr::Call(c)] if matches!(c.func.as_ref(),ast::Expr::Name(n) if n.id.as_str()=="@functools.lru_cache") =>
        {
            let size = match (c.args.as_slice(), c.keywords.as_slice()) {
                ([], []) => None,
                ([arg], []) => Some(arg),
                ([], [kw]) if kw.arg.as_ref().is_some_and(|a| a.as_str() == "maxsize") => {
                    Some(&kw.value)
                }
                _ => return Err(fail("lru_cache requires a literal maxsize")),
            };
            Some(match size {
                None => 128,
                Some(ast::Expr::Constant(c)) => match &c.value {
                    ast::Constant::Int(n) => n
                        .to_string()
                        .parse()
                        .map_err(|_| fail("invalid lru_cache maxsize"))?,
                    ast::Constant::None => usize::MAX,
                    _ => return Err(fail("lru_cache requires integer or None")),
                },
                _ => return Err(fail("lru_cache requires a literal maxsize")),
            })
        }
        _ => return Err(fail("unsupported function decorator")),
    };
    if !f.type_params.is_empty() || !supported_annotation(f.returns.as_deref()) {
        return Err(fail(
            "functions require supported optional annotations, and no decorators",
        ));
    }
    let mut scope = Scope {
        uses_decimal_digits: outer.uses_decimal_digits.clone(),
        line_starts: outer.line_starts.clone(),
        execution_frames: outer.execution_frames,
        weak_callbacks: outer.weak_callbacks,
        constructors: outer.constructors.clone(),
        method_context: outer.method_context.clone(),
        methods: outer.methods.clone(),
        module_callables: outer.module_callables.clone(),
        flexible: outer.flexible.clone(),
        exception_classes: outer.exception_classes.clone(),
        functions: outer.functions.clone(),
        globals: outer.globals.clone(),
        coroutine,
        in_function: true,
        ..Scope::default()
    };
    if !outer.in_function && f.name.starts_with("__pyr_") {
        scope.functions.insert(name.clone(), arity(f));
        if has_flexible_parameters(f) {
            scope.flexible.insert(name.clone());
        }
    }
    scope.module = module.to_owned();
    scope.qualname = qualname.clone();
    for stmt in &f.body {
        if let ast::Stmt::Global(decl) = stmt {
            scope
                .declared_globals
                .extend(decl.names.iter().map(|n| n.to_string()));
        }
    }
    if outer.in_function {
        let names = crate::closure_scope::Names::function(f);
        scope.captures = names
            .reads
            .into_iter()
            .filter(|n| outer.lexical.contains(n) || outer.locals.contains(n))
            .collect();
        if !names.nonlocal.is_subset(&scope.captures) {
            return Err(fail("no binding for nonlocal variable"));
        }
        scope.locals.extend(scope.captures.iter().cloned());
        for n in &scope.captures {
            scope.functions.remove(n);
        }
    }
    let mut params = Vec::new();
    let mut defaults = Vec::new();
    for arg in f
        .args
        .posonlyargs
        .iter()
        .chain(&f.args.args)
        .chain(&f.args.kwonlyargs)
    {
        let name = arg.def.arg.to_string();
        let valid_default = |v: &ast::Expr| match v {
            ast::Expr::Constant(c) => matches!(
                c.value,
                ast::Constant::None
                    | ast::Constant::Str(_)
                    | ast::Constant::Bytes(_)
                    | ast::Constant::Bool(_)
                    | ast::Constant::Int(_)
            ),
            ast::Expr::UnaryOp(u) => {
                matches!(u.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd)
                    && matches!(u.operand.as_ref(),ast::Expr::Constant(c) if matches!(c.value,ast::Constant::Int(_)))
            }
            ast::Expr::Tuple(t) => t.elts.iter().all(
                |v| matches!(v,ast::Expr::Constant(c) if matches!(c.value,ast::Constant::Str(_))),
            ),
            ast::Expr::Name(n) => {
                n.id.starts_with("@default:") || n.id.as_str() == "@builtin.Warning"
            }
            _ => false,
        };
        if (!outer.in_function && arg.default.as_deref().is_some_and(|v| !valid_default(v)))
            || !supported_annotation(arg.def.annotation.as_deref())
            || matches!(name.as_str(), "print" | "str" | "len" | "divmod")
            || scope.functions.contains_key(&name)
            || !scope.locals.insert(name.clone())
        {
            return Err(fail(
                "parameters require unique names and supported optional annotations, immutable scalar defaults and no builtin/function shadowing",
            ));
        }
        defaults.push(
            arg.default
                .as_deref()
                .map(|v| expression(v, outer))
                .transpose()?,
        );
        params.push(name);
    }
    for arg in [&f.args.vararg, &f.args.kwarg].into_iter().flatten() {
        let name = arg.arg.to_string();
        if !supported_annotation(arg.annotation.as_deref())
            || matches!(name.as_str(), "print" | "str" | "len" | "divmod")
            || !scope.locals.insert(name.clone())
        {
            return Err(fail("unsupported variadic parameter"));
        }
        params.push(name);
    }
    // Tracers commonly return their own function object as the local callback.
    if !outer.in_function && !scope.locals.contains(&name) {
        scope.own_callable = Some(name.clone());
    }
    // Python determines locals for the entire function before execution. Remove
    // shadowed function bindings even before their first assignment.
    let (conditional, local_modules) = conditional_bindings(&f.body);
    scope.local_modules = local_modules;
    scope.locals.extend(conditional.iter().cloned());
    for name in assigned_names(&f.body)
        .into_iter()
        .chain(conditional)
        .chain(crate::closure_scope::Names::function(f).bound)
    {
        scope.functions.remove(&name);
        scope.lexical.insert(name);
    }
    for global in &scope.declared_globals {
        scope.lexical.remove(global);
        scope.locals.remove(global);
        scope.captures.remove(global);
    }
    let doc = match f.body.first() {
        Some(ast::Stmt::Expr(e)) => match e.value.as_ref() {
            ast::Expr::Constant(c) => match &c.value {
                ast::Constant::Str(text) => Some(text.clone()),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    };
    let mut body = block(&f.body[usize::from(doc.is_some())..], &mut scope, true)?;
    if !body.last().is_some_and(returns) {
        body.push(Stmt::Return(Expr::None));
    }
    if contains_yield(&body) {
        if coroutine {
            let mut graph = GeneratorCode {
                coroutine: true,
                ..GeneratorCode::default()
            };
            graph.sequence(&body, 0, None).map_err(fail)?;
        } else {
            GeneratorCode::generate(&body, "", "", false).map_err(fail)?;
        }
    }
    let annotation = |v: Option<&ast::Expr>| {
        v.map(|e| match e {
            ast::Expr::Name(n) => n.id.to_string(),
            _ => "None".into(),
        })
    };
    let annotations = f
        .args
        .posonlyargs
        .iter()
        .chain(&f.args.args)
        .chain(&f.args.kwonlyargs)
        .map(|p| annotation(p.def.annotation.as_deref()))
        .chain(
            [&f.args.vararg, &f.args.kwarg]
                .into_iter()
                .flatten()
                .map(|p| annotation(p.annotation.as_deref())),
        )
        .collect();
    Ok(Function {
        coroutine,
        offset: u32::from(f.range.start()),
        first_line: outer.line_starts.as_ref().map_or(1, |lines| {
            lines.partition_point(|i| *i <= usize::from(f.range.start()))
        }),
        captures: scope.captures.into_iter().collect(),
        name,
        module: module.into(),
        qualname,
        doc,
        cache_size,
        annotations,
        return_annotation: annotation(f.returns.as_deref()),
        params,
        body,
        positional: f.args.args.len() + f.args.posonlyargs.len(),
        positional_only: f.args.posonlyargs.len(),
        defaults,
        varargs: f.args.vararg.is_some(),
        kwargs: f.args.kwarg.is_some(),
    })
}

// Encode Python identifiers instead of relying on Rust keywords or Unicode rules.
fn ident(name: &str) -> String {
    format!(
        "py_{}",
        name.as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    )
}
fn emit_packed_call(target: &Expr, args: &[CallArgument]) -> String {
    let mut code = format!(
        "{{let target={};let mut arguments=CallArgs::default();",
        emit_expr(target)
    );
    let lone_spread = matches!(args.first(), Some(CallArgument::Spread(_)))
        && !args[1..]
            .iter()
            .any(|a| matches!(a, CallArgument::Spread(_) | CallArgument::Positional(_)));
    let mut remaining = args;
    while let Some((arg, tail)) = remaining.split_first() {
        match arg {
            CallArgument::Positional(e) => {
                code.push_str(&format!("arguments.pos.push({});", emit_expr(e)))
            }
            CallArgument::Spread(e) if lone_spread => {
                code.push_str(&format!("let spread={};", emit_expr(e)))
            }
            CallArgument::Spread(e) => {
                code.push_str(&format!("arguments.extend({})?;", emit_expr(e)))
            }
            CallArgument::Mapping(e) => {
                code.push_str(&format!("arguments.merge({})?;", emit_expr(e)))
            }
            CallArgument::Keyword(..) => {
                // Evaluate a contiguous keyword group before merging it with ** mappings.
                let count = remaining
                    .iter()
                    .take_while(|a| matches!(a, CallArgument::Keyword(..)))
                    .count();
                let pairs = remaining[..count]
                    .iter()
                    .map(|a| {
                        let CallArgument::Keyword(k, e) = a else {
                            unreachable!()
                        };
                        format!("({k:?},{})", emit_expr(e))
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                code.push_str(&format!(
                    "for (key,value) in [{pairs}]{{arguments.keyword(key.into(),value)?;}}"
                ));
                remaining = &remaining[count..];
                continue;
            }
        }
        remaining = tail;
    }
    if lone_spread {
        code.push_str("arguments.extend(spread)?;");
    }
    code.push_str("target.call_packed(state,arguments)?}");
    code
}
// Share the operators between ordinary expressions and straight-line functions.
// The operand emitter can decline an expression that requires the locals table.
fn emit_arithmetic(e: &Expr, operand: impl Fn(&Expr) -> Option<String>) -> Option<String> {
    Some(match e {
        Expr::IntegerOp(a, op, b) => {
            format!("({}).integer_op({op:?}, &({}))?", operand(a)?, operand(b)?)
        }
        Expr::Subtract(a, b) => format!("({}).subtract({})?", operand(a)?, operand(b)?),
        Expr::Add(a, b) => format!("add_values(state,{},{})?", operand(a)?, operand(b)?),
        _ => return None,
    })
}

// Only lower single-assignment locals whose definitions precede every read.
// Anything that can observe a frame, capture a binding or branch uses Locals.
fn emit_direct_body(f: &Function) -> Option<String> {
    fn expr(e: &Expr, bound: &BTreeSet<&str>) -> Option<String> {
        match e {
            Expr::Local(n) if bound.contains(n.as_str()) => Some(format!("{}.clone()", ident(n))),
            Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::None | Expr::String(..) => {
                Some(emit_expr(e))
            }
            _ => emit_arithmetic(e, |arg| expr(arg, bound)),
        }
    }

    let (Stmt::Return(result), assignments) = f.body.split_last()? else {
        return None;
    };
    let mut bound: BTreeSet<_> = f.params.iter().map(String::as_str).collect();
    let mut code = String::new();
    for stmt in assignments {
        let Stmt::Assign(name, value) = stmt else {
            return None;
        };
        let rhs = expr(value, &bound)?;
        if !bound.insert(name.as_str()) {
            return None;
        }
        code.push_str(&format!("    let {} = {rhs};\n", ident(name)));
    }
    code.push_str(&format!("    return Ok({});\n", expr(result, &bound)?));
    Some(code)
}

fn emit_expr(e: &Expr) -> String {
    match e {
        Expr::ContextMissing=>"Value::Contextual(ContextValue::Missing)".into(),
        Expr::Await(value)=>format!("await_native({},state)?",emit_expr(value)),
        Expr::Codec(op,value)=>format!("codec_operation({op:?},{},state)?",emit_expr(value)),
        Expr::DelimiterPattern(pattern)=>pattern.emit(),
        Expr::GetFrame(depth)=>format!("get_frame({})?",emit_expr(depth)),
        Expr::ReadBinaryStdin=>String::from("{let mut data=Vec::new();std::io::Read::read_to_end(&mut std::io::stdin().lock(),&mut data).map_err(|e|format!(\"OSError: {e}\"))?;Value::Bytes(data)}"),
        Expr::RangeIterator(args)=>format!("Value::lazy_iterator(\"range_iterator\",Box::new(native_range(vec![{}])?.map(Ok)))",args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::LocalBind(name,value)=>format!("{{let v={};locals.insert({name:?}.into(),v.clone());v}}",emit_expr(value)),
        Expr::ToFloat(v)=>format!("to_python_float({})?",emit_expr(v)),
        Expr::SortByIndex(obj,key,field,rev)=>format!("sort_by_index({},{},{:?},{},state)?",emit_expr(obj),emit_expr(key),field,emit_expr(rev)),
        Expr::Regex(op,args) if op == "sub" => format!("regex_sub(state,{})?", args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::Regex(op,args)=>format!("regex_{}({})?",op,args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::DigitSearch(prefix,space,text)=>format!("search_digits({prefix:?},{space},{})?",emit_expr(text)),
        Expr::JsonLoads(input)=>format!("json_decode::loads({},option_env!(\"DJANGO_APP_INT_DIGITS\").and_then(|v|v.parse().ok()).unwrap_or(4300))?", emit_expr(input)),
        Expr::JsonDumps(value,opts)=>format!("Value::text(json_dumps(state,&{},vec![{}])?)",emit_expr(value),opts.iter().map(|(k,v)|format!("({k:?},{})",emit_expr(v))).collect::<Vec<_>>().join(",")),
        Expr::SqliteConnect(uri)=>format!("sqlite_query::connect({uri:?})?"),
        Expr::SqliteExecute(connection,sql,params,count)=>format!("sqlite_query::execute({}, {}, {}, {count})?",emit_expr(connection),emit_expr(sql),emit_expr(params)),
        Expr::SqliteRows(uri, writable, rowcount, sql, params)=>format!("sqlite_query::rows(Value::text({uri:?}.into()),{writable},{rowcount},{}, {})?",emit_expr(sql),emit_expr(params)),
        Expr::Stream(stderr)=>format!("Value::OutputStream({stderr},false)"),
        Expr::ReadFile(path)=>format!("read_binary_file({})?",emit_expr(path)),
        Expr::PosixEnviron=>String::from("state.posix_environ()"),
        Expr::ModuleRegistry=>String::from("state.module_registry()"),
        Expr::WarnOptions=>String::from("state.warnoptions()?"),
        Expr::SysNamespace=>String::from("state.frame_globals(\"sys\")"),
        Expr::InputStream=>String::from("Value::InputStream(false)"),
        Expr::CurrentExecutable=>String::from("Value::text(std::env::current_exe().map(|path|path.to_string_lossy().into_owned()).unwrap_or_default())"),
        Expr::Argv=>String::from("state.argv()?"),
        Expr::ReadStdin=>String::from("{let mut text=String::new();std::io::Read::read_to_string(&mut std::io::stdin().lock(),&mut text).map_err(|e|format!(\"OSError: {e}\"))?;Value::text(text)}"),
        Expr::Enum(qualified,kind,members)=>{
            let integer=matches!(kind.as_str(),"IntEnum"|"IntFlag"); let flags=kind=="IntFlag"; let string=kind=="StrEnum";
            let (module,name)=qualified.rsplit_once('.').unwrap_or(("__main__",qualified));
            let pairs=members.iter().map(|(key,value)|format!("({key:?},{value:?})")).collect::<Vec<_>>().join(",");
            format!("Value::EnumType(&EnumSpec{{string:{string},integer:{integer},flags:{flags},module:{module:?},name:{name:?},members:&[{pairs}]}})")
        }
        Expr::SliceArgs(value,args)=>format!("({}).slice_args({})?",emit_expr(value),emit_expr(args)),
        Expr::Next(value,default)=>format!("({}).next_in(state,{})?",emit_expr(value),default.as_ref().map_or_else(||"None".into(),|v|format!("Some({})",emit_expr(v)))),
        Expr::Repr(value)=>format!("Value::text(({}).python_repr(state)?)",emit_expr(value)),
        Expr::Set(items)=> format!("Value::set_display(vec![{}])?",items.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::Interpolate(parts)=>{
            let mut code=String::from("{ let mut text=String::new();");
            for (v,repr) in parts {let op=if *repr {"python_repr"}else{"python_str"};code.push_str(&format!("text.push_str(&({}).{op}(state)?);",emit_expr(v)));}
            code.push_str("Value::text(text) }"); code
        }
        Expr::List(items) => format!("Value::list(vec![{}])",items.iter().map(emit_expr).collect::<Vec<_>>().join(", ")),
        Expr::AugAdd(a,b) => format!("({}).aug_add({})?",emit_expr(a),emit_expr(b)),
        Expr::TrueDivide(a,b)=>format!("true_divide(state,{}, {})?",emit_expr(a),emit_expr(b)),
        Expr::IntegerOp(..) | Expr::Subtract(..) | Expr::Add(..) =>
            emit_arithmetic(e, |arg| Some(emit_expr(arg))).expect("arithmetic expression"),
        Expr::ParseInt(v)=>format!("({}).decimal_int(state)?",emit_expr(v)),
        Expr::AllEqual(iter,v)=>format!("Value::Bool(({}).iter_values()?.all(|item|equal(&item,&{})))",emit_expr(iter),emit_expr(v)),
        Expr::AllMap(f,iter)=>format!("Value::Bool({{let mut ok=true; for item in ({}).iter_values()? {{if !{}(state,item)?.truth() {{ok=false;break;}}}} ok}})",emit_expr(iter),ident(f)),
        Expr::BuiltinType(name)=>format!("Value::BuiltinType({name:?})"),
        Expr::IterCall(name,args)=>format!("Value::iter_call({name:?},vec![{}])?",args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::TypeOperation(name,args)=>format!("Value::type_operation({name:?},state,vec![{}])?",args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::TypeName(v)=>format!("Value::text(({}).type_name().into())",emit_expr(v)),
        Expr::NewInstance(slot,init,args)=>{
            let mut code=format!("{{let instance=({}).new_instance(state)?;",emit_expr(&Expr::Global(slot.clone())));
            if let Some(init)=init{
                let mut params=vec!["instance.clone()".to_string()];params.extend(args.iter().map(emit_expr));
                code.push_str(&format!("if !matches!({}(state,{})?,Value::None){{return Err(\"TypeError: __init__ must return None\".into())}}",ident(init),params.join(",")));
            }
            code.push_str("instance}");code
        }
        Expr::MethodDescriptor(slot,name,kind,defaults)=>{
            let mut code = String::from("{");
            for (id, member) in defaults {
                code.push_str(&format!("state.insert({id:?}.into(),{});", emit_expr(&Expr::ClassLocal(member.clone()))));
            }
            code.push_str(&format!("Value::MethodDescriptor({slot:?},{name:?},{kind:?})}}"));
            code
        } ,
        Expr::FunctionValue(slot,name)=>format!("Value::UserCallable({slot:?},{name:?},None)"),
        Expr::PackedCall(f,args)=>emit_packed_call(f,args),
        Expr::CallValue(f,args)=>format!("({}).user_call(state,vec![{}])?",emit_expr(f),args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::ObjectCall(v,name,args)=>{
            let args=args.iter().map(emit_expr).collect::<Vec<_>>().join(",");
            let copy_descriptor = name == "copy";
            let native = if matches!(name.as_str(), "startswith" | "endswith" | "find" | "rfind" | "index" | "rindex" | "count") {
                format!("state.text_method(recv,{name:?},vec![{args}])?")
            } else {
                format!("recv.call_method({name:?},vec![{args}])?")
            };
            format!("{{let recv={};if matches!(recv,Value::Nested(_)|Value::UserCallable(..)|Value::Instance(_)|Value::DetachedModule(_)|Value::Module(_)|Value::Class(..)|Value::Poll(_)|Value::Frame(_)|Value::Coroutine(_)|Value::Contextual(_)) || (matches!(recv,Value::List(_,Some(_))) && recv.runtime_type().class_member({name:?}).is_some()) || ({copy_descriptor} && matches!(recv,Value::BuiltinType(_))){{recv.load_attr({name:?},state)?.user_call(state,vec![{args}])?}}else{{{native}}}}}",emit_expr(v))
        }
        Expr::SuperAttr(owner,receiver,key)=>format!("{{let owner={};let receiver={};receiver.super_attr(&owner,{key:?},state)?}}",emit_expr(owner),emit_expr(receiver)),
        Expr::NewException(class,args)=>format!("({}).new_exception(vec![{}])?",emit_expr(class),args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::Induction(name)=>format!("iter_{}.clone()",ident(name)),
        Expr::GeneratorExpression(element,clause,captures)=>{
            let mut code=format!("{{let mut source=({}).checked_iter_in(state)?;let saved=Locals::default();",emit_expr(&clause.iterable));
            for name in captures {code.push_str(&format!("saved.bind_cell({name:?},locals.capture({name:?}));"));}
            code.push_str("let owner=std::rc::Rc::downgrade(&state.0);let mut finished=false;Value::lazy_iterator(\"generator\",Box::new(std::iter::from_fn(move||{if finished{return None;}let state=&State(owner.upgrade()?);let locals=&saved;let mut advance=||->Result<Option<Value>,PyError>{for item in source.by_ref(){");
            clause.target.emit("item?",0,&mut code);
            for filter in &clause.filters {code.push_str(&format!("if !({}){{continue;}}",emit_condition(filter)));}
            code.push_str(&format!("return Ok(Some({}));",emit_expr(element)));
            code.push_str("}Ok(None)};match advance(){Ok(Some(v))=>Some(Ok(v)),Ok(None)=>{finished=true;None},Err(e)=>{finished=true;Some(Err(if e.kind()==\"StopIteration\"{\"RuntimeError: generator raised StopIteration\".into()}else{e.to_string()}))}}}))) }");
            code
        }
        Expr::Comprehension(kind,elt,clauses)=>{
            let mut code=String::from("{");
            match kind { Collect::Dict(_)=>code.push_str("let result=Value::dictionary(vec![]);"), Collect::Set=>code.push_str("let result=Value::empty_set(false);"), Collect::List=>code.push_str("let mut result=Vec::new();"), Collect::Any=>code.push_str("let mut result=false;"),Collect::All=>code.push_str("let mut result=true;") }
            if matches!(kind,Collect::Any|Collect::All) {code.push_str("'comprehension:{");}
            for Clause{target,iterable,filters} in clauses {
                code.push_str(&format!("for item in ({}).checked_iter_in(state)? {{",emit_expr(iterable)));
                target.emit("item?",0,&mut code);
                for filter in filters {code.push_str(&format!("if !({}) {{continue;}}",emit_condition(filter)));}
            }
            let value=emit_expr(elt);
            code.push_str(&match kind{Collect::Dict(key)=>format!("result.clone().store_item({}, {value})?;",emit_expr(key)),Collect::Set=>format!("result.set_insert({value})?;"),Collect::List=>format!("result.push({value});"), Collect::Any=>format!("if ({value}).truth() {{result=true;break 'comprehension;}}"), Collect::All=>format!("if !({value}).truth() {{result=false;break 'comprehension;}}")});
            code.push_str(&"}".repeat(clauses.len()+usize::from(matches!(kind,Collect::Any|Collect::All))));
            code.push_str(match kind {Collect::List=>"Value::list(result)}",Collect::Set|Collect::Dict(_)=>"result}",_=>"Value::Bool(result)}"});
            code
        }
        Expr::PosixPath(op,v,rest)=>format!("posix_path({op:?},{},{},state)?",emit_expr(v),rest.as_ref().map_or_else(||"None".into(),|x|format!("Some({})",emit_expr(x)))),
        Expr::ModuleGlobals(module) => format!("state.frame_globals({module:?})"),
        Expr::FromField(name) => {
            let (module, attr) = name.rsplit_once('.').unwrap();
            format!("module_field({module:?},{attr:?},state).map_err(|e| if e.matches_kind(\"AttributeError\") {{ PyError::from(\"ImportError: cannot import name '{attr}' from '{module}'\") }} else {{e}})?")
        }
        Expr::FromChild(name) => {
            let (parent, attr) = name.rsplit_once('.').unwrap();
            format!("{{initialize({parent:?},state)?;match module_field({parent:?},{attr:?},state) {{ Ok(v)=>v, Err(e) if e.matches_kind(\"AttributeError\")=>{{initialize({name:?},state)?;Value::Module({name:?})}}, Err(e)=>return Err(e) }} }}")
        }
        Expr::LoadModule(name) if name.starts_with("os-path:") => {
            let bound = &name["os-path:".len()..];
            let parent = if bound == "os" { "initialize(\"os\",state)?;" } else { "" };
            format!("{{{parent}initialize(\"@os-path\",state)?;Value::Module({bound:?})}}")
        }
        Expr::LoadModule(name) if !name.contains(':') || name.starts_with("package:") => {
            let (name, bind_root) = name.strip_prefix("package:").map_or((name.as_str(), false), |n| (n, true));
            let bound = if bind_root {name.split('.').next().unwrap()} else {name};
            let mut code = String::from("{");
            for end in name.match_indices('.').map(|(i,_)|i).chain(std::iter::once(name.len())) {
                code.push_str(&format!("initialize({:?},state)?;", &name[..end]));
            }
            if !bind_root {
                if let Some((parent, child)) = name.rsplit_once('.') {
                    return format!("{code}module_field({parent:?},{child:?},state)?}}");
                }
            }
            format!("{code}Value::Module({bound:?})}}")
        }
        Expr::LoadModule(name) => {
            let (mode, name) = name.split_once(':').unwrap();
            let (helper, args) = match mode {
                "optional" => ("import_module", vec![name]),
                "root" => ("_import_root", vec![name]),
                "from" => {
                    let (base, field) = name.rsplit_once('.').unwrap();
                    ("_import_from", vec![base, field])
                }
                _ => unreachable!(),
            };
            let args = args.iter().map(|v|format!("Value::text({v:?}.into())")).collect::<Vec<_>>().join(",");
            format!("{{initialize(\"importlib\",state)?;module_field(\"importlib\",{helper:?},state)?.user_call(state,vec![{args}])?}}")
        }
        Expr::Extremum(min,args)=>format!("native_extremum(state,{min},vec![{}])?",args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::BytesCodingMatch(value)=>format!("bytes_coding_search({})?",emit_expr(value)),
        Expr::DecodeBytes(args)=>format!("decode_bytes(vec![{}])?",args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::AfterWeakCall(call)=>format!("{{let result={};state.drain_weak_callbacks();result}}",emit_expr(call)),
        Expr::AtLine(span,value)=>format!("{{let _location=TraceLine::at({span:?});{}}}",emit_expr(value)),
        Expr::TraceQuery(op,args)=>format!("trace_query({op:?},vec![{}])?",args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::SourceStamp(path)=>format!("source_stamp({})?",emit_expr(path)),
        Expr::SourceEntry(path,search)=>format!("source_entry({},({}).truth())?",emit_expr(path),emit_expr(search)),
        Expr::SourceModule(name)=>format!("Value::Module({name:?})"),
        Expr::Inspect(op,args)=>format!("inspect_value(state,{op:?},vec![{}])?",args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
        Expr::ClassLocal(name)=>format!("class_fields.iter().rev().find(|(k,_)| *k=={name:?}).ok_or(\"NameError: missing class binding\")?.1.clone()"),
        Expr::Class(name,fields,parent)=>{
            let mut code=format!("{{let parent={}; let mut class_fields=Vec::<(&str,Value)>::new();",emit_expr(parent));
            for (k,v) in fields {
                code.push_str(&format!("let member={}; class_fields.push(({k:?},member));",emit_expr(v)));
            }
            code.push_str(&format!("Value::data_class({name:?},class_fields,parent,state)?}}"));
            code
        }
        Expr::BindAppend(v) => format!("({}).bind_append(state)?",emit_expr(v)),
        Expr::Invoke(f,v) => format!("({}).invoke({})?",emit_expr(f),emit_expr(v)),
        Expr::Native(name,args) => format!("calendar_native(state,{name:?}, vec![{}])?",args.iter().map(|(k,v)|format!("({k:?},{})",emit_expr(v))).collect::<Vec<_>>().join(", ")),
        Expr::Delta(args) => format!("Value::duration(vec![{}])?",args.iter().map(|(k,v)|format!("({k:?},{})",emit_expr(v))).collect::<Vec<_>>().join(", ")),
        Expr::Stringify(v) => format!("({}).as_string_value(state)?", emit_expr(v)),
        Expr::Uuid(v)=>format!("({}).parse_uuid()?",emit_expr(v)),
        Expr::Dict(entries) => {
            let mut code = String::from("{let dict=Value::dictionary(Vec::new());");
            for (key,expr) in entries {
                let value = emit_expr(expr);
                if let Some(key) = key {
                    code.push_str(&format!("dict.clone().store_item({},{value})?;",emit_expr(key)));
                } else {
                    code.push_str(&format!("for (k,v) in ({value}).mapping_entries()? {{dict.clone().store_item(k,v)?;}}"));
                }
            }
            code.push_str("dict}");
            code
        }
        Expr::Record(kind,v) => format!("({}).record({kind:?})?",emit_expr(v)),
        Expr::RecordField(v,key) => format!("({}).load_attr({key:?},state)?",emit_expr(v)),
        Expr::UtcTimeFields(timestamp) => format!("({}).utc_time_fields()?", emit_expr(timestamp)),
        Expr::Tuple(items) => format!("Value::Tuple(vec![{}])", items.iter().map(emit_expr).collect::<Vec<_>>().join(", ")),
        Expr::Select(c, yes, no) => format!("if {} {{ {} }} else {{ {} }}", emit_condition(c), emit_expr(yes), emit_expr(no)),
        Expr::Remainder(a,b) => format!("({}).remainder({},state)?", emit_expr(a), emit_expr(b)),
        Expr::JoinStrings(separator, iter) => format!("({}).join_strings({separator:?})?", emit_expr(iter)),
        Expr::Len(value) => format!("({}).length_in(state)?", emit_expr(value)),
        Expr::Index(value, index) => format!("({}).load_item({},state)?", emit_expr(value), emit_expr(index)),
        Expr::Slice(value, start, stop) => format!("({}).slice_in({}, {}, state)?", emit_expr(value), start.as_deref().map(emit_expr).unwrap_or_else(|| "Value::None".into()), stop.as_deref().map(emit_expr).unwrap_or_else(|| "Value::None".into())),
        Expr::Bytes(bytes) => format!("Value::Bytes(vec!{bytes:?})"),
        Expr::String(module,s) => format!("Value::literal({module:?},{s:?})"),
        Expr::Float(n) => format!("Value::Float({n:?})"),
        Expr::Modf(e) => format!("({}).modf()?", emit_expr(e)),
        Expr::IndexInt(e) => format!("({}).index_int()?", emit_expr(e)),
        Expr::Int(n) => format!("Value::Int(String::from({n:?}))"),
        Expr::Invert(e) => format!("({}).invert()?", emit_expr(e)),
        Expr::Signed(negative, e) => format!("({}).signed({negative})?", emit_expr(e)),
        Expr::Bool(b) => format!("Value::Bool({b})"),
        Expr::NotImplemented => "Value::NotImplemented".into(),
        Expr::None => "Value::None".into(),
        Expr::Predicate(c) if matches!(c.as_ref(), Condition::Compare(_,op,_) if !matches!(op.as_str(),"in"|"not in")) => {
            let Condition::Compare(a,op,b) = c.as_ref() else { unreachable!() };
            format!("rich_compare(state,{}, {op:?}, {})?", emit_expr(a), emit_expr(b))
        }
        Expr::Predicate(c) => format!("Value::Bool({})", emit_condition(c)),
        Expr::BooleanOp(and, values) => {
            let mut code = format!("{{ let mut operand = {};", emit_expr(&values[0]));
            for value in &values[1..] { code.push_str(&format!(" if {}operand.truth() {{ operand = {}; }}", if *and { "" } else { "!" }, emit_expr(value))); }
            code.push_str(" operand }"); code
        }
        Expr::Free(n) => format!("locals.get({n:?}).ok_or_else(||format!(\"NameError: unbound free variable {{}}\",{n:?}))?"),
        Expr::Local(n) => format!("locals.get({n:?}).ok_or_else(|| String::from(\"UnboundLocalError: local variable is not initialized\"))?"),
        Expr::Imported(n) => format!("state.get({n:?}).ok_or_else(|| String::from(\"ImportError: module binding has not been initialized\"))?"),
        Expr::Global(n) => format!("state.get({n:?}).ok_or_else(|| format!(\"NameError: name {{}} is not defined\", {n:?}))?"),
        // Rust evaluates operands left-to-right, matching this supported Python subset.
        Expr::Call(n, args) => format!(
            "{}(state, {})?",
            ident(n),
            args.iter().map(emit_expr).collect::<Vec<_>>().join(", ")
        ),
    }
}
fn emit_condition(c: &Condition) -> String {
    match c {
        Condition::Bool(b) => b.to_string(),
        Condition::SameBinding(e, same) => format!("{{let _ = {}; {same}}}", emit_expr(e)),
        Condition::Truth(e) => format!("({}).truth()", emit_expr(e)),
        Condition::Not(c) => format!("!({})", emit_condition(c)),
        Condition::And(values) => format!(
            "({})",
            values
                .iter()
                .map(emit_condition)
                .collect::<Vec<_>>()
                .join(" && ")
        ),
        Condition::Or(values) => format!(
            "({})",
            values
                .iter()
                .map(emit_condition)
                .collect::<Vec<_>>()
                .join(" || ")
        ),
        Condition::Chain(first, pairs) => {
            let mut code = format!("{{let mut left = {}; let mut ok = true;", emit_expr(first));
            for (i, (op, v)) in pairs.iter().enumerate() {
                let advance = if i + 1 < pairs.len() {
                    "left = right;"
                } else {
                    ""
                };
                code.push_str(&format!(" if ok {{ let right = {}; ok = rich_compare(state,left.clone(), {op:?}, right.clone())?.truth(); {advance} }}",emit_expr(v)));
            }
            code.push_str("ok }");
            code
        }
        Condition::Compare(a, op, b) if matches!(op.as_str(), "in" | "not in") => format!(
            "contains_value({},{},{},state)?",
            emit_expr(a),
            emit_expr(b),
            op == "in"
        ),
        Condition::Compare(a, op, b) => {
            format!(
                "rich_compare(state,{}, {op:?}, {})?.truth()",
                emit_expr(a),
                emit_expr(b)
            )
        }
    }
}
fn nested_declarations<'a>(body: &'a [Stmt], result: &mut Vec<&'a Function>) {
    for stmt in body {
        match stmt {
            Stmt::Nested(f) => result.push(f),
            Stmt::If(_, a, b) | Stmt::TryFinally(a, b) => {
                nested_declarations(a, result);
                nested_declarations(b, result);
            }
            Stmt::Try(a, handlers, c) => {
                nested_declarations(a, result);
                for h in handlers {
                    nested_declarations(&h.body, result);
                }
                nested_declarations(c, result);
            }
            Stmt::While(_, b)
            | Stmt::For(_, _, b, _)
            | Stmt::ForRange(_, _, b, _)
            | Stmt::ForUnpack(_, _, b, _)
            | Stmt::WithLock(_, b)
            | Stmt::WithFile(_, _, b) => nested_declarations(b, result),
            Stmt::LoopElse(_, s, b) => {
                nested_declarations(std::slice::from_ref(s.as_ref()), result);
                nested_declarations(b, result);
            }
            _ => {}
        }
    }
}
impl Function {
    fn code_slot(&self, nested: bool) -> String {
        if nested {
            format!("{}@{}", self.qualname, self.offset)
        } else {
            self.name.clone()
        }
    }
    fn code_info(&self, nested: bool) -> String {
        let flags = 3
            | if self.varargs { 4 } else { 0 }
            | if self.kwargs { 8 } else { 0 }
            | match (self.coroutine, contains_yield(&self.body)) {
                (true, true) => 512,
                (true, false) => 128,
                (false, true) => 32,
                _ => 0,
            }
            | if nested { 16 } else { 0 };
        let slot = self.code_slot(nested);
        let name = self.qualname.rsplit('.').next().unwrap();
        format!("SourceCode{{first_line:{},filename:module_origin({:?}),name:{name:?},slot:{slot:?},flags:{flags},freevars:&{:?}}}", self.first_line,self.module,self.captures)
    }
}
fn emit_nested(f: &Function) -> String {
    let names = &f.params[..f.defaults.len()];
    let defaults = f
        .defaults
        .iter()
        .map(|v| {
            v.as_ref()
                .map_or_else(|| "None".into(), |e| format!("Some({})", emit_expr(e)))
        })
        .collect::<Vec<_>>()
        .join(",");
    let doc = f
        .doc
        .as_ref()
        .map_or_else(|| "None".to_owned(), |s| format!("Some({s:?})"));
    let info = f.code_info(true);
    let name = &f.name;
    let module = &f.module;
    let qualname = &f.qualname;
    let params = &f.params;
    let positional = f.positional;
    let posonly = f.positional_only;
    let varargs = f.varargs;
    let kwargs = f.kwargs;
    let body = emit_body(&f.body);
    format!(
        r#"{{
        let fun=NestedFunction::new({name:?},{qualname:?},{module:?},{doc},{info},&locals,vec![{defaults}],|state,saved,args|{{
            let values=args.bind(&{names:?},{positional},{posonly},saved.defaults.clone(),{varargs},{kwargs})?;
            let locals=Locals::default();
            saved.bind_cells(&locals);
            for (name,value) in (&{params:?} as &[&str]).iter().copied().zip(values) {{
                locals.insert(name.into(),value);
            }}
            let body=||->Result<Value,PyError>{{{body}}};
            if EXEC_FRAMES {{let frame=PythonFrame::from_code({module:?},saved.info,Some(&locals));let _active=frame.enter(false);frame.execute(state,body,Value::clone)}} else {{body()}}
        }});
        locals.insert({name:?}.into(),fun);
    }}
"#
    )
}
fn emit_body(body: &[Stmt]) -> String {
    body.iter()
        .map(|s| match s {
            Stmt::Nested(f) => emit_nested(f),
            Stmt::Initialize(module)=>format!("initialize({module:?},state)?;\n"),
            Stmt::TryFinally(body,cleanup) => format!("{{let outcome=(|| -> Result<(),PyError> {{{} Ok(())}})(); {{let _handler=outcome.as_ref().err().map(|e|state.enter_handler(e));{}}} outcome?;}}\n",emit_body(body),emit_body(cleanup)),
            Stmt::Reraise => "return Err(state.handled_error());\n".into(),
            Stmt::ClearCell(obj)=>format!("({}).clear_cell()?;\n",emit_expr(obj)),
            Stmt::DeleteItem(obj,key) => format!("({}).delete_item({},state)?;\n",emit_expr(obj),emit_expr(key)),
            Stmt::RaiseInstance(e) => format!("    return Err(({}).exception_error()?);\n",emit_expr(e)),
            Stmt::Raise(kind,msg) => format!("    return Err(PyError::raised(Value::exception_with_trace(Value::BuiltinType({kind:?}),vec![{}],None)));\n",emit_expr(msg)),
            Stmt::WithLock(context,body)=>format!("{{let Value::Lock(lock)={} else {{return Err(\"UnsupportedOperation: expected a primitive lock context\".into());}};lock.acquire(true,None);let outcome=(||->Result<(),PyError>{{{} Ok(())}})();lock.release()?;outcome?;}}\n",emit_expr(context),emit_body(body)),
            Stmt::WithFile(name,context,body)=>format!("{{let guard=FileGuard::enter({})?;locals.insert({name:?}.into(),guard.0.clone()); {} guard.close()?;}}\n", emit_expr(context),emit_body(body)),
            Stmt::Try(protected,handlers,ok) => {
                let arms = handlers.iter().map(|h| format!("Err(e) if {} => {{ {} }},", h.guard("e"), h.emitted_body("e"))).collect::<String>();
                let success=if protected.last().is_some_and(returns) {""} else {"Ok(())"};
                format!("    match (|| -> Result<(),PyError> {{ {} {success} }})().or_else(|e|{{state.trace_error(&e)?;Err(e)}}) {{ Ok(()) => {{ {} }}, {arms} Err(e)=>return Err(e), }}\n",emit_body(protected),emit_body(ok))},
            Stmt::While(Condition::Bool(true),body)=>format!("    loop {{ {} }}\n",emit_body(body)),
            Stmt::While(test,body) => format!("    while {} {{ {} }}\n",emit_condition(test),emit_body(body)),
            Stmt::AddToField(object,field,value)=>format!("{{let object={}; let old=object.clone().load_attr({field:?},state)?; let new=old.aug_add({})?; object.assign_attr({field:?},new,state)?;}}\n",emit_expr(object),emit_expr(value)),
            Stmt::SetField(object,field,value)=>format!("{{let value={}; ({}).assign_attr({field:?},value,state)?;}}\n",emit_expr(value),emit_expr(object)),
            Stmt::SetClass(class,field,value)=>format!("{{let value={}; ({}).set_class_field({field:?},value)?;}}\n",emit_expr(value),emit_expr(class)),
            Stmt::LoopElse(label, iteration, otherwise) => format!("{{ let mut exhausted_{label}=true; {} if exhausted_{label} {{ {} }} }}\n", emit_body(std::slice::from_ref(iteration)), emit_body(otherwise)),
            Stmt::Break(Some(label)) => format!("exhausted_{label}=false; break;\n"),
            Stmt::Break(None) => "break;\n".into(),
            Stmt::Continue => "    continue;\n".into(),
            Stmt::Assert(c,msg) => {
                let error = msg.as_ref().map(|m| format!("format!(\"AssertionError: {{}}\",{})",emit_expr(m))).unwrap_or_else(|| "String::from(\"AssertionError\")".into());
                format!("    if !({}) {{ return Err(({error}).into()); }}\n",emit_condition(c))
            }
            Stmt::ForRange(name,args,body,local)=>{
                let store=if *local {"locals"}else{"state"};
                format!("    for item in native_range(vec![{}])? {{ {store}.insert({name:?}.into(),item); {} }}\n",args.iter().map(emit_expr).collect::<Vec<_>>().join(","),emit_body(body))
            }
            Stmt::StoreSlice(seq,start,stop,value)=>format!("{{let v={};({}).store_slice({},{},v)?;}}\n",emit_expr(value),emit_expr(seq),emit_expr(start),emit_expr(stop)),
            Stmt::StoreItem(seq,index,value,aug)=>{
                let (s,i,v)=(emit_expr(seq),emit_expr(index),emit_expr(value));
                if *aug{format!("    {{let seq={s};let index={i};let old=seq.clone().load_item(index.clone(),state)?;let v=old.integer_op(\"*\",&({v}))?;seq.assign_item(index,v,state)?;}}\n")}
                else{format!("    {{ let v={v}; let seq={s}; seq.assign_item({i},v,state)?; }}\n")}
            }
            Stmt::ForUnpack(names,iter,body,local)=>{
                let store=if *local {"locals"} else {"state"};
                let source=match iter {
                    LoopSource::Value(v)=>format!("({}).python_iter(state)?",emit_expr(v)),
                    LoopSource::Enumerate(args)|LoopSource::Zip(args)=>format!("Value::pair_iter({},vec![{}])?",matches!(iter,LoopSource::Enumerate(_)),args.iter().map(emit_expr).collect::<Vec<_>>().join(",")),
                };
                let mut code=format!("for next in {source} {{ let mut values=next?.unpack_in(state, {})?.into_iter();",names.len());
                for name in names {code.push_str(&format!("{store}.insert({name:?}.into(),values.next().unwrap());"));}
                code.push_str(&emit_body(body));code.push_str("}\n");code
            }
            Stmt::For(name,iter,body,local) => {
                let store = if *local {"locals"} else {"state"};
                format!("    for next in ({}).python_iter(state)? {{ let item=next?; {store}.insert({name:?}.into(),item); {} }}\n",emit_expr(iter),emit_body(body))
            }
            Stmt::UnpackFields(fields,value) => {
                let mut code=format!("{{let mut values=({}).unpack_in(state, {})?.into_iter();",emit_expr(value),fields.len());
                for (obj,key) in fields {code.push_str(&format!("({}).assign_attr({key:?},values.next().unwrap(),state)?;",emit_expr(obj)));}
                code.push('}');code
            }
            Stmt::Unpack(names,value,local) => {
                let store = if *local {"locals"} else {"state"};
                let mut code=format!("    {{ let mut values = ({}).unpack_in(state, {})?.into_iter();",emit_expr(value),names.len());
                for name in names {code.push_str(&format!("{store}.insert({name:?}.into(),values.next().unwrap());"));}
                code.push_str("}\n");code
            }
            Stmt::Delete(names,local) => {
                let (store,err) = if *local {("locals","UnboundLocalError")} else {("state","NameError")};
                names.iter().map(|n|format!("    {store}.remove({n:?}).ok_or({err:?})?;\n")).collect()
            }
            Stmt::Pass => String::new(),
            Stmt::WeakCallbacks => "state.drain_weak_callbacks();\n".into(),
            Stmt::FrameLine(line) => format!("state.statement_line({line})?;\n"),
            Stmt::Assign(n, e) => format!(
                "    let value = {}; locals.insert({n:?}.into(), value);\n",
                emit_expr(e)
            ),
            Stmt::SetGlobal(n, e) => format!(
                "    let value = {}; state.insert({n:?}.into(), value);\n",
                emit_expr(e)
            ),
            Stmt::Print(e) => format!("    println!(\"{{}}\", ({}).python_str(state)?);\n", emit_expr(e)),
            Stmt::Discard(e) => format!("    let _ = {};\n", emit_expr(e)),
            Stmt::Yield(_) | Stmt::YieldFrom(_) => unreachable!("generator has dedicated native resume points"),
            Stmt::Return(e) => format!("    return Ok({});\n", emit_expr(e)),
            Stmt::If(c, yes, no) => format!(
                "    if {} {{\n{}    }} else {{\n{}    }}\n",
                emit_condition(c),
                emit_body(yes),
                emit_body(no)
            ),
        })
        .collect()
}
fn stays_in_finally_region(s: &Stmt) -> bool {
    match s {
        Stmt::Return(_) | Stmt::Yield(_) | Stmt::YieldFrom(_) => false,
        Stmt::If(_, a, b) | Stmt::TryFinally(a, b) => {
            a.iter().chain(b).all(stays_in_finally_region)
        }
        Stmt::Try(a, handlers, c) => a
            .iter()
            .chain(handlers.iter().flat_map(|h| &h.body))
            .chain(c)
            .all(stays_in_finally_region),
        Stmt::While(_, b)
        | Stmt::For(_, _, b, _)
        | Stmt::ForRange(_, _, b, _)
        | Stmt::ForUnpack(_, _, b, _)
        | Stmt::WithLock(_, b)
        | Stmt::WithFile(_, _, b) => b.iter().all(stays_in_finally_region),
        Stmt::LoopElse(_, s, b) => {
            stays_in_finally_region(s) && b.iter().all(stays_in_finally_region)
        }
        _ => true,
    }
}
fn contains_yield(body: &[Stmt]) -> bool {
    body.iter().any(|stmt| match stmt {
        Stmt::Yield(_) | Stmt::YieldFrom(_) => true,
        Stmt::LoopElse(_, loop_stmt, otherwise) => {
            contains_yield(std::slice::from_ref(loop_stmt)) || contains_yield(otherwise)
        }
        Stmt::If(_, a, b) | Stmt::TryFinally(a, b) => contains_yield(a) || contains_yield(b),
        Stmt::Try(a, handlers, c) => {
            contains_yield(a)
                || handlers.iter().any(|h| contains_yield(&h.body))
                || contains_yield(c)
        }
        Stmt::WithLock(_, body)
        | Stmt::WithFile(_, _, body)
        | Stmt::While(_, body)
        | Stmt::For(_, _, body, _)
        | Stmt::ForRange(_, _, body, _)
        | Stmt::ForUnpack(_, _, body, _) => contains_yield(body),
        _ => false,
    })
}

// Rust resume points preserve locals and loop cursors across successive next()
// calls. Emit each Python expression directly into its native Rust arm.
#[derive(Default)]
struct GeneratorCode {
    arms: Vec<String>,
    iterators: usize,
    coroutine: bool,
    await_sites: usize,
    handlers: Vec<(std::ops::Range<usize>, usize)>,
}
impl GeneratorCode {
    fn arm(&mut self, code: String) -> usize {
        let index = self.arms.len();
        self.arms.push(code);
        index
    }
    fn sequence(
        &mut self,
        body: &[Stmt],
        mut next: usize,
        loop_targets: Option<(usize, usize)>,
    ) -> Result<usize, &'static str> {
        for stmt in body.iter().rev() {
            next = match stmt {
                Stmt::Return(Expr::Await(source))
                | Stmt::Assign(_, Expr::Await(source))
                | Stmt::Discard(Expr::Await(source))
                    if self.coroutine =>
                {
                    self.await_sites += 1;
                    let done = match stmt {
                        Stmt::Return(_) => "return Ok(CoroutineStep::Return(value));".into(),
                        Stmt::Assign(name, _) => {
                            format!("locals.insert({name:?}.into(),value);step={next};")
                        }
                        _ => format!("step={next};"),
                    };
                    let poll=self.arm(format!("match resume_await(waiting.as_ref().unwrap(),state,std::mem::replace(&mut input,Ok(Value::None)))? {{CoroutineStep::Yield(value)=>return Ok(CoroutineStep::Yield(value)),CoroutineStep::Item(_)=>unreachable!(),CoroutineStep::Return(value)=>{{waiting=None;{done}}}}}"));
                    self.arm(format!(
                        "waiting=Some(await_iterator({},state)?);step={poll};",
                        emit_expr(source)
                    ))
                }
                Stmt::Return(value) if self.coroutine => self.arm(format!(
                    "return Ok(CoroutineStep::Return({}));",
                    emit_expr(value)
                )),
                Stmt::Yield(value) if self.coroutine => self.arm(format!(
                    "step={next};return Ok(CoroutineStep::Item({}));",
                    emit_expr(value)
                )),
                Stmt::YieldFrom(_) if self.coroutine => {
                    return Err("yield from inside an async function")
                }
                Stmt::YieldFrom(source) => {
                    let cursor = self.iterators;
                    self.iterators += 1;
                    let advance=self.arm(format!("if let Some(v)=cursor{cursor}.as_mut().unwrap().next() {{return Ok(Some(v?));}}cursor{cursor}=None;step={next};"));
                    self.arm(format!(
                        "cursor{cursor}=Some(({}).checked_iter_in(state)?);step={advance};",
                        emit_expr(source)
                    ))
                }
                Stmt::Yield(value) => self.arm(format!(
                    "step={next};return Ok(Some({}));",
                    emit_expr(value)
                )),
                Stmt::Return(Expr::None) => self.arm("return Ok(None);".into()),
                Stmt::If(test, yes, no) => {
                    let yes = self.sequence(yes, next, loop_targets)?;
                    let no = self.sequence(no, next, loop_targets)?;
                    self.arm(format!(
                        "step=if {} {{{yes}}} else {{{no}}};",
                        emit_condition(test)
                    ))
                }
                Stmt::For(name, source, body, true) => {
                    let cursor = self.iterators;
                    self.iterators += 1;
                    let advance = self.arm(String::new());
                    let release = self.arm(format!("cursor{cursor}=None;step={next};"));
                    let item = self.sequence(body, advance, Some((release, advance)))?;
                    self.arms[advance]=format!("if let Some(v)=cursor{cursor}.as_mut().unwrap().next() {{locals.insert({name:?}.into(),v?);step={item};}} else {{cursor{cursor}=None;step={next};}}");
                    self.arm(format!(
                        "cursor{cursor}=Some(({}).checked_iter_in(state)?);step={advance};",
                        emit_expr(source)
                    ))
                }
                Stmt::While(test, body) => {
                    let condition = self.arm(String::new());
                    let item = self.sequence(body, condition, Some((next, condition)))?;
                    self.arms[condition] = format!(
                        "step=if {} {{{item}}} else {{{next}}};",
                        emit_condition(test)
                    );
                    condition
                }
                Stmt::Continue if loop_targets.is_some() => loop_targets.unwrap().1,
                Stmt::Break(None) if loop_targets.is_some() => loop_targets.unwrap().0,
                Stmt::Try(body, handlers, otherwise)
                    if self.coroutine
                        && handlers
                            .iter()
                            .all(|h| h.body.iter().all(stays_in_finally_region)) =>
                {
                    let success = self.sequence(otherwise, next, loop_targets)?;
                    let first = self.arms.len();
                    let start = self.sequence(body, success, loop_targets)?;
                    let end = self.arms.len();
                    let arms = handlers
                        .iter()
                        .map(|h| {
                            format!(
                                "if {} {{ {} step={next}; }} else ",
                                h.guard("error"),
                                h.emitted_body("error")
                            )
                        })
                        .collect::<String>();
                    let handler = self.arm(format!(
                        "let error=trapped.take().unwrap();{arms}{{return Err(error);}}"
                    ));
                    self.handlers.push((first..end, handler));
                    start
                }
                Stmt::TryFinally(..)
                | Stmt::ForRange(..)
                | Stmt::ForUnpack(..)
                | Stmt::For(..)
                | Stmt::Try(..)
                | Stmt::WithLock(..)
                | Stmt::WithFile(..)
                | Stmt::Return(_)
                | Stmt::LoopElse(..)
                | Stmt::Break(_)
                | Stmt::Continue => return Err("unsupported generator control flow"),
                _ => self.arm(format!(
                    "{}step={next};",
                    emit_body(std::slice::from_ref(stmt))
                )),
            };
        }
        Ok(next)
    }
    fn generate_coroutine(f: &Function, guard: &str, setup: &str, hooks: bool) -> Option<String> {
        let mut graph = Self {
            coroutine: true,
            ..Self::default()
        };
        let done = graph.arm("return Ok(CoroutineStep::Return(Value::None));".into());
        let start = graph.sequence(&f.body, done, None).ok()?;
        if graph.await_sites == 0 && !contains_yield(&f.body) {
            return None;
        }
        let mut code = format!("{setup}let mut step={start};let mut waiting:Option<Value>=None;let mut trapped:Option<PyError>=None;");
        for i in 0..graph.iterators {
            code.push_str(&format!("let mut cursor{i}:Option<FallibleIter>=None;"));
        }
        code.push_str(&format!("Ok(NativeCoroutine::resumable({:?},{},Box::new(move|state,mut input|{{{guard}let mut advance=||->Result<CoroutineStep,PyError>{{loop{{let outcome=(||->Result<CoroutineStep,PyError>{{if waiting.is_none(){{input.as_ref().map_err(Clone::clone)?;}}loop{{match step{{",f.qualname,f.code_info(false)));
        for (index, arm) in graph.arms.iter().enumerate() {
            code.push_str(&format!("{index}=>{{{arm}}},"));
        }
        code.push_str("_=>unreachable!(),}}})();");
        if graph.handlers.is_empty() {
            code.push_str("return outcome;}};");
        } else {
            code.push_str("match outcome{Err(error)=>{let handler=match step{");
            for (range, handler) in &graph.handlers {
                if !range.is_empty() {
                    code.push_str(&format!("{}..={}=>{handler},", range.start, range.end - 1));
                }
            }
            code.push_str("_=>return Err(error)};waiting=None;input=Ok(Value::None);trapped=Some(error);step=handler;},other=>return other,}}};");
        }
        if hooks {
            code.push_str("source_frame.execute(state,advance,|step|match step{CoroutineStep::Yield(v)|CoroutineStep::Item(v)|CoroutineStep::Return(v)=>v.clone()})");
        } else {
            code.push_str("advance()");
        }
        code.push_str("})))");
        Some(code)
    }
    fn generate(
        body: &[Stmt],
        frame_guard: &str,
        frame_setup: &str,
        hooks: bool,
    ) -> Result<String, &'static str> {
        let mut graph = Self::default();
        let done = graph.arm("return Ok(None);".into());
        let start = graph.sequence(body, done, None)?;
        let mut code =
            format!("let mut finished=false;let mut step={start};let frame_state=std::rc::Rc::downgrade(&state.0);");
        code.push_str(frame_setup);
        for i in 0..graph.iterators {
            code.push_str(&format!("let mut cursor{i}:Option<FallibleIter>=None;"));
        }
        code.push_str(
            "Ok(Value::lazy_iterator(\"generator\",Box::new(std::iter::from_fn(move || {",
        );
        code.push_str("if finished {return None;}");
        code.push_str(frame_guard);
        code.push_str("let saved=State(frame_state.upgrade()?);let state=&saved;let mut advance=||->Result<Option<Value>,PyError>{loop { match step {");
        for (index, arm) in graph.arms.iter().enumerate() {
            code.push_str(&format!("{index}=>{{{arm}}},"));
        }
        code.push_str("_=>unreachable!(),}}};");
        if hooks {
            code.push_str("let result=source_frame.execute(state,advance,|v|v.clone().unwrap_or(Value::None));");
        } else {
            code.push_str("let result=advance();");
        }
        code.push_str("match result {Ok(value)=>{finished=value.is_none();value.map(Ok)},Err(e)=>{finished=true;Some(Err(if e.kind()==\"StopIteration\"{\"RuntimeError: generator raised StopIteration\".into()}else{e.to_string()}))}}}))))");
        Ok(code)
    }
}

impl Module {
    pub fn emit(&self, http_handler: Option<&str>) -> String {
        let mut text = String::from("// Generated native Rust; no Python interpreter.\n#![allow(unused_variables, unused_parens, unused_mut, dead_code)]\n");
        text.push_str(&format!(
            "const LOCK_TRUTHY_BLOCKING:bool={};\nconst ERRNO_ECHILD:Option<i64>={:?};\n",
            self.lock_truthy_blocking, self.errno_echild
        ));
        text.push_str(include_str!("lock_runtime.rs"));
        text.push_str(&format!(
            "const BOOTSTRAP_ALIASES:&[(&str,&str)]=&{:?};\n",
            self.bootstrap_aliases.iter().collect::<Vec<_>>()
        ));
        text.push_str(include_str!("imp_runtime.rs"));
        text.push_str("fn frozen_module_code(name:&str)->Option<SourceCode>{match name{");
        for (name, (filename, line, flags)) in &self.frozen_codes {
            text.push_str(&format!("{name:?}=>Some(SourceCode{{first_line:{line},flags:{flags},freevars:&[],filename:{filename:?},name:\"<module>\",slot:{filename:?}}}),"));
        }
        text.push_str("_=>None,}}\n");
        text.push_str(&format!(
            "const SYS_FLAG_NAMES:&[&str]=&{:?};\n",
            self.flag_names
        ));
        if !self.ssl_contexts.is_empty() {
            text.push_str(&format!(
                "const TLS_DEFAULTS:&[(i32,u64,u64,i32,i32)]=&{:?};\n",
                self.ssl_contexts
            ));
            text.push_str(include_str!("ssl_runtime.rs"));
            text.push_str(include_str!("ssl_connection_runtime.rs"));
        }
        text.push_str(&format!(
            "const CLOCK_INFO:&[(&str,&str,bool,bool,f64,Option<i32>)]=&{:?};\n",
            self.clock_info
        ));
        let native_io = self
            .exports
            .get("io")
            .and_then(|e| e.get("StringIO"))
            .is_some_and(|slot| slot == "@io.StringIO");
        text.push_str(&format!(
            "const NATIVE_IO_REGISTRATIONS:bool={native_io};\n"
        ));
        text.push_str(include_str!("value_runtime.rs"));
        text.push_str(&format!(
            "const FORMAT_TRACE_LIST: &str={:?};\n",
            crate::linker::symbol("traceback", "format_list")
        ));
        text.push_str(include_str!("exception_runtime.rs"));
        text.push_str(include_str!("closure_runtime.rs"));
        text.push_str(include_str!("coroutine_runtime.rs"));
        text.push_str(include_str!("context_runtime.rs"));
        text.push_str(include_str!("weakref_runtime.rs"));
        text.push_str(&format!(
            "const TRACK_SUBCLASSES:bool={};\n",
            self.track_subclasses
        ));
        text.push_str("fn intrinsic_subclasses(name:&str)->&'static [&'static str]{match name {");
        for (owner, names) in &self.builtin_subclasses {
            text.push_str(&format!("{owner:?}=>&{names:?},"));
        }
        text.push_str("_=>&[],}}\n");
        text.push_str("fn reflected_type_members(name:&str)->&'static [&'static str]{match name {");
        for (name, members) in &self.type_members {
            text.push_str(&format!("{name:?}=>&{members:?},"));
        }
        text.push_str("_=>&[]}}\n");
        text.push_str("fn target_type_flags(name:&str)->Option<u64>{match name {");
        for (name, flags) in &self.type_flags {
            text.push_str(&format!("{name:?}=>Some({flags}),"));
        }
        text.push_str("_=>None}}\n");
        text.push_str(include_str!("gc_runtime.rs"));
        text.push_str(&format!(
            "const USE_WEAKREF:bool={};\n",
            self.exports.contains_key("_weakref")
        ));
        text.push_str(include_str!("duration_runtime.rs"));
        text.push_str(include_str!("calendar_runtime.rs"));
        text.push_str(include_str!("strptime_runtime.rs"));
        text.push_str(&format!(
            "const TARGET_BUILTINS:&[&str]=&{:?};\n",
            self.target_builtins.iter().collect::<Vec<_>>()
        ));
        text.push_str(&format!(
            "const FCNTL_INT_COMMANDS:&[i32]=&{:?};\n",
            self.fcntl_commands.iter().collect::<Vec<_>>()
        ));
        text.push_str(include_str!("account_runtime.rs"));
        text.push_str(include_str!("select_runtime.rs"));
        if let Some(exports) = self.exports.get("_socket") {
            let family = |name: &str| {
                exports
                    .get(name)
                    .and_then(|slot| slot.strip_prefix("@native-int:"))
                    .unwrap_or("-1")
            };
            text.push_str(&format!(
                "const SOCKET_IPV4:i32={};const SOCKET_IPV6:i32={};",
                family("AF_INET"),
                family("AF_INET6")
            ));
            text.push_str(include_str!("socket_runtime.rs"));
        }
        text.push_str(include_str!("formatter_runtime.rs"));
        text.push_str(include_str!("deque_runtime.rs"));
        text.push_str(include_str!("intern_runtime.rs"));
        text.push_str(include_str!("int_bytes_runtime.rs"));
        text.push_str(include_str!("text_runtime.rs"));
        text.push_str(include_str!("percent_runtime.rs"));
        text.push_str(include_str!("json_runtime.rs"));
        text.push_str(include_str!("json_decode.rs"));
        if self.uses_sqlite {
            text.push_str("#[cfg(not(app_postgres))]\n");
            text.push_str(include_str!("sqlite_query.rs"));
            text.push_str(include_str!("postgres_query.rs"));
        }
        text.push_str(include_str!("source_runtime.rs"));
        text.push_str(include_str!("io_runtime.rs"));
        text.push_str(include_str!("stringio_runtime.rs"));
        text.push_str(include_str!("bytesio_runtime.rs"));
        text.push_str(&format!(
            "const IO_ENCODING_DEFAULT:&str={:?}; const IO_LOCALE_ENCODING:&str={:?};\n",
            self.io_encodings.0, self.io_encodings.1
        ));
        text.push_str(include_str!("posix_path_runtime.rs"));
        text.push_str(include_str!("process_runtime.rs"));
        text.push_str(include_str!("trace_runtime.rs"));
        text.push_str(include_str!("frame_runtime.rs"));
        text.push_str(include_str!("hook_runtime.rs"));
        text.push_str(&format!("const HOOKS:bool={};\n", self.hooks));
        text.push_str(&format!(
            "const EXEC_FRAMES:bool={};\n",
            self.execution_frames
        ));
        text.push_str(&format!(
            "const TRACE_FRAMES:bool={};\nconst TRACE_PLAIN_INSTANCES:bool={};\n",
            self.trace_frames, self.trace_plain_instances
        ));
        text.push_str(&format!(
            "const SOURCE_ROOTS: &[&str] = &{:?};\n",
            self.source_roots
        ));
        text.push_str(&format!(
            "const DECIMAL_ZEROES:&[u32]=&{:?};\n",
            self.decimal_zeroes
        ));
        text.push_str(&format!(
            "const FLAG_COMPOSITE_ALIASES:bool={};\n",
            self.flag_composite_aliases
        ));
        text.push_str(include_str!("template_runtime.rs"));
        text.push_str(include_str!("pattern_runtime.rs"));
        if self.regex_unicode.is_some() || self.tokenizer_tables.is_some() {
            text.push_str(include_str!("pcre_core.rs"));
        }
        if let Some(tables) = &self.tokenizer_tables {
            text.push_str("mod native_tokenizer { use super::*;\n");
            text.push_str(tables);
            text.push_str(include_str!("tokenizer_runtime.rs"));
            text.push_str("}\n");
        } else {
            text.push_str("mod native_tokenizer {use super::*; pub(super) fn create(_:CallArgs)->Result<Value,PyError>{Err(\"TypeError: tokenizer is unavailable\".into())}}\n");
        }
        if let Some(u) = &self.regex_unicode {
            let groups = u
                .folds
                .iter()
                .map(|g| format!("&{g:?}"))
                .collect::<Vec<_>>()
                .join(",");
            text.push_str(&format!("const CASE_GROUPS:&[&[u32]]=&[{groups}];\nconst WORD:&[(u32,u32)]=&{:?};\nconst DIGIT:&[(u32,u32)]=&{:?};\nconst SPACE:&[(u32,u32)]=&{:?};\n",u.word,u.digit,u.space));
            text.push_str(include_str!("pcre_runtime.rs"));
        }
        if self.exports.contains_key("binascii") || http_handler.is_some() {
            text.push_str(include_str!("base64_decode.rs"));
        }
        if self.exports.contains_key("binascii") {
            text.push_str(include_str!("binascii_runtime.rs"));
        }
        if let Some(data) = &self.normalization {
            text.push_str(&format!("const CANON_DECOMP:&[(u32,&str)] = &{:?}; const COMPAT_DECOMP:&[(u32,&str)] = &{:?}; const COMPOSE:&[((u32,u32),u32)] = &{:?}; const CCC:&[(u32,u8)] = &{:?};\n", data.canonical, data.compatibility, data.pairs, data.combining));
            text.push_str(include_str!("normalization_runtime.rs"));
        }
        {
            let linked: std::collections::BTreeSet<_> = self
                .exports
                .keys()
                .chain(self.initializers.keys())
                .collect();
            text.push_str(&format!(
                "const LINKED_MODULES: &[&str] = &{:?};\n",
                linked.into_iter().collect::<Vec<_>>()
            ));
            let directories: BTreeSet<_> = self
                .source_paths
                .values()
                .filter_map(|p| {
                    let path = std::path::Path::new(p);
                    if !path.is_absolute() {
                        return None;
                    }
                    let dir = path.parent()?;
                    if path.file_name()?.to_str()? == "__init__.py" {
                        dir.parent()?.to_str()
                    } else {
                        dir.to_str()
                    }
                })
                .collect();
            text.push_str(&format!(
                "const LINKED_DIRECTORIES:&[&str]=&{:?};\n",
                directories.into_iter().collect::<Vec<_>>()
            ));
            text.push_str("fn linked_file(name:&str)->Option<&'static str>{match name{");
            for (module, path) in &self.source_paths {
                if !path.starts_with('<') {
                    text.push_str(&format!("{module:?}=>Some({path:?}),"));
                }
            }
            text.push_str("_=>None,}}\n");
        }
        if self.exports.contains_key("importlib") {
            text.push_str(include_str!("import_runtime.rs"));
        }
        if self.exports.contains_key("zlib") || self.exports.contains_key("binascii") {
            text.push_str(include_str!("zlib_runtime.rs"));
        }
        if let Some(data) = &self.opcode_metadata {
            let cases = data
                .effects
                .iter()
                .map(|(code, effects)| {
                    let name = data.names.get(code).map_or("", String::as_str);
                    format!("({code}, {name:?}, {effects:?})")
                })
                .collect::<Vec<_>>()
                .join(",");
            text.push_str(&format!("const STACK_EFFECTS:&[(i32,&str,[i32;3])]=&[{cases}];\nconst HAVE_ARGUMENT:i32={};\n", data.have_argument));
            text.push_str(include_str!("stack_effect_runtime.rs"));
        }
        let readline_backend = self
            .exports
            .get("readline")
            .and_then(|e| e.get("get_completer"))
            .is_some_and(|s| s == "@readline.get_completer");
        if readline_backend {
            text.push_str(include_str!("readline_runtime.rs"));
        }
        let blake_backend = self
            .exports
            .get("_blake2")
            .and_then(|e| e.get("blake2b"))
            .is_some_and(|s| s == "@class:_blake2.blake2b");
        if blake_backend {
            text.push_str(include_str!("blake2_runtime.rs"));
        }
        let hash_backend = self.exports.iter().any(|(module, fields)| {
            (module == "_sha3"
                && fields
                    .get("sha3_224")
                    .is_some_and(|s| s == "@class:_sha3.sha3_224"))
                || fields
                    .values()
                    .any(|s| s == "@hash.compare_digest" || s.starts_with("@hash.builtin."))
        });
        if hash_backend {
            text.push_str(include_str!("digest_compare_runtime.rs"));
            text.push_str(include_str!("hash_runtime.rs"));
            text.push_str(include_str!("hmac_runtime.rs"));
        }
        if self.exports.contains_key("_posixsubprocess") {
            text.push_str(include_str!("fork_exec_runtime.rs"));
        }
        if self.exports.contains_key("mmap") {
            text.push_str(include_str!("mmap_runtime.rs"));
        }
        if self.exports.contains_key("_posixshmem") {
            text.push_str(include_str!("shm_runtime.rs"));
        }
        if self.exports.contains_key("_multiprocessing") {
            text.push_str(include_str!("semaphore_runtime.rs"));
        }
        if self.exports.contains_key("_random") {
            text.push_str(include_str!("random_runtime.rs"));
        }
        if self.exports.contains_key("_bz2") {
            text.push_str(include_str!("bz2_runtime.rs"));
        }
        if self.exports.contains_key("_lzma") {
            text.push_str(include_str!("lzma_runtime.rs"));
        }
        if self.exports.contains_key("marshal") {
            text.push_str(include_str!("marshal_runtime.rs"));
        }
        if self.exports.contains_key("array") {
            text.push_str(include_str!("array_runtime.rs"));
        }
        if self.exports.contains_key("_struct") || self.exports.contains_key("array") {
            text.push_str(include_str!("struct_runtime.rs"));
        }
        text.push_str(include_str!("codec_runtime.rs"));
        text.push_str(&format!(
            "static STANDARD_ENCODING_NAMES:&[&str]=&{:?};\n",
            self.standard_encodings
        ));
        text.push_str("fn property_setter(slot:&str,kind:&str)->Option<&'static str>{if kind!=\"readwrite_property\"{return None}match slot{");
        for (getter, setter) in &self.property_setters {
            text.push_str(&format!("{getter:?}=>Some({setter:?}),"));
        }
        text.push_str("_=>None}}\n");
        text.push_str(include_str!("call_runtime.rs"));
        text.push_str(&format!(
            "const INSPECT_RECURSION_LIMIT:usize={}; const UNWRAP_STOPS_AT_CLASS:bool={};\n",
            self.recursion_limit.max(1),
            self.unwrap_stops_at_class
        ));
        text.push_str(include_str!("inspect_runtime.rs"));
        text.push_str(&format!(
            "const HAS_OBJECT_GETSTATE:bool={}; const HAS_TYPE_PARAMS:bool={}; const NAMESPACE_POSITIONAL:bool={};\n",
            self.has_object_getstate, self.has_type_params, self.namespace_positional
        ));
        text.push_str("fn function_annotations(slot:&str)->Value{let fields=match slot {");
        for f in &self.functions {
            let mut fields = Vec::new();
            for (name, annotation) in f
                .params
                .iter()
                .map(String::as_str)
                .zip(&f.annotations)
                .chain(std::iter::once(("return", &f.return_annotation)))
            {
                if let Some(annotation) = annotation {
                    let value = if annotation == "None" {
                        "Value::None".to_owned()
                    } else {
                        format!("Value::BuiltinType({annotation:?})")
                    };
                    fields.push(format!("({name:?}.into(),{value})"));
                }
            }
            if !fields.is_empty() {
                text.push_str(&format!("{:?}=>vec![{}],", f.name, fields.join(",")));
            }
        }
        text.push_str("_=>vec![]};Value::dictionary(fields)}\n");
        text.push_str("fn class_location(name:&str)->Option<(&'static str,usize)>{match name {");
        for (name, (path, line)) in &self.class_locations {
            text.push_str(&format!("{name:?}=>Some(({path:?},{line})),"));
        }
        text.push_str("_=>None}}\n");
        text.push_str(
            "fn code_children(file:&str,slot:&str)->&'static [&'static str]{match (file,slot){",
        );
        let mut queue: Vec<_> = self.functions.iter().map(|f| (f, false)).collect();
        while let Some((f, nested)) = queue.pop() {
            let Some(path) = self.source_paths.get(&f.module) else {
                continue;
            };
            let mut children = Vec::new();
            nested_declarations(&f.body, &mut children);
            if !children.is_empty() {
                let slots: Vec<_> = children.iter().map(|f| f.code_slot(true)).collect();
                text.push_str(&format!(
                    "({path:?},{:?})=>&{slots:?},",
                    f.code_slot(nested)
                ));
                queue.extend(children.into_iter().map(|f| (f, true)));
            }
        }
        text.push_str("_=>&[],}}\n");
        text.push_str("fn compiled_code(slot:&str)->Option<SourceCode>{match slot {");
        for f in &self.functions {
            if self.source_paths.contains_key(&f.module) {
                text.push_str(&format!("{:?}=>Some({}),", f.name, f.code_info(false)));
            }
        }
        text.push_str("_=>None}}\n");
        text.push_str("fn callable_info(slot:&str)->Option<(&'static str,&'static str,Option<&'static str>)>{match slot {");
        for f in &self.functions {
            text.push_str(&format!(
                "{:?}=>Some(({:?},{:?},{:?})),",
                f.name, f.module, f.qualname, f.doc
            ));
        }
        text.push_str("_=>None}}\n");
        text.push_str("fn module_origin(name:&str)->&'static str {match name {");
        for (name, path) in &self.source_paths {
            text.push_str(&format!("{name:?}=>{path:?},"));
        }
        text.push_str("_=>unreachable!()}}\n");
        text.push_str("fn module_field(module:&str,key:&str,state:&State)->Result<Value,PyError>{lookup_module_field(module,key,state,true)}\nfn lookup_module_field(module:&str,key:&str,state:&State,use_getattr:bool)->Result<Value,PyError>{if let Some(Value::Mapping(_,rows))=state.namespaces.borrow().get(module){if let Some((_,v))=rows.borrow().iter().find(|(k,_)| k.named(key)){return Ok(v.clone())}} let value=match (module,key){");
        let callables: BTreeMap<_, _> = self
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f))
            .collect();
        for (module, exports) in &self.exports {
            for (attr, slot) in exports {
                let value = if matches!(module.as_str(), "posix" | "_locale") && attr == "__name__"
                {
                    format!("Some(Value::text({module:?}.into()))")
                } else if let Some(name) = slot.strip_prefix("@exc:") {
                    format!("Some(Value::BuiltinType({name:?}))")
                } else if module == "builtins"
                    && (matches!(
                        attr.as_str(),
                        "bool"
                            | "bytes"
                            | "bytearray"
                            | "dict"
                            | "float"
                            | "frozenset"
                            | "int"
                            | "list"
                            | "object"
                            | "set"
                            | "str"
                            | "tuple"
                            | "type"
                    ) || attr.chars().next().is_some_and(char::is_uppercase))
                {
                    format!("Some(Value::BuiltinType({attr:?}))")
                } else if matches!(
                    slot.as_str(),
                    "@functools.partial"
                        | "@functools.partialmethod"
                        | "@itertools.accumulate"
                        | "@itertools.filterfalse"
                        | "@itertools.count"
                        | "@itertools.islice"
                        | "@itertools.zip_longest"
                        | "@_tokenize.TokenizerIter"
                        | "@itertools.permutations"
                        | "@itertools.product"
                ) {
                    format!("Some(Value::BuiltinType({:?}))", &slot[1..])
                } else if slot == "@contextvars.copy_context" {
                    "Some(Value::UserCallable(\"@contextvars.copy_context\",\"copy_context\",None))"
                        .into()
                } else if let Some(kind) = slot.strip_prefix("@contextvars.") {
                    format!("Some(Value::BuiltinType(\"_contextvars.{kind}\"))")
                } else if slot == "@posix-field:environ" {
                    "Some(state.posix_environ())".into()
                } else if let Some(b) = slot.strip_prefix("@native-bool:") {
                    format!("Some(Value::Bool({b}))")
                } else if let Some(i) = slot.strip_prefix("@native-int:") {
                    format!("Some(Value::Int({i:?}.into()))")
                } else if slot.starts_with("@time-field:") {
                    format!("state.get({slot:?})")
                } else if slot == "@thread.LockType" {
                    "Some(Value::BuiltinType(\"_thread.lock\"))".into()
                } else if matches!(
                    slot.as_str(),
                    "@collections.deque" | "@collections.defaultdict" | "@collections.OrderedDict"
                ) {
                    format!("Some(Value::BuiltinType({:?}))", &slot[1..])
                } else if let Some(key) = slot.strip_prefix("@weaktype.") {
                    format!("Some(Value::BuiltinType(\"weakref.{key}\"))")
                } else if matches!(
                    slot.as_str(),
                    "@io.StringIO" | "@io.TextIOWrapper" | "@io.FileIO"
                ) {
                    format!("Some(Value::BuiltinType(\"_io.{}\"))", &slot[4..])
                } else if slot == "@inspect._is_coroutine_mark" {
                    "Some(state.coroutine_marker())".into()
                } else if matches!(
                    slot.as_str(),
                    "@inspect.getattr_static"
                        | "@inspect.unwrap"
                        | "@inspect.isframe"
                        | "@inspect.ismodule"
                        | "@inspect.source_location"
                        | "@inspect.isfunction"
                        | "@inspect.iscoroutine"
                        | "@inspect.isawaitable"
                        | "@inspect.isasyncgenfunction"
                        | "@inspect.iscoroutinefunction"
                        | "@inspect.markcoroutinefunction"
                        | "@functools.lru_cache"
                        | "@functools.reduce"
                        | "@functools.cmp_to_key"
                ) {
                    format!("Some(Value::UserCallable({slot:?},{attr:?},None))")
                } else if slot == "@builtin.sum" {
                    "Some(Value::UserCallable(\"@builtin.sum\",\"sum\",None))".into()
                } else if let Some(key) = slot
                    .strip_prefix("@io.")
                    .or_else(|| slot.strip_prefix("@fcntl."))
                    .or_else(|| slot.strip_prefix("@grp."))
                    .or_else(|| slot.strip_prefix("@pwd."))
                    .or_else(|| slot.strip_prefix("@math."))
                    .or_else(|| slot.strip_prefix("@unicodedata."))
                    .or_else(|| slot.strip_prefix("@select."))
                    .or_else(|| slot.strip_prefix("@binascii."))
                    .or_else(|| slot.strip_prefix("@_ssl."))
                    .or_else(|| slot.strip_prefix("@asyncio."))
                    .or_else(|| slot.strip_prefix("@_socket."))
                    .or_else(|| slot.strip_prefix("@_string."))
                    .or_else(|| slot.strip_prefix("@traceback."))
                    .or_else(|| slot.strip_prefix("@thread."))
                    .or_else(|| slot.strip_prefix("@opcode."))
                    .or_else(|| slot.strip_prefix("@implock."))
                    .or_else(|| slot.strip_prefix("@readline."))
                    .or_else(|| {
                        slot.strip_prefix("@hash.")
                            .and_then(|s| s.rsplit('.').next())
                    })
                    .or_else(|| slot.strip_prefix("@time."))
                    .or_else(|| slot.strip_prefix("@posix."))
                    .or_else(|| slot.strip_prefix("@weakref."))
                    .or_else(|| slot.strip_prefix("@atexit."))
                    .or_else(|| slot.strip_prefix("@gc."))
                {
                    format!("Some(Value::UserCallable({slot:?},{key:?},None))")
                } else if let Some(sys) = slot.strip_prefix("@sys.") {
                    match sys {
                        "modules" => "Some(state.module_registry())".into(),
                        "warnoptions" => "Some(state.warnoptions()?)".into(),
                        "name" => "Some(Value::text(\"sys\".into()))".into(),
                        "package" => "Some(Value::text(String::new()))".into(),
                        "argv" => "Some(state.argv()?)".into(),
                        "stdin" => "Some(Value::InputStream(false))".into(),
                        "stdout" | "stderr" => {
                            format!("Some(Value::OutputStream({},false))", sys == "stderr")
                        }
                        "exit" | "displayhook" | "excepthook" | "exc_info" | "_getframe"
                        | "audit" | "addaudithook" | "call_tracing" | "settrace" | "gettrace"
                        | "setprofile" | "getprofile" | "get_asyncgen_hooks"
                        | "set_asyncgen_hooks" | "intern" => {
                            format!("Some(Value::UserCallable({slot:?},{sys:?},None))")
                        }
                        "__dict__" => "Some(state.frame_globals(\"sys\"))".into(),
                        _ => unreachable!(),
                    }
                } else if let Some(name) = slot.strip_prefix("@source-module:") {
                    if name.rsplit_once('.') == Some((module.as_str(), attr.as_str())) {
                        format!("state.initialized.borrow().contains({name:?}).then_some(Value::Module({name:?}))")
                    } else {
                        format!("Some(Value::Module({name:?}))")
                    }
                } else if let Some(f) = callables.get(slot.as_str()) {
                    format!("Some(Value::UserCallable({slot:?},{:?},None))", f.qualname)
                } else if slot.starts_with("__pyr_") || slot.starts_with("@class:") {
                    format!("state.get({slot:?})")
                } else {
                    "return Err(\"UnsupportedOperation: native module export cannot be materialized\".into())".into()
                };
                text.push_str(&format!("({module:?},{attr:?})=>{value},"));
            }
        }
        text.push_str("_=>None};if let Some(value)=value{return Ok(value)}\n");
        let spec_factory = crate::linker::symbol("sys", "_static_spec");
        if callables.contains_key(spec_factory.as_str()) {
            text.push_str(&format!(
                r#"
                if key == "__spec__" && module != "__main__" {{
                    if let Ok(index) = LINKED_MODULES.binary_search(&module) {{
                        let value = uncached_dispatch({spec_factory:?}, state, CallArgs {{
                            pos: vec![Value::text(module.into())], keywords: vec![]
                        }})?;
                        Value::Module(LINKED_MODULES[index]).set_attr(key, value.clone(), state)?;
                        return Ok(value);
                    }}
                }}
            "#
            ));
        }
        for (module, exports) in &self.exports {
            if let Some(hook) = exports.get("__getattr__") {
                let prefix = crate::linker::symbol(module, "");
                text.push_str(&format!(
                    "if module=={module:?} {{if let Some(v)=state.get(&format!(\"{{}}{{key}}\",{prefix:?})){{return Ok(v)}} if use_getattr {{if let Some(hook)=state.get({hook:?}){{return hook.user_call(state,vec![Value::text(key.into())])}}}}}}\n"
                ));
            }
        }
        text.push_str("Err(format!(\"AttributeError: module '{module}' has no attribute '{key}'\").into())}\n");
        let mut names =
            String::from("fn frame_exports(module:&str)->&'static [&'static str]{match module {");
        let mut slots = String::from(
            "fn frame_slot(slot:&str)->Option<(&'static str,&'static str)>{match slot {",
        );
        if self.execution_frames {
            for (module, exports) in &self.exports {
                let keys: Vec<_> = exports
                    .keys()
                    .filter(|k| k.as_str() != "__dict__")
                    .collect();
                names.push_str(&format!("{module:?}=>&{keys:?},"));
                let prefix = format!(
                    "__pyr_{}_",
                    module
                        .bytes()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                );
                for (key, slot) in exports {
                    if slot.strip_prefix(&prefix) == Some(key)
                        && !callables.contains_key(slot.as_str())
                    {
                        slots.push_str(&format!("{slot:?}=>Some(({module:?},{key:?})),"));
                    }
                }
            }
        }
        text.push_str(&names);
        text.push_str("_=>&[]}}\n");
        text.push_str(&slots);
        text.push_str("_=>None}}\n");
        text.push_str("fn signature_parts(slot:&str,state:&State)->Result<Option<(Vec<Parameter>,Value)>,PyError>{Ok(match slot {");
        for f in &self.functions {
            let count = f.defaults.len();
            let mut order: Vec<usize> = (0..f.positional).collect();
            if f.varargs {
                order.push(count);
            }
            order.extend(f.positional..count);
            if f.kwargs {
                order.push(count + usize::from(f.varargs));
            }
            let annotation = |name: Option<&str>| match name {
                Some("None") => "Value::None".into(),
                Some(v) => format!("Value::BuiltinType({v:?})"),
                None => "empty_parameter()".into(),
            };
            let params = order
                .into_iter()
                .map(|i| {
                    let kind = if i < f.positional_only {
                        0
                    } else if i < f.positional {
                        1
                    } else if i == count && f.varargs {
                        2
                    } else if i < count {
                        3
                    } else {
                        4
                    };
                    let default = f
                        .defaults
                        .get(i)
                        .and_then(Option::as_ref)
                        .map_or_else(|| "empty_parameter()".into(), emit_expr);
                    format!(
                        "Parameter{{name:{:?},kind:{kind},default:{default},annotation:{}}}",
                        f.params[i],
                        annotation(f.annotations[i].as_deref())
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            text.push_str(&format!(
                "{:?}=>Some((vec![{params}],{})),",
                f.name,
                annotation(f.return_annotation.as_deref())
            ));
        }
        text.push_str("_=>None})}\n");
        text.push_str("fn cache_size(slot:&str)->Option<usize>{match slot {");
        for f in &self.functions {
            if let Some(size) = f.cache_size {
                text.push_str(&format!("{:?}=>Some({size}),", f.name));
            }
        }
        text.push_str("_=>None}}\n");
        text.push_str("fn uncached_dispatch(slot:&str,state:&State,args:CallArgs)->Result<Value,PyError>{match slot {");
        text.push_str(r#""@posix.register_at_fork"|"@posix.fork"|"@posix.waitpid"|"@posix._exit"=>state.process_call(slot,args),"#);
        text.push_str(r#""@int.bit_length"|"@int.from_bytes"|"@int.to_bytes"=>integer_bytes_call(slot,state,args),"#);
        text.push_str(r#""@bytes.fromhex"=>bytes_from_hex(args),"#);
        text.push_str(r#""@str.maketrans"=>make_translation(args),"#);
        text.push_str(r#""@posix.fspath"=>{if args.pos.len()!=1 || !args.keywords.is_empty(){return Err("TypeError: fspath requires one positional argument".into());}filesystem_path(args.pos.into_iter().next().unwrap(),state)},"#);
        text.push_str(r#""@posix.putenv" => put_environment(state,args),"#);
        text.push_str(r#""@builtin.callable"=>{let bound=args.bind(&["obj"],1,1,vec![None],false,false)?;Ok(Value::Bool(bound[0].callable()))},"#);
        text.push_str(r#"s if s.starts_with("@asyncio.") => running_loop_call(s, args),"#);
        text.push_str(r#""@builtin.iter"=>{if !args.keywords.is_empty() || args.pos.len()!=1 {return Err("TypeError: expected one iterable".into());} Ok(args.pos.into_iter().next().unwrap().iter_in(state)?)},"#);
        text.push_str(r#""@builtin.sum"=>sum_values(state,args),"#);
        text.push_str(r#""@builtin.abs" => {if !args.keywords.is_empty() || args.pos.len()!=1{return Err("TypeError: abs expects one positional argument".into());}args.pos.into_iter().next().unwrap().absolute(state)},"#);
        text.push_str(r#"s if s.starts_with("@time.") => time_call(state,&s[6..],args),"#);
        text.push_str(r#""@imp.source_hash"=>import_source_hash(args),"@imp.create_dynamic"|"@imp.exec_dynamic"|"@imp.create"|"@imp.execute"|"@imp.frozen_code"|"@imp.fix_filename"|"@imp.linked_info"|"@imp.search_path"|"@imp.linked_directory"|"@imp.linked_module"|"@imp.run_module"|"@imp.new_module" => builtin_factory(slot,state,args),"#);
        text.push_str(r#"s if s.starts_with("@implock.")=>import_lock(s,args),"#);
        text.push_str(r#""@thread.get_ident"=>thread_ident(args),"@thread.get_native_id"=>thread_native_id(args),"#);
        text.push_str(r#""@thread.stack_size" => stack_size(state,args),"#);
        text.push_str(r#""@thread.allocate_lock" => {if !args.pos.is_empty() || !args.keywords.is_empty(){return Err("TypeError: allocate_lock takes no arguments".into());}Ok(Value::Lock(PrimitiveLock::default()))},"#);
        text.push_str(r#"s if s.starts_with("@operator.") && s != "@operator.or_" => operator_call(&s[10..],state,args),"#);
        text.push_str(r#""@operator.or_" => {if let [a,b]=args.pos.as_slice(){ if args.keywords.is_empty(){return Ok(a.integer_op("|",b)?);} } Err("TypeError: or_ expects two positional arguments".into())},"#);
        text.push_str(r#""@io.bytesio_op"=>bytesio_operation(state,args),"#);
        text.push_str(r#"s if s.starts_with("@singledispatch.")=>register_dispatch_type(s,args),"#);
        text.push_str(r#""@functools.lru_cache"=>make_lru_cache(args),"#);
        text.push_str(r#""@functools.cmp_to_key"=>{let v=args.bind(&["mycmp"],1,0,vec![None],false,false)?;Ok(inspected(InspectValue::KeyWrapper(v[0].clone(),None.into())))},"#);
        text.push_str(r#""@functools.reduce" => reduce_values(state,args),"#);
        text.push_str(r#""@sys.displayhook" => displayhook(state,args),"#);
        text.push_str(r#""@sys.exit" | "@sys.exc_info" | "@sys.excepthook" => state.exception_call(slot,args),"#);
        text.push_str(r#"s if s.starts_with("@gc.") => state.gc_call(s,args),"#);
        text.push_str(r#""@atexit.register" | "@atexit.unregister" | "@atexit._run_exitfuncs" => state.atexit_call(slot,args),"#);
        text.push_str(r#""@weakref.getweakrefs" | "@weakref.getweakrefcount" | "@weakref._remove_dead_weakref" => weakref_operation(slot,args),"#);
        text.push_str(r#""@io.open" => io_open(state,args), "@io.open_code" => io_open_code(state,args), "@io.text_encoding"=>io_text_encoding(args), "@io.read"|"@io.readline"=>io_bound_read(slot,args), "#);
        if self.normalization.is_some() {
            text.push_str(r#""@unicodedata.normalize"=>unicode_normalize(args),"#);
        }
        if self.exports.contains_key("importlib") {
            text.push_str(r#""@importlib.load_linked"=>import_linked_module(state,args),"@importlib.cache_path"=>source_cache_path(state,args),"#);
        }
        if self.exports.contains_key("zlib") || self.exports.contains_key("binascii") {
            text.push_str(r#""@zlib.checksum"=>zlib_checksum(state,args),"#);
        }
        if self.opcode_metadata.is_some() {
            text.push_str(r#""@opcode.stack_effect"=>stack_effect(state,args),"#);
        }
        if readline_backend {
            text.push_str(
                r#"s if s.starts_with("@readline.")=>native_readline::call(s,state,args),"#,
            );
        }
        if blake_backend {
            text.push_str(r#""@blake.operation"=>native_blake2::operation(state,args),"#);
        }
        if hash_backend {
            text.push_str(r#""@hash.compare_digest"=>digest_compare(args),"@hash.hmac_operation"=>native_hmac::operation(state,args),"@hash.hmac_new"|"@hash.hmac_digest"=>native_hmac::construct(slot,state,args),"@hash.pbkdf2_hmac"|"@hash.scrypt"=>native_hmac::derive(slot,state,args),"@hash.operation"=>native_hash::operation(state,args),s if s=="@hash.new" || s.starts_with("@hash.openssl_") || s.starts_with("@hash.builtin.")=>native_hash::construct(s,state,args),"#);
        }
        if self.exports.contains_key("_posixsubprocess") {
            text.push_str(r#""@spawn.fork_exec"=>fork_exec_native(state,args),"#);
        }
        if self.exports.contains_key("mmap") {
            text.push_str(r#""@mmap.operation"=>linux_mmap::call(state,args),"#);
        }
        if self.exports.contains_key("_posixshmem") {
            text.push_str(r#""@shm.operation"=>posix_shared_memory(state,args),"#);
        }
        if self.exports.contains_key("_multiprocessing") {
            text.push_str(r#""@mp.sem_unlink"=>semaphore_unlink(args),"@mp.semlock"=>linux_semlock::call(state,args),"#);
        }
        if self.exports.contains_key("_random") {
            text.push_str(r#""@random.operation"=>random_operation(state,args),"#);
        }
        if self.exports.contains_key("_bz2") {
            text.push_str(r#""@bz2.operation"=>native_bz2::operation(state,args),"#);
        }
        if self.exports.contains_key("_lzma") {
            text.push_str(r#""@lzma.operation"=>native_lzma::operation(state,args),"#);
        }
        if self.exports.contains_key("marshal") {
            text.push_str(
                r#""@marshal.dumps"|"@marshal.loads"|"@marshal.load"=>native_marshal::call(slot,state,args),"#,
            );
        }
        if self.exports.contains_key("array") {
            text.push_str(r#""@array.operation"=>array_operation(state,args),"#);
        }
        if self.exports.contains_key("_struct") {
            text.push_str(r#""@struct.operation"=>struct_operation(state,args),"#);
        }
        if self.exports.contains_key("binascii") {
            text.push_str(r#""@binascii.convert"=>binascii_convert(state,args), "@binascii.hexlify"|"@binascii.b2a_hex"=>binascii_hex(state,args),"#);
        }
        if !self.ssl_contexts.is_empty() {
            text.push_str(r#"s if s.starts_with("@_ssl.") => ssl_context_call(s, state, args),"#);
        }
        if self.exports.contains_key("_socket") {
            text.push_str(
                r#"s if s.starts_with("@_socket.") => socket_address_call(&s[9..],args),"#,
            );
        }
        text.push_str(r#""@inspect.getattr_static"=>getattr_static(state,args),"#);
        text.push_str(r#""@inspect.unwrap"=>inspect_unwrap(state,args),"#);
        text.push_str(r#"s @ ("@inspect.isframe" | "@inspect.ismodule" | "@inspect.source_location" | "@inspect.isfunction" | "@inspect.isawaitable" | "@inspect.isasyncgenfunction" | "@inspect.iscoroutinefunction" | "@inspect.iscoroutine" | "@inspect.markcoroutinefunction")=>{let key=match s {"@inspect.isframe" | "@inspect.ismodule" | "@inspect.source_location" | "@inspect.isfunction" | "@inspect.iscoroutine" | "@inspect.isawaitable"=>"object","@inspect.markcoroutinefunction"=>"func",_=>"obj"}; let args=args.bind(&[key],1,0,vec![None],false,false)?; inspect_value(state,s,args)},"#);
        text.push_str(
            r#""@contextvars.copy_context"=>context_factory("copy_context",state,args),"#,
        );
        text.push_str(r#""@select.select"=>select_call(state,args),"@select.poll" => if args.pos.is_empty() && args.keywords.is_empty(){Ok(Value::Poll(PollObject::default()))}else{Err("TypeError: poll takes no arguments".into())},"#);
        text.push_str(r#""@traceback.print_exception"=>render_exception(state,args,true),"@traceback.format_exception"=>render_exception(state,args,false),"@traceback.print_stack"=>print_stack(state,args),"@traceback.format_exception_only"=>format_exception_only(state,args),"@builtin.print"=>builtin_print(state,args),"#);
        text.push_str(r#"s if s.starts_with("@_string.") => formatter_call(&s[9..],args),"#);
        text.push_str(r#""@fcntl.fcntl"=>fcntl_integer(state,args),"#);
        text.push_str(r#""@grp.getgrnam"|"@pwd.getpwnam"|"@pwd.getpwuid"|"@posix.getuid"=>account_db::call(slot,state,args),"#);
        text.push_str(r#"s if s.starts_with("@math.")=>math_call(&s[6..],state,args),"#);
        text.push_str(r#""@sys.intern"=>intern_call(args),"#);
        text.push_str(r#""@sys.call_tracing"|"@sys.settrace"|"@sys.gettrace"|"@sys.setprofile"|"@sys.getprofile"=>state.hook_call(slot,args),"#);
        text.push_str(r#""@sys.get_asyncgen_hooks"|"@sys.set_asyncgen_hooks"=>state.asyncgen_hooks(slot,args),"#);
        text.push_str(r#""@sys.audit"|"@sys.addaudithook"=>state.audit_call(slot,args),"#);
        text.push_str(r#""@sys._getframe"=>{if !args.keywords.is_empty() || args.pos.len()>1{return Err("TypeError: _getframe takes at most one positional argument".into());}Ok(get_frame(args.pos.into_iter().next().unwrap_or(Value::Int("0".into())))?)}, "#);
        for f in &self.functions {
            let defaults = f
                .defaults
                .iter()
                .map(|v| {
                    v.as_ref()
                        .map_or("None".into(), |e| format!("Some({})", emit_expr(e)))
                })
                .collect::<Vec<_>>()
                .join(",");
            let names = &f.params[..f.defaults.len()];
            text.push_str(&format!("{:?}=>{{let mut argv=args.bind(&{names:?},{},{},vec![{defaults}],{},{})?.into_iter();{}(state,{})}},",
                f.name,f.positional,f.positional_only,f.varargs,f.kwargs,ident(&f.name),vec!["argv.next().unwrap()";f.params.len()].join(",")));
        }
        text.push_str("_=>Err(\"TypeError: unknown callable\".into())}}\n");
        let frame = |module: &str| {
            if self.trace_frames && !matches!(module, "tracemalloc" | "linecache") {
                self.source_paths
                    .get(module)
                    .map(|p| format!("let _frame=TraceFrameGuard::enter({p:?});"))
                    .unwrap_or_default()
            } else {
                String::new()
            }
        };
        let source_frame = |module: &str, name: &str, slot: &str, locals: &str| {
            if self.execution_frames {
                self.source_paths.get(module).map(|path| format!("let source_frame=PythonFrame::new({module:?},{path:?},{name:?},{slot:?},{locals});")).unwrap_or_default()
            } else {
                String::new()
            }
        };
        let module_body = |module: &str, body: &[Stmt]| {
            let mut guard = frame(module);
            let setup = source_frame(module, "<module>", module, "None");
            if !setup.is_empty() {
                guard.push_str(&setup);
                guard.push_str("let _active=source_frame.enter(false);");
            }
            let code = emit_body(body);
            if self.hooks && !setup.is_empty() {
                format!("{guard}source_frame.execute(state,||->Result<(),PyError>{{{code}Ok(())}},|_|Value::None)?;")
            } else {
                format!("{guard}{code}")
            }
        };
        for f in &self.functions {
            let mut guard = frame(&f.module);
            let setup = source_frame(
                &f.module,
                f.qualname.rsplit('.').next().unwrap(),
                &f.name,
                "Some(&locals)",
            );
            let generator = contains_yield(&f.body);
            if !setup.is_empty() {
                if !generator {
                    guard.push_str(&setup);
                }
                guard.push_str(&format!("let _active=source_frame.enter({generator});"));
            }
            let params = f
                .params
                .iter()
                .map(|n| format!("{}: Value", ident(n)))
                .collect::<Vec<_>>()
                .join(", ");
            text.push_str(&format!(
                "fn {}(state: &State, {params}) -> Result<Value, PyError> {{\n",
                ident(&f.name)
            ));
            if !self.execution_frames && !self.hooks && !f.coroutine && f.captures.is_empty() {
                if let Some(body) = emit_direct_body(f) {
                    text.push_str(&guard);
                    text.push_str(&body);
                    text.push_str("}\n");
                    continue;
                }
            }
            text.push_str(&format!(
                "    let locals = Locals::default();\n{}{}{}}}\n",
                if generator || f.coroutine {""} else {&guard},
                f.params.iter().map(|n| format!("    locals.insert({n:?}.into(), {});\n", ident(n))).collect::<String>(),
                if f.coroutine {
                    let mut resume_guard = frame(&f.module);
                    if !setup.is_empty() {resume_guard.push_str("let _active=source_frame.enter(true);");}
                    if let Some(code)=GeneratorCode::generate_coroutine(f,&resume_guard,&setup,self.hooks && !setup.is_empty()) {code} else {
                    let mut body=emit_body(&f.body);
                    if self.hooks && !setup.is_empty() {body=format!("source_frame.execute(state,||{{{body}}},Value::clone)");}
                    format!("Ok(NativeCoroutine::create({:?},{},Box::new(move |state|{{{guard}{body}}})))",f.qualname,f.code_info(false))}
                } else if generator {GeneratorCode::generate(&f.body,&guard,&setup,self.hooks && !setup.is_empty()).expect("validated generator")}else if self.hooks && !setup.is_empty(){format!("source_frame.execute(state,||{{{}}},Value::clone)",emit_body(&f.body))}else{emit_body(&f.body)}
            ));
        }
        text.push_str(&format!(
            "const TRACK_MODULES: bool = {};\n",
            self.source_paths.contains_key("sys")
        ));
        text.push_str(
            "fn prepare_symbols(module: &'static str) { let names: &[&str] = match module {",
        );
        for (module, names) in &self.code_strings {
            text.push_str(&format!(
                "{module:?} => &{:?},",
                names.iter().collect::<Vec<_>>()
            ));
        }
        text.push_str("_=>&[],}; for &name in names { Value::intern_symbol(name); } }\n");
        text.push_str("fn initialize(name:&'static str,state:&State)->Result<(),PyError>{if name==\"@os-path\" { initialize(\"posixpath\",state)?; return state.bind_os_path(); } if !state.begin_module(name)? {return Ok(())} prepare_symbols(name); let result=(||{match name {");
        for (name, body) in &self.initializers {
            text.push_str(&format!("{name:?}=>{{{}}},", module_body(name, body)));
        }
        text.push_str(r#""time"=>refresh_timezone(state)?,"#);
        text.push_str(
            "_=>(),} Ok(())})(); if result.is_err(){state.failed_module(name);} else {match name {",
        );
        for (child, slot) in &self.child_publications {
            text.push_str(&format!(
                "{child:?}=>state.insert({slot:?}.into(),Value::Module(name)),"
            ));
        }
        text.push_str("_=>(),}}result}\n");
        text.push_str(&format!(
            "fn run(state:&State) -> Result<(), PyError> {{\nprepare_symbols(\"__main__\");\n{}    Ok(())\n}}\n",
            module_body("__main__", &self.body)
        ));
        if let Some(handler) = http_handler {
            text.push_str(&format!(
                "const HTTP_HANDLER: &str = {:?};\n",
                crate::linker::symbol("__main__", handler)
            ));
            text.push_str(
                "mod application_http {use super::{run, State, Value, PyError, HTTP_HANDLER};\n",
            );
            text.push_str("#[cfg(app_form)] mod form {use super::Value;\n");
            text.push_str(include_str!("upload_name.rs"));
            text.push_str(include_str!("application_form.rs"));
            text.push_str(include_str!("application_accept.rs"));
            text.push_str("}\n");
            text.push_str(include_str!("application_http.rs"));
            text.push_str("}\nfn main() { application_http::serve(); }\n");
        } else {
            text.push_str("fn main(){let state=State::new(); let status=run(&state).err().map_or(0,|error|error.exit_status(&state)); if USE_WEAKREF {state.drain_weak_callbacks();} state.run_exit_funcs(); if status!=0 {std::process::exit(status);}}\n");
        }
        text
    }
}
