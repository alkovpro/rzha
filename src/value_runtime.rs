// Native data helpers, not an opcode interpreter. Int holds canonical decimal digits.
use std::convert::{TryFrom, TryInto};
type SharedMap = std::rc::Rc<std::cell::RefCell<Vec<(Value, Value)>>>;
struct WeakClass {
    name: String,
    fields: std::rc::Weak<std::cell::RefCell<Vec<(Value, Value)>>>,
    bases: std::rc::Weak<Value>,
}
trait NativeByteRegion: std::any::Any {
    fn len(&self) -> Result<usize, String>;
    fn read(&self, range: std::ops::Range<usize>) -> Result<Vec<u8>, String>;
    fn write(&mut self, range: std::ops::Range<usize>, data: &[u8]) -> Result<(), String>;
}
fn byte_region_bounds(
    start: &Value,
    stop: &Value,
    len: usize,
) -> Result<std::ops::Range<usize>, String> {
    let bound = |v: &Value, default| {
        if v == &Value::None {
            Ok(default)
        } else {
            v.offset(len).map(|i| i.clamp(0, len as i128) as usize)
        }
    };
    let first = bound(start, 0)?;
    Ok(first..bound(stop, len)?.max(first))
}
struct NativeArray {
    code: char,
    width: usize,
    bytes: Vec<u8>,
}
struct InstanceData(
    Value,
    SharedMap,
    AllocationStamp,
    WeakLinks,
    std::cell::RefCell<Vec<(String, Value)>>,
    std::cell::RefCell<Option<Box<dyn std::any::Any>>>,
);
impl PartialEq for InstanceData {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

// A separately retained instance namespace (including its views and iterators)
// keeps the instance alive. Its own bound methods can then use weak back-edges.
#[derive(Clone, PartialEq)]
struct MapHandle {
    entries: SharedMap,
    owner: Option<std::rc::Rc<InstanceData>>,
    default_factory: Option<std::cell::RefCell<Value>>,
    ordered: bool,
}
impl MapHandle {
    fn owned_by(obj: &std::rc::Rc<InstanceData>) -> std::rc::Rc<Self> {
        std::rc::Rc::new(Self {
            entries: obj.1.clone(),
            owner: Some(obj.clone()),
            default_factory: None,
            ordered: false,
        })
    }
}
impl std::ops::Deref for MapHandle {
    type Target = SharedMap;
    fn deref(&self) -> &SharedMap {
        &self.entries
    }
}
enum Receiver {
    Strong(Box<Value>),
    InNamespace(std::rc::Weak<InstanceData>),
    InModule(std::rc::Weak<DetachedModule>),
}
impl Receiver {
    fn value(&self) -> Value {
        match self {
            Self::Strong(value) => (**value).clone(),
            Self::InModule(weak) => {
                Value::DetachedModule(weak.upgrade().expect("module owns its native method"))
            }
            Self::InNamespace(weak) => Value::Instance(
                weak.upgrade()
                    .expect("instance namespace owns its receiver"),
            ),
        }
    }
}
impl Clone for Receiver {
    fn clone(&self) -> Self {
        Self::Strong(Box::new(self.value()))
    }
}
impl PartialEq for Receiver {
    fn eq(&self, other: &Self) -> bool {
        equal(&self.value(), &other.value())
    }
}
type FallibleIter = Box<dyn Iterator<Item = Result<Value, String>>>;
type PythonIter = Box<dyn Iterator<Item = Result<Value, PyError>>>;
#[derive(Clone)]
struct SharedIter(std::rc::Rc<std::cell::RefCell<PythonIter>>);
impl PartialEq for SharedIter {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}
#[derive(Clone)]
struct SqliteConnection(std::rc::Rc<dyn Fn(Value, Value, bool) -> Result<Value, PyError>>);
impl PartialEq for SqliteConnection {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}
#[derive(Clone)]
struct PlainObject(std::rc::Rc<AllocationStamp>);
impl PartialEq for PlainObject {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}
struct DetachedModule {
    fields: std::rc::Rc<MapHandle>,
    builtin: Option<&'static str>,
    executed: std::cell::Cell<bool>,
}
impl PartialEq for DetachedModule {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
#[derive(Clone, PartialEq)]
enum Value {
    DetachedModule(std::rc::Rc<DetachedModule>),
    Contextual(ContextValue),
    Coroutine(std::rc::Rc<NativeCoroutine>),
    ExceptionTrace(std::rc::Rc<TraceNode>),
    Cell(ClosureCell),
    Union(std::rc::Rc<Vec<Value>>),
    WeakRef(std::rc::Rc<WeakReference>),
    Nested(std::rc::Rc<NestedFunction>),
    Object(PlainObject),
    Lock(PrimitiveLock),
    Poll(PollObject),
    SqliteConnection(SqliteConnection),
    StringIO(StringStream),
    OutputStream(bool, bool),
    InputStream(bool),
    File(FileStream),
    Namespace(std::rc::Rc<MapHandle>),
    Traceback(std::rc::Rc<Vec<TraceSite>>),
    TraceFrame(TraceSite),
    Frame(std::rc::Rc<PythonFrame>),
    Code(SourceCode),
    Compiled(std::rc::Rc<CompiledPattern>),
    Pattern(&'static DelimiterPattern),
    Match(std::rc::Rc<RegexMatch>),
    EnumType(&'static EnumSpec),
    EnumMember(&'static EnumSpec, usize),
    FlagCombination(
        &'static EnumSpec,
        String,
        Option<String>,
        Option<std::rc::Rc<()>>,
    ),
    Uuid(u128),
    Module(&'static str),
    Inspect(std::rc::Rc<InspectValue>),
    Iterator(&'static str, SharedIter),
    BuiltinType(&'static str),
    Set(bool, std::rc::Rc<std::cell::RefCell<Vec<Value>>>),
    Mapping(&'static str, std::rc::Rc<MapHandle>),
    SlotDescriptor(String, String),
    Descriptor(String, String),
    List(
        std::rc::Rc<std::cell::RefCell<Vec<Value>>>,
        Option<std::rc::Rc<InstanceData>>,
    ),
    Tuple(Vec<Value>),
    Record(&'static str, Vec<Value>),
    Str(std::rc::Rc<str>),
    Bytes(Vec<u8>),
    ByteArray(std::rc::Rc<std::cell::RefCell<Vec<u8>>>),
    Deque(std::rc::Rc<PyDeque>),
    BoundAppend(std::rc::Rc<std::cell::RefCell<Vec<Value>>>),
    Calendar(Calendar),
    Zone(Zone),
    Class(String, SharedMap, std::rc::Rc<Value>),
    Instance(std::rc::Rc<InstanceData>),
    MethodDescriptor(&'static str, &'static str, &'static str),
    UserCallable(&'static str, &'static str, Option<Receiver>),
    BoundContains(Box<Value>),
    Exception(std::rc::Rc<ExceptionData>),
    Delta(i128),
    Float(f64),
    Int(String),
    Bool(bool),
    NotImplemented,
    None,
}
impl Value {
    fn callable(&self) -> bool {
        match self {
            Self::MethodDescriptor(_, _, "property" | "readwrite_property") => false,
            Self::UserCallable(..)
            | Self::Nested(_)
            | Self::EnumType(_)
            | Self::WeakRef(_)
            | Self::Class(..)
            | Self::BuiltinType(_)
            | Self::MethodDescriptor(..)
            | Self::BoundAppend(_)
            | Self::BoundContains(_) => true,
            Self::Instance(obj) => obj.0.class_member("__call__").is_some(),
            Self::Inspect(v) => matches!(
                v.as_ref(),
                InspectValue::LruWrapper(..)
                    | InspectValue::LruDecorator(..)
                    | InspectValue::LruMethod(..)
                    | InspectValue::KeyWrapper(..)
                    | InspectValue::Getter(..)
                    | InspectValue::BoundFunction(..)
                    | InspectValue::GenericAlias { .. }
                    | InspectValue::Partial(
                        PartialBinding::Plain
                            | PartialBinding::BoundPartial(_)
                            | PartialBinding::Method(_),
                        ..
                    )
                    | InspectValue::CacheMethod(..)
                    | InspectValue::Unwrapped(..)
            ),
            _ => false,
        }
    }

    fn type_name(&self) -> &str {
        match self {
            Self::ExceptionTrace(_) => "traceback",
            Self::WeakRef(_) => "ReferenceType",
            Self::Union(_) => "UnionType",
            Self::Cell(_) => "cell",
            Self::Nested(_) => "function",
            Self::Traceback(_) => "Traceback",
            Self::Frame(_) => "frame",
            Self::Contextual(v) => v.type_name(),
            Self::Coroutine(c) => c.kind,
            Self::Code(_) => "code",
            Self::TraceFrame(_) => "Frame",
            Self::Namespace(_) => "SimpleNamespace",
            Self::File(f) => f.kind(),
            Self::InputStream(true) => "BufferedReader",
            Self::StringIO(_) => "StringIO",
            Self::SqliteConnection(_) => "Connection",
            Self::Poll(_) => "poll",
            Self::Lock(_) => "lock",
            Self::OutputStream(_, true) => "BufferedWriter",
            Self::InputStream(false) | Self::OutputStream(_, false) => "TextIOWrapper",
            Self::Object(_) => "object",
            Self::Match(_) => "Match",
            Self::Compiled(_) | Self::Pattern(_) => "Pattern",
            Self::EnumType(_) => "EnumType",
            Self::EnumMember(spec, _) | Self::FlagCombination(spec, ..) => spec.name,
            Self::Module(_) | Self::DetachedModule(_) => "module",
            Self::Uuid(_) => "UUID",
            Self::Inspect(v) => v.class().rsplit('.').next().unwrap(),
            Self::Set(frozen, _) => {
                if *frozen {
                    "frozenset"
                } else {
                    "set"
                }
            }
            Self::Iterator(kind, _) => kind,
            Self::Mapping("dict", map) if map.ordered => "OrderedDict",
            Self::Mapping("dict", map) if map.default_factory.is_some() => "defaultdict",
            Self::Mapping(kind, _) => kind,
            Self::Descriptor(owner, key) if owner == "function" && key == "__globals__" => {
                "member_descriptor"
            }
            Self::SlotDescriptor(..) => "member_descriptor",
            Self::Descriptor(..) => "getset_descriptor",
            Self::Deque(_) => "deque",
            Self::List(_, Some(obj)) => match &obj.0 {
                Self::Class(name, ..) => name.rsplit('.').next().unwrap(),
                _ => unreachable!(),
            },
            Self::List(_, None) => "list",
            Self::Tuple(_) => "tuple",
            Self::Record(k, _) => k.rsplit('.').next().unwrap(),
            Self::Str(_) => "str",
            Self::ByteArray(_) => "bytearray",
            Self::Bytes(_) => "bytes",
            Self::BoundAppend(_) => "builtin_function_or_method",
            Self::Calendar(c) => c.kind,
            Self::Zone(_) => "timezone",
            Self::BuiltinType(_) | Self::Class(..) => "type",
            Self::Delta(_) => "timedelta",
            Self::Float(_) => "float",
            Self::Int(_) => "int",
            Self::Bool(_) => "bool",
            Self::NotImplemented => "NotImplementedType",
            Self::None => "NoneType",
            Self::MethodDescriptor(_, _, "readwrite_property") => "property",
            Self::MethodDescriptor(_, _, kind) => kind,
            Self::UserCallable(
                "@list_sort" | "@deque_method" | "@text_method" | "@stringio_method"
                | "@poll_method" | "@lock_method" | "@stream_method" | "@bytearray_copy"
                | "@list_copy" | "@set_copy" | "@dict_copy" | "@dict_fromkeys" | "@object_getstate"
                | "@type_prepare",
                _,
                Some(_),
            ) => "builtin_function_or_method",
            Self::UserCallable(
                "@_socket.inet_pton" | "@_socket.inet_ntop" | "@select.poll" | "@select.select"
                | "@math.ceil" | "@str.maketrans" | "@sys.intern",
                _,
                None,
            ) => "builtin_function_or_method",
            Self::UserCallable(slot, _, None)
                if slot.starts_with("@hash.")
                    || slot.starts_with("@builtin.")
                    || slot.starts_with("@posix.")
                    || slot.starts_with("@sys.") =>
            {
                "builtin_function_or_method"
            }
            Self::UserCallable("@object_str" | "@iter_next", _, Some(_)) => "method-wrapper",
            Self::UserCallable(_, _, Some(_)) => "method",
            Self::UserCallable(slot, _, None) if cache_size(slot).is_some() => "_lru_cache_wrapper",
            Self::UserCallable(_, _, None) => "function",
            Self::BoundContains(_) => "builtin_function_or_method",
            Self::Instance(e) => match &e.0 {
                Self::Class(name, ..) => name.rsplit('.').next().unwrap(),
                _ => unreachable!(),
            },
            Self::Exception(e) => match &e.class {
                Self::BuiltinType(name) => name,
                Self::Class(name, ..) => name.rsplit('.').next().unwrap(),
                _ => unreachable!(),
            },
        }
    }
    fn runtime_type(&self) -> Self {
        let name = match self {
            Self::ExceptionTrace(_) => "traceback",
            Self::WeakRef(_) => "weakref.ReferenceType",
            Self::Union(_) => "types.UnionType",
            Self::Cell(_) => "cell",
            Self::Nested(_) => "function",
            Self::Traceback(_) => "tracemalloc.Traceback",
            Self::Frame(_) => "frame",
            Self::Contextual(x) => match x {
                ContextValue::Map(_) => "_contextvars.Context",
                ContextValue::Var(_) => "_contextvars.ContextVar",
                ContextValue::Token(_) => "_contextvars.Token",
                ContextValue::Missing => "Token.MISSING",
            },
            Self::Coroutine(c) => c.kind,
            Self::Code(_) => "code",
            Self::TraceFrame(_) => "tracemalloc.Frame",
            Self::Namespace(_) => "types.SimpleNamespace",
            Self::File(f) => match f.kind() {
                "TextIOWrapper" => "_io.TextIOWrapper",
                "FileIO" => "_io.FileIO",
                "BufferedWriter" => "_io.BufferedWriter",
                "BufferedRandom" => "_io.BufferedRandom",
                _ => "_io.BufferedReader",
            },
            Self::InputStream(true) => "_io.BufferedReader",
            Self::StringIO(_) => "_io.StringIO",
            Self::SqliteConnection(_) => "sqlite3.Connection",
            Self::Poll(_) => "select.poll",
            Self::Lock(_) => "_thread.lock",
            Self::OutputStream(_, true) => "_io.BufferedWriter",
            Self::InputStream(false) | Self::OutputStream(_, false) => "_io.TextIOWrapper",
            Self::Object(_) => "object",
            Self::Match(_) => "re.Match",
            Self::Compiled(_) | Self::Pattern(_) => "re.Pattern",
            Self::EnumType(_) => "enum.EnumType",
            Self::EnumMember(spec, _) | Self::FlagCombination(spec, ..) => {
                return Self::EnumType(spec)
            }
            Self::Module(_) | Self::DetachedModule(_) => "module",
            Self::Uuid(_) => "uuid.UUID",
            Self::Inspect(v) => v.class(),
            Self::MethodDescriptor(_, _, "readwrite_property") => "property",
            Self::MethodDescriptor(_, _, kind) => kind,
            Self::UserCallable(
                "@list_sort" | "@deque_method" | "@text_method" | "@stringio_method"
                | "@poll_method" | "@lock_method" | "@stream_method" | "@bytearray_copy"
                | "@list_copy" | "@set_copy" | "@dict_copy" | "@dict_fromkeys" | "@object_getstate"
                | "@type_prepare",
                _,
                Some(_),
            ) => "builtin_function_or_method",
            Self::UserCallable(
                "@_socket.inet_pton" | "@_socket.inet_ntop" | "@select.poll" | "@select.select"
                | "@math.ceil" | "@str.maketrans" | "@sys.intern",
                _,
                None,
            ) => "builtin_function_or_method",
            Self::UserCallable(slot, _, None)
                if slot.starts_with("@hash.")
                    || slot.starts_with("@builtin.")
                    || slot.starts_with("@posix.")
                    || slot.starts_with("@sys.") =>
            {
                "builtin_function_or_method"
            }
            Self::UserCallable("@object_str" | "@iter_next", _, Some(_)) => "method-wrapper",
            Self::UserCallable(_, _, Some(_)) => "method",
            Self::UserCallable(slot, _, None) if cache_size(slot).is_some() => {
                "functools._lru_cache_wrapper"
            }
            Self::UserCallable(_, _, None) => "function",
            Self::BoundContains(_) => "builtin_function_or_method",
            Self::Instance(e) => return e.0.clone(),
            Self::Exception(e) => return e.class.clone(),
            Self::Set(frozen, _) => {
                if *frozen {
                    "frozenset"
                } else {
                    "set"
                }
            }
            Self::Iterator(kind, _) => match *kind {
                "count" => "itertools.count",
                "islice" => "itertools.islice",
                "zip_longest" => "itertools.zip_longest",
                "product" => "itertools.product",
                "TokenizerIter" => "_tokenize.TokenizerIter",
                "permutations" => "itertools.permutations",
                "generator" | "callable_iterator" | "formatteriterator" | "fieldnameiterator" => {
                    kind
                }
                "repeat" => "itertools.repeat",
                "starmap" => "itertools.starmap",
                "chain" => "itertools.chain",
                _ => kind,
            },
            Self::Mapping("dict", map) if map.ordered => "collections.OrderedDict",
            Self::Mapping("dict", map) if map.default_factory.is_some() => {
                "collections.defaultdict"
            }
            Self::Mapping(kind, _) => kind,
            Self::Descriptor(owner, key) if owner == "function" && key == "__globals__" => {
                "member_descriptor"
            }
            Self::SlotDescriptor(..) => "member_descriptor",
            Self::Descriptor(..) => "getset_descriptor",
            Self::Deque(_) => "collections.deque",
            Self::List(_, Some(obj)) => return obj.0.clone(),
            Self::List(_, None) => "list",
            Self::Tuple(_) => "tuple",
            Self::Record(k, _) => k,
            Self::Str(_) => "str",
            Self::ByteArray(_) => "bytearray",
            Self::Bytes(_) => "bytes",
            Self::BoundAppend(_) => "builtin_function_or_method",
            Self::Calendar(c) => match c.kind {
                "date" => "datetime.date",
                "time" => "datetime.time",
                _ => "datetime.datetime",
            },
            Self::Zone(_) => "datetime.timezone",
            Self::Delta(_) => "datetime.timedelta",
            Self::Class(..) | Self::BuiltinType(_) => "type",
            Self::Float(_) => "float",
            Self::Int(_) => "int",
            Self::Bool(_) => "bool",
            Self::NotImplemented => "NotImplementedType",
            Self::None => "NoneType",
        };
        Self::BuiltinType(name)
    }
    fn is_class(&self) -> bool {
        matches!(
            self,
            Self::BuiltinType(_) | Self::Class(..) | Self::EnumType(_)
        )
    }
    fn base_type(&self) -> Option<Self> {
        let name = match self {
            Self::EnumType(spec) if spec.flags => "enum.IntFlag",
            Self::EnumType(spec) if spec.string => "enum.StrEnum",
            Self::EnumType(spec) if spec.integer => "enum.IntEnum",
            Self::EnumType(_) => "enum.Enum",
            Self::Class(_, _, parent) => {
                return match parent.as_ref() {
                    Self::Tuple(bases) => bases.first().cloned(),
                    base => Some(base.clone()),
                }
            }
            Self::BuiltinType(name) => match *name {
                "object" => return None,
                "enum.EnumType" => "type",
                "enum.StrEnum" => "str",
                "bool" | "inspect._ParameterKind" | "enum.IntEnum" | "enum.IntFlag" => "int",
                "NotImplementedError" => "RuntimeError",
                "sqlite3.IntegrityError" | "sqlite3.OperationalError" => "sqlite3.DatabaseError",
                "sqlite3.DatabaseError" => "Exception",
                "UnicodeDecodeError" => "UnicodeError",
                "UnicodeError" => "ValueError",
                "KeyError" | "IndexError" => "LookupError",
                "ResourceWarning" | "UserWarning" | "DeprecationWarning" => "Warning",
                "FileNotFoundError" | "PermissionError" | "IsADirectoryError"
                | "InterruptedError" | "ChildProcessError" | "TimeoutError" => "OSError",
                "ModuleNotFoundError" => "ImportError",
                "OverflowError" | "ZeroDivisionError" => "ArithmeticError",
                "ArithmeticError" => "Exception",
                "EOFError" | "LookupError" | "ValueError" | "Warning" | "ImportError"
                | "OSError" | "RuntimeError" | "TypeError" | "AttributeError" | "StopIteration"
                | "StopAsyncIteration" => "Exception",
                "SystemExit" | "Exception" => "BaseException",
                "collections.defaultdict" | "collections.OrderedDict" => "dict",
                "datetime.datetime" => "datetime.date",
                "datetime.timezone" => "datetime.tzinfo",
                "inspect.FrameInfo" | "dis.Positions" | "inspect.Attribute" | "asyncgen_hooks"
                | "time.struct_time" | "sys.version_info" | "sys.flags" | "grp.struct_group"
                | "pwd.struct_passwd" => "tuple",
                _ => "object",
            },
            _ => return None,
        };
        Some(Self::BuiltinType(name))
    }
    fn direct_bases(&self) -> Vec<Self> {
        if let Self::Class(_, _, parent) = self {
            if let Self::Tuple(bases) = parent.as_ref() {
                return bases.clone();
            }
        }
        self.base_type().into_iter().collect()
    }
    fn class_order(&self) -> Result<Vec<Self>, String> {
        let bases = self.direct_bases();
        let mut result = vec![self.clone()];
        if bases.len() < 2 {
            if let Some(base) = bases.first() {
                result.extend(base.class_order()?);
            }
            return Ok(result);
        }
        let mut orders = bases
            .iter()
            .map(Self::class_order)
            .collect::<Result<Vec<_>, _>>()?;
        orders.push(bases);
        while orders.iter().any(|order| !order.is_empty()) {
            let head = orders
                .iter()
                .filter_map(|order| order.first())
                .find(|candidate| {
                    !orders
                        .iter()
                        .any(|order| order.iter().skip(1).any(|item| equal(item, candidate)))
                })
                .cloned()
                .ok_or("TypeError: inconsistent method resolution order")?;
            for order in &mut orders {
                if order.first().is_some_and(|first| equal(first, &head)) {
                    order.remove(0);
                }
            }
            result.push(head);
        }
        Ok(result)
    }
    fn subclass(&self, target: &Self) -> Result<bool, String> {
        if let Self::Union(members) = target {
            return self.subclass(&Self::Tuple(members.as_ref().clone()));
        }
        if let Self::Tuple(items) = target {
            for item in items {
                if self.subclass(item)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        if !target.is_class() {
            return Err("TypeError: expected a type or tuple of types".into());
        }
        let mut current = Some(self.clone());
        while let Some(c) = current {
            if NATIVE_IO_REGISTRATIONS {
                if let Self::Class(abc, ..) = target {
                    let group = match &c {
                        Self::BuiltinType("_io.StringIO" | "_io.TextIOWrapper") => {
                            Some("io.TextIOBase")
                        }
                        Self::BuiltinType("_io.FileIO") => Some("io.RawIOBase"),
                        Self::BuiltinType(
                            "_io.BufferedReader" | "_io.BufferedWriter" | "_io.BufferedRandom",
                        ) => Some("io.BufferedIOBase"),
                        Self::Class(name, ..) if name == "_io.BytesIO" => Some("io.BufferedIOBase"),
                        _ => None,
                    };
                    if group.is_some_and(|base| abc == "io.IOBase" || abc == base) {
                        return Ok(true);
                    }
                }
            }
            if equal(&c, target)
                || matches!(
                    (&c, target),
                    (
                        Self::BuiltinType("enum.IntEnum" | "enum.IntFlag" | "enum.StrEnum"),
                        Self::BuiltinType("enum.Enum")
                    )
                )
            {
                return Ok(true);
            }
            if let Self::Class(_, _, bases) = &c {
                if let Self::Tuple(parents) = bases.as_ref() {
                    for parent in parents {
                        if parent.subclass(target)? {
                            return Ok(true);
                        }
                    }
                    return Ok(false);
                }
            }
            current = c.base_type();
        }
        Ok(false)
    }
    fn type_operation(name: &str, state: &State, mut args: Vec<Self>) -> Result<Self, PyError> {
        match (name, args.as_slice()) {
            ("isinstance", [value, target]) => {
                Ok(Self::Bool(value.runtime_type().subclass(target)?))
            }
            ("issubclass", [value, target]) if value.is_class() => {
                Ok(Self::Bool(value.subclass(target)?))
            }
            ("type", [value]) => Ok(value.runtime_type()),
            ("set" | "frozenset", [] | [_]) => {
                let result = Self::empty_set(name == "frozenset");
                if let Some(iterable) = args.pop() {
                    for v in iterable.iter_values()? {
                        result.set_insert(v)?
                    }
                }
                Ok(result)
            }
            ("bool", []) => Ok(Self::Bool(false)),
            ("bool", [value]) => Ok(Self::Bool(value.truth())),
            ("tuple" | "list", [] | [_]) => {
                let values = match args.pop() {
                    Some(v) => v.checked_iter_in(state)?.collect::<Result<Vec<_>, _>>()?,
                    None => Vec::new(),
                };
                Ok(if name == "tuple" {
                    Self::Tuple(values)
                } else {
                    Self::list(values)
                })
            }
            _ => Err(format!("TypeError: invalid arguments for {name}").into()),
        }
    }
    fn pair_iter(
        enumerate: bool,
        args: Vec<Self>,
    ) -> Result<Box<dyn Iterator<Item = Result<Value, String>>>, String> {
        if enumerate {
            if !(1..=2).contains(&args.len()) {
                return Err("TypeError: enumerate requires one or two arguments".into());
            }
            let mut args = args.into_iter();
            let source = args.next().unwrap();
            let start = args.next().unwrap_or(Self::Int("0".into()));
            let mut index = Self::Int(
                start
                    .number()
                    .ok_or("TypeError: enumerate start requires an integer")?
                    .into(),
            );
            return Ok(Box::new(source.checked_iter()?.map(move |item| {
                let row = Self::Tuple(vec![index.clone(), item?]);
                index = index.clone().add(Self::Int("1".into()))?;
                Ok(row)
            })));
        }
        let mut iters = args
            .into_iter()
            .map(Self::checked_iter)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Box::new(std::iter::from_fn(move || {
            if iters.is_empty() {
                return None;
            }
            let mut row = Vec::with_capacity(iters.len());
            for iter in &mut iters {
                match iter.next()? {
                    Ok(v) => row.push(v),
                    Err(e) => return Some(Err(e)),
                }
            }
            Some(Ok(Self::Tuple(row)))
        })))
    }
    fn iter_call(op: &str, mut args: Vec<Self>) -> Result<Self, String> {
        let (kind, iter): (&'static str, FallibleIter) = match op {
            "map_capitalize" if args.len() == 1 => {
                let source = args.pop().unwrap().checked_iter()?;
                (
                    "map",
                    Box::new(source.map(|value| value?.capitalize_string())),
                )
            }
            "map_iter" if args.len() == 1 => {
                let source = args.pop().unwrap().checked_iter()?;
                ("map", Box::new(source.map(|item| item?.as_iterator())))
            }
            "map_intern" if args.len() == 1 => {
                let source = args.pop().unwrap().checked_iter()?;
                ("map", Box::new(source.map(|value| value?.intern_string())))
            }
            "repeat" if (1..=2).contains(&args.len()) => {
                let mut count = if args.len() == 2 {
                    let n = args.pop().unwrap();
                    Some(
                        n.number()
                            .ok_or("TypeError: repeat count requires an integer")?
                            .parse::<isize>()
                            .map_err(|_| "OverflowError: repeat count too large")?,
                    )
                } else {
                    None
                };
                let value = args.pop().unwrap();
                (
                    "repeat",
                    Box::new(std::iter::from_fn(move || {
                        if let Some(n) = &mut count {
                            if *n <= 0 {
                                return None;
                            }
                            *n -= 1
                        }
                        Some(Ok(value.clone()))
                    })),
                )
            }
            "starmap" if args.len() == 1 => {
                let rows = args.pop().unwrap().checked_iter()?;
                (
                    "starmap",
                    Box::new(rows.map(|row| {
                        let args = row?.checked_iter()?.collect::<Result<Vec<_>, _>>()?;
                        Self::iter_call("repeat", args)
                    })),
                )
            }
            "chain" | "chain_from_iterable" if op == "chain" || args.len() == 1 => {
                let mut source = if op == "chain" {
                    Self::Tuple(args)
                } else {
                    args.pop().unwrap()
                }
                .checked_iter()?;
                let mut inner: Option<FallibleIter> = None;
                let mut done = false;
                (
                    "chain",
                    Box::new(std::iter::from_fn(move || loop {
                        if done {
                            return None;
                        }
                        if let Some(iter) = &mut inner {
                            if let Some(value) = iter.next() {
                                return Some(value);
                            }
                        }
                        match source.next() {
                            Some(Ok(v)) => match v.checked_iter() {
                                Ok(it) => inner = Some(it),
                                Err(e) => {
                                    done = true;
                                    return Some(Err(e));
                                }
                            },
                            Some(Err(e)) => {
                                done = true;
                                return Some(Err(e));
                            }
                            None => {
                                done = true;
                                return None;
                            }
                        }
                    })),
                )
            }
            _ => return Err(format!("TypeError: invalid arguments to {op}")),
        };
        Ok(Self::lazy_iterator(kind, iter))
    }
    fn lazy_iterator(name: &'static str, items: FallibleIter) -> Self {
        Self::python_iterator(name, Box::new(items.map(|v| v.map_err(PyError::from))))
    }
    fn python_iterator(name: &'static str, items: PythonIter) -> Self {
        Self::Iterator(
            name,
            SharedIter(std::rc::Rc::new(std::cell::RefCell::new(items))),
        )
    }
    fn as_iterator(self) -> Result<Value, String> {
        let kind = match &self {
            Self::Iterator(..) => return Ok(self),
            Self::Inspect(v) if matches!(v.as_ref(), InspectValue::GenericAlias { .. }) => {
                "generic_alias_iterator"
            }
            Self::Contextual(ContextValue::Map(c)) => return Ok(c.values("keys")),
            Self::List(_, _) => "list_iterator",
            Self::Tuple(_) | Self::Record(..) => "tuple_iterator",
            Self::Str(_) => "str_iterator",
            Self::Bytes(_) => "bytes_iterator",
            Self::ByteArray(_) => "bytearray_iterator",
            Self::Set(..) => "set_iterator",
            Self::Mapping("dict_values", _) => "dict_valueiterator",
            Self::Mapping("dict_items", _) => "dict_itemiterator",
            Self::Mapping(..) => "dict_keyiterator",
            Self::Deque(_) => "_deque_iterator",
            _ => {
                return Err(format!(
                    "TypeError: '{}' object is not iterable",
                    self.type_name()
                ))
            }
        };
        Ok(Self::lazy_iterator(
            kind,
            Box::new(self.checked_iter()?.fuse()),
        ))
    }
    fn next_in(self, state: &State, default: Option<Self>) -> Result<Self, PyError> {
        if let Self::Iterator(..) = self {
            return self.next_python_item(default);
        }
        let method = self
            .runtime_type()
            .class_member("__next__")
            .ok_or("TypeError: expected an iterator")?;
        match self
            .bind_member(method, state)?
            .user_call(state, Vec::new())
        {
            Err(err) if err.matches_kind("StopIteration") => default.ok_or(err),
            other => other,
        }
    }
    fn next_item(&self, default: Option<Self>) -> Result<Self, String> {
        self.next_python_item(default)
            .map_err(|err| err.to_string())
    }
    fn next_python_item(&self, default: Option<Self>) -> Result<Self, PyError> {
        let Self::Iterator(_, it) = self else {
            return Err("TypeError: expected an iterator".into());
        };
        match it
            .0
            .try_borrow_mut()
            .map_err(|_| "ValueError: iterator already executing")?
            .next()
        {
            Some(value) => value,
            None => default.ok_or("StopIteration".into()),
        }
    }
    fn slice_args(self, args: Value) -> Result<Self, String> {
        let bounds = args.checked_iter()?.collect::<Result<Vec<_>, _>>()?;
        match bounds.as_slice() {
            [stop] => self.slice(Self::None, stop.clone()),
            [start, stop] | [start, stop, Self::None] => self.slice(start.clone(), stop.clone()),
            [start, stop, step] => self.strided_slice(start, stop, step),
            _ => Err("TypeError: slice expects one to three arguments".into()),
        }
    }
    fn strided_slice(self, start: &Value, stop: &Value, step: &Value) -> Result<Value, String> {
        let step = step.offset(0)?;
        if step == 0 {
            return Err("ValueError: slice step cannot be zero".into());
        }
        let indices = |len: usize| -> Result<_, String> {
            let (low, high) = if step < 0 {
                (-1, len as i128 - 1)
            } else {
                (0, len as i128)
            };
            let bound = |v: &Value, default| {
                if matches!(v, Value::None) {
                    Ok(default)
                } else {
                    v.offset(len).map(|i| i.clamp(low, high))
                }
            };
            let mut i = bound(start, if step < 0 { high } else { low })?;
            let end = bound(stop, if step < 0 { low } else { high })?;
            Ok(std::iter::from_fn(move || {
                if (step < 0 && i <= end) || (step > 0 && i >= end) {
                    return None;
                }
                let index = i as usize;
                i = i.saturating_add(step);
                Some(index)
            }))
        };
        match self {
            Self::List(items, _) => {
                let items = items.borrow();
                Ok(Value::list(
                    indices(items.len())?.map(|i| items[i].clone()).collect(),
                ))
            }
            Self::Tuple(items) => Ok(Self::Tuple(
                indices(items.len())?.map(|i| items[i].clone()).collect(),
            )),
            Self::Bytes(b) => Ok(Self::Bytes(indices(b.len())?.map(|i| b[i]).collect())),
            Self::Str(s) => {
                let chars: Vec<_> = s.chars().collect();
                Ok(Self::text(
                    indices(chars.len())?.map(|i| chars[i]).collect(),
                ))
            }
            _ => Err("TypeError: value does not support stepped slices".into()),
        }
    }
    fn checked_iter(self) -> Result<Box<dyn Iterator<Item = Result<Value, String>>>, String> {
        if let Self::Contextual(ContextValue::Map(c)) = self {
            return c.values("keys").checked_iter();
        }
        if let Self::Deque(q) = self {
            return Ok(q.iter());
        }
        if let Self::Iterator(_, it) = self {
            return Ok(Box::new(std::iter::from_fn(move || {
                match it.0.try_borrow_mut() {
                    Ok(mut source) => source.next().map(|v| v.map_err(|err| err.to_string())),
                    Err(_) => Some(Err("RuntimeError: iterator already executing".into())),
                }
            })));
        }
        if let Self::Mapping(kind, items) = self {
            let keys: Vec<Value> = items.borrow().iter().map(|(k, _)| k.clone()).collect();
            let mut pos = 0;
            return Ok(Box::new(std::iter::from_fn(move || {
                let rows = items.borrow();
                if keys.len() != rows.len() {
                    return Some(Err(
                        "RuntimeError: dictionary changed size during iteration".into(),
                    ));
                }
                let (key, value) = rows.get(pos)?;
                if !equal(key, &keys[pos]) {
                    return Some(Err(
                        "RuntimeError: dictionary keys changed during iteration".into(),
                    ));
                }
                pos += 1;
                Some(Ok(Self::map_element(kind, key, value)))
            })));
        }
        if let Self::Set(false, items) = self {
            let mut snapshot = items.borrow().clone().into_iter();
            let size = snapshot.len();
            return Ok(Box::new(std::iter::from_fn(move || {
                if items.borrow().len() != size {
                    return Some(Err("RuntimeError: Set changed size during iteration".into()));
                }
                snapshot.next().map(Ok)
            })));
        }
        Ok(Box::new(self.iter_values()?.map(Ok)))
    }
    fn set_display(values: Vec<Self>) -> Result<Self, String> {
        let result = Self::empty_set(false);
        for value in values {
            result.set_insert(value)?;
        }
        Ok(result)
    }
    fn empty_set(frozen: bool) -> Self {
        Self::Set(frozen, Default::default())
    }
    fn set_insert(&self, value: Self) -> Result<(), String> {
        let Self::Set(_, items) = self else {
            unreachable!()
        };
        if !value.hashable() {
            return Err("TypeError: unhashable set member".into());
        }
        let mut items = items.borrow_mut();
        if !items.iter().any(|v| equal(v, &value)) {
            items.push(value)
        }
        Ok(())
    }
    fn python_str(self, state: &State) -> Result<String, PyError> {
        if let Self::Str(s) = self {
            return Ok(s.to_string());
        }
        Ok(self.as_string_value(state)?.to_string())
    }
    fn as_string_value(self, state: &State) -> Result<Self, PyError> {
        if matches!(self, Self::Str(_)) {
            return Ok(self);
        }
        if let Self::Instance(obj) = &self {
            if let Some(member) = obj.0.class_member("__str__") {
                return match self
                    .bind_member(member, state)?
                    .user_call(state, Vec::new())?
                {
                    v @ Value::Str(_) => Ok(v),
                    _ => Err("TypeError: __str__ returned non-string".into()),
                };
            }
            if obj.0.class_member("__repr__").is_some() {
                return Ok(Self::text(self.python_repr(state)?));
            }
        }
        Ok(Self::text(self.to_string()))
    }
    fn python_repr(self, state: &State) -> Result<String, PyError> {
        if let Self::Instance(obj) = &self {
            if let Some(member) = obj.0.class_member("__repr__") {
                let result = self
                    .bind_member(member, state)?
                    .user_call(state, Vec::new())?;
                if let Value::Str(text) = result {
                    return Ok(text.to_string());
                }
                return Err("TypeError: __repr__ returned non-string".into());
            }
        }
        Ok(self.format_field(true))
    }
    fn format_field(&self, repr: bool) -> String {
        struct Repr<'a>(&'a Value);
        impl std::fmt::Display for Repr<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write_repr(f, self.0)
            }
        }
        if repr {
            Repr(self).to_string()
        } else {
            self.to_string()
        }
    }
    fn clear_cell(self) -> Result<(), String> {
        let Self::Cell(c) = self else {
            return Err("UnsupportedOperation: deleting attributes requires a cell".into());
        };
        c.borrow_mut().take();
        Ok(())
    }
    fn new_instance(self, state: &State) -> Result<Self, String> {
        if matches!(&self, Self::Class(..))
            && !self.subclass(&Self::BuiltinType("BaseException"))?
        {
            let instance = std::rc::Rc::new(InstanceData(
                self,
                Default::default(),
                if TRACE_PLAIN_INSTANCES {
                    AllocationStamp::capture()
                } else {
                    AllocationStamp::default()
                },
                WeakLinks::default(),
                Default::default(),
                Default::default(),
            ));
            state.gc.borrow_mut().track(&instance);
            if instance.0.subclass(&Self::BuiltinType("list"))? {
                return Ok(Self::List(Default::default(), Some(instance)));
            }
            return Ok(Self::Instance(instance));
        }
        Err("TypeError: expected plain class".into())
    }
    fn assign_attr(&self, key: &str, value: Self, state: &State) -> Result<(), PyError> {
        if let Self::Instance(obj) | Self::List(_, Some(obj)) = self {
            if let Some(member) = obj.0.class_member("__setattr__") {
                self.clone()
                    .bind_member(member, state)?
                    .user_call(state, vec![Self::text(key.into()), value])?;
                return Ok(());
            }
        }
        self.object_setattr(key, value, state)
    }
    fn object_setattr(&self, key: &str, value: Self, state: &State) -> Result<(), PyError> {
        if let Self::Instance(obj) | Self::List(_, Some(obj)) = self {
            if let Some(Self::MethodDescriptor(
                getter,
                name,
                kind @ ("property" | "readwrite_property"),
            )) = obj.0.class_member(key)
            {
                let setter = property_setter(getter, kind)
                    .ok_or_else(|| format!("AttributeError: property {name} has no setter"))?;
                dispatch_method(setter, state, vec![self.clone(), value])?;
                return Ok(());
            }
        }
        Ok(self.set_attr(key, value, state)?)
    }
    fn set_attr(&self, key: &str, value: Self, state: &State) -> Result<(), String> {
        if let Self::Inspect(spec) = self {
            if let InspectValue::KeyWrapper(_, obj) = spec.as_ref() {
                if key == "obj" {
                    obj.replace(Some(value));
                    return Ok(());
                }
            }
        }
        if let Self::DetachedModule(module) = self {
            if key == "__dict__" {
                return Err("AttributeError: readonly attribute".into());
            }
            return Self::Mapping("dict", module.fields.clone())
                .store_item(Self::text(key.into()), value);
        }
        if let Self::Module(module) = self {
            return state
                .frame_globals(module)
                .store_item(Value::text(key.to_owned()), value);
        }
        if let Self::Mapping("dict", map) = self {
            if let Some(factory) = map
                .default_factory
                .as_ref()
                .filter(|_| key == "default_factory")
            {
                factory.replace(value);
                return Ok(());
            }
        }
        if let Self::Frame(f) = self {
            match key {
                "f_trace" => {
                    *f.tracer.borrow_mut() = Some(value).filter(|v| !matches!(v, Self::None));
                    return Ok(());
                }
                "f_trace_lines" => {
                    if let Value::Bool(enabled) = value {
                        f.trace_lines.set(enabled);
                        return Ok(());
                    }
                    return Err("TypeError: f_trace_lines requires a bool".into());
                }
                _ => (),
            }
        }
        if let Self::Exception(e) = self {
            if matches!(key, "__cause__" | "__context__") {
                if !matches!(value, Self::Exception(_) | Self::None) {
                    return Err("TypeError: exception link must be None or an exception".into());
                }
                let new_value = (!matches!(value, Self::None)).then_some(value);
                if key == "__cause__" {
                    *e.cause.borrow_mut() = new_value;
                    e.suppress_context.set(true);
                } else {
                    *e.context.borrow_mut() = new_value;
                }
                return Ok(());
            }
            if key == "__suppress_context__" {
                let Self::Bool(flag) = value else {
                    return Err("TypeError: exception context flag must be a bool".into());
                };
                e.suppress_context.set(flag);
                return Ok(());
            }
            if key == "code" && e.exit_code.borrow().is_some() {
                *e.exit_code.borrow_mut() = Some(value);
                return Ok(());
            }
            if !key.starts_with("__") && !matches!(key, "args" | "value") {
                return e
                    .attributes
                    .get_or_init(|| Self::dictionary(Vec::new()))
                    .clone()
                    .store_item(Self::text(key.into()), value);
            }
        }
        if let Self::Cell(cell) = self {
            if key == "cell_contents" {
                *cell.borrow_mut() = Some(value);
                return Ok(());
            }
        }
        if let Self::Nested(f) = self {
            if matches!(
                key,
                "__name__" | "__qualname__" | "__doc__" | "__module__" | "__annotations__"
            ) {
                if matches!(key, "__name__" | "__qualname__") && !matches!(value, Self::Str(_)) {
                    return Err(format!("TypeError: {key} must be set to a string object"));
                }
                if key == "__annotations__"
                    && !matches!(value, Self::Mapping("dict", _) | Self::None)
                {
                    return Err("TypeError: __annotations__ must be set to a dict object".into());
                }
                f.metadata.borrow_mut().insert(key.into(), value);
                return Ok(());
            }
            if matches!(
                self.runtime_type().class_member(key),
                Some(Self::SlotDescriptor(..))
            ) {
                return self.set_instance_field(key, value);
            }
            if key.starts_with("__") && key != "__wrapped__" {
                return Err(format!("AttributeError: cannot set nested function {key}"));
            }
            return f
                .attributes
                .clone()
                .store_item(Self::text(key.into()), value);
        }
        if let Self::Namespace(items) = self {
            if matches!(key, "__dict__" | "__class__") {
                return Err(format!("AttributeError: cannot replace {key}"));
            }
            return Self::Mapping("dict", items.clone()).store_item(Self::text(key.into()), value);
        }
        if let Self::UserCallable(slot, _, None) = self {
            if callable_info(slot).is_some() {
                let mut all = state.callables.borrow_mut();
                let attrs = all.entry(slot).or_default();
                match key {
                    "__name__" | "__qualname__" if !matches!(value, Self::Str(_)) => {
                        return Err(format!("TypeError: {key} must be a string"))
                    }
                    "__annotations__" if matches!(value, Self::None) => {
                        attrs
                            .special
                            .insert(key.into(), Self::dictionary(Vec::new()));
                    }
                    "__type_params__" if !HAS_TYPE_PARAMS => {
                        return attrs
                            .dictionary
                            .clone()
                            .store_item(Self::text(key.into()), value)
                    }
                    "__annotations__" if !matches!(value, Self::Mapping("dict", _)) => {
                        return Err("TypeError: expected annotation dictionary".into())
                    }
                    "__type_params__" if HAS_TYPE_PARAMS && !matches!(value, Self::Tuple(_)) => {
                        return Err("TypeError: expected type parameter tuple".into())
                    }
                    "__wrapped__" => {
                        return attrs
                            .dictionary
                            .clone()
                            .store_item(Self::text(key.into()), value)
                    }
                    "__name__" | "__qualname__" | "__doc__" | "__module__" | "__annotations__"
                    | "__type_params__" => {
                        attrs.special.insert(key.into(), value);
                    }
                    key if key.starts_with("__") => {
                        return Err(format!("UnsupportedOperation: writing function {key}"))
                    }
                    _ => {
                        return attrs
                            .dictionary
                            .clone()
                            .store_item(Self::text(key.into()), value)
                    }
                }
                return Ok(());
            }
        }
        if let Self::Class(_, fields, _) = self {
            if value.is_partialmethod() {
                Self::map_put(&mut fields.borrow_mut(), Self::text(key.into()), value);
                return Ok(());
            }
            if let Self::UserCallable(slot, name, None) = &value {
                if callable_info(slot).is_some() {
                    Self::map_put(
                        &mut fields.borrow_mut(),
                        Self::text(key.into()),
                        Self::MethodDescriptor(slot, name, "function"),
                    );
                    return Ok(());
                }
            }
        }
        if key.starts_with("__")
            && key != "__wrapped__"
            && !matches!(
                self.runtime_type().class_member(key),
                Some(Self::SlotDescriptor(..))
            )
        {
            return Err("UnsupportedOperation: special attribute write".into());
        }
        self.set_instance_field(key, value)
    }
    fn set_instance_field(&self, name: &str, value: Self) -> Result<(), String> {
        let (Self::Instance(obj) | Self::List(_, Some(obj))) = self else {
            return Err(format!("AttributeError: cannot set {name}"));
        };
        if let Some(Self::SlotDescriptor(owner, field)) = obj.0.class_member(name) {
            let key = format!("{owner}:{field}");
            let mut slots = obj.4.borrow_mut();
            if let Some((_, v)) = slots.iter_mut().find(|(k, _)| k == &key) {
                *v = value;
            } else {
                slots.push((key, value));
            }
            return Ok(());
        }
        if obj.0.class_member("__dict__").is_none() {
            return Err(format!("AttributeError: object has no attribute '{name}'"));
        }
        if matches!(
            obj.0.class_member(name),
            Some(Self::MethodDescriptor(
                _,
                _,
                "property" | "readwrite_property"
            ))
        ) {
            return Err(format!("AttributeError: property {name} has no setter"));
        }
        Self::Mapping("dict", MapHandle::owned_by(obj)).store_item(Self::text(name.into()), value)
    }
    fn new_exception(self, args: Vec<Self>) -> Result<Self, String> {
        if self.is_class() && self.subclass(&Self::BuiltinType("BaseException"))? {
            return Ok(Self::exception_with_trace(self, args, None));
        }
        Err("UnsupportedOperation: constructing non-exception classes".into())
    }
    fn exception_error(self) -> Result<PyError, String> {
        if matches!(self, Self::Exception(_)) {
            return Ok(PyError::raised(self));
        }
        Err("TypeError: expected an exception".into())
    }
    fn record(self, kind: &'static str) -> Result<Self, String> {
        let items: Vec<_> = self.iter_values()?.collect();
        if kind == "time.struct_time" && !(9..=11).contains(&items.len()) {
            return Err("TypeError: struct_time requires a 9 to 11 element sequence".into());
        }
        Ok(Self::Record(kind, items))
    }
    fn record_keys(kind: &str) -> &'static [&'static str] {
        if kind == "inspect.FrameInfo" {
            return &[
                "frame",
                "filename",
                "lineno",
                "function",
                "code_context",
                "index",
                "positions",
            ];
        }
        if kind == "dis.Positions" {
            return &["lineno", "end_lineno", "col_offset", "end_col_offset"];
        }
        if kind == "inspect.Attribute" {
            return &["name", "kind", "defining_class", "object"];
        }
        if kind == "grp.struct_group" {
            return &["gr_name", "gr_passwd", "gr_gid", "gr_mem"];
        }
        if kind == "pwd.struct_passwd" {
            return &[
                "pw_name",
                "pw_passwd",
                "pw_uid",
                "pw_gid",
                "pw_gecos",
                "pw_dir",
                "pw_shell",
            ];
        }
        if kind == "sys.flags" {
            return SYS_FLAG_NAMES;
        }
        if kind == "asyncgen_hooks" {
            return &["firstiter", "finalizer"];
        }
        if kind == "CacheInfo" {
            return &["hits", "misses", "maxsize", "currsize"];
        }
        if kind == "time.struct_time" {
            &[
                "tm_year",
                "tm_mon",
                "tm_mday",
                "tm_hour",
                "tm_min",
                "tm_sec",
                "tm_wday",
                "tm_yday",
                "tm_isdst",
                "tm_zone",
                "tm_gmtoff",
            ]
        } else {
            &["major", "minor", "micro", "releaselevel", "serial"]
        }
    }
    fn class_member(&self, key: &str) -> Option<Self> {
        let mut current = self;
        while let Self::Class(_, fields, parent) = current {
            if let Some((_, member)) = fields.borrow().iter().find(|(name, _)| name.named(key)) {
                return Some(member.clone());
            }
            if matches!(parent.as_ref(), Self::Tuple(_)) {
                for base in current.class_order().ok()?.into_iter().skip(1) {
                    if let Self::Class(_, fields, _) = base {
                        if let Some((_, member)) =
                            fields.borrow().iter().find(|(k, _)| k.named(key))
                        {
                            return Some(member.clone());
                        }
                    }
                }
                return None;
            }
            current = parent;
        }
        None
    }
    fn is_partialmethod(&self) -> bool {
        matches!(self, Self::Inspect(v) if matches!(v.as_ref(), InspectValue::Partial(PartialBinding::Descriptor, ..)))
    }
    fn bind_member(self, member: Self, state: &State) -> Result<Self, PyError> {
        if !self.is_class() {
            match &member {
                Self::Nested(_) => return Ok(inspected(InspectValue::BoundFunction(member, self))),
                Self::UserCallable(slot, name, None) if callable_info(slot).is_some() => {
                    return Ok(Self::UserCallable(
                        slot,
                        name,
                        Some(Receiver::Strong(Box::new(self))),
                    ));
                }
                _ => (),
            }
        }
        if let Self::Inspect(spec) = &member {
            if let InspectValue::Partial(PartialBinding::Descriptor, target, args, kw) =
                spec.as_ref()
            {
                let instance = (!self.is_class()).then(|| self.clone());
                let owner = instance
                    .as_ref()
                    .map_or_else(|| self.clone(), Self::runtime_type);
                let bound = match target {
                    Self::UserCallable(slot, name, None) if callable_info(slot).is_some() => {
                        instance.as_ref().map(|v| {
                            Self::UserCallable(
                                slot,
                                name,
                                Some(Receiver::Strong(Box::new(v.clone()))),
                            )
                        })
                    }
                    Self::MethodDescriptor(_, _, kind)
                        if *kind != "function" || instance.is_some() =>
                    {
                        Some(self.bind_member(target.clone(), state)?)
                    }
                    _ => match inspect_attribute(target, "__get__", state)? {
                        Some(get) => Some(get.user_call(
                            state,
                            vec![instance.clone().unwrap_or(Self::None), owner],
                        )?),
                        None => None,
                    },
                };
                if let Some(func) = bound {
                    if !compare(func.clone(), "is", target.clone())? {
                        let receiver = inspect_attribute(&func, "__self__", state)?;
                        let mut saved = CallArgs::default();
                        saved.merge(kw.clone())?;
                        return Ok(inspected(InspectValue::Partial(
                            PartialBinding::BoundPartial(receiver),
                            func,
                            args.clone(),
                            Self::dictionary(saved.keywords),
                        )));
                    }
                }
                return Ok(inspected(InspectValue::Partial(
                    PartialBinding::Method(instance),
                    target.clone(),
                    args.clone(),
                    kw.clone(),
                )));
            }
        }
        if let (Self::Instance(obj) | Self::List(_, Some(obj)), Self::SlotDescriptor(owner, key)) =
            (&self, &member)
        {
            return obj
                .4
                .borrow()
                .iter()
                .find(|(k, _)| k == &format!("{owner}:{key}"))
                .map(|(_, v)| v.clone())
                .ok_or_else(|| format!("AttributeError: slot {key} is unset").into());
        }
        let Self::MethodDescriptor(slot, name, kind) = member else {
            return Ok(member);
        };
        let receiver = match kind {
            "property" | "readwrite_property" if !self.is_class() => {
                return dispatch_method(slot, state, vec![self])
            }
            "property" | "readwrite_property" => return Ok(member),
            "classmethod" => Some(Box::new(if self.is_class() {
                self
            } else {
                self.runtime_type()
            })),
            "function" if !self.is_class() => Some(Box::new(self)),
            _ => None,
        };
        Ok(Self::UserCallable(
            slot,
            name,
            receiver.map(Receiver::Strong),
        ))
    }
    fn super_attr(self, owner: &Self, key: &str, state: &State) -> Result<Self, PyError> {
        let cls = if self.is_class() {
            self.clone()
        } else {
            self.runtime_type()
        };
        if !cls.subclass(owner)? {
            return Err(
                "TypeError: super() receiver is not an instance or subtype of the defining class"
                    .into(),
            );
        }
        let parent = owner.base_type().ok_or("TypeError: missing superclass")?;
        if let Some(member) = parent.class_member(key) {
            return self.bind_member(member, state);
        }
        if key == "__init__" && !self.is_class() {
            return Ok(Self::UserCallable(
                "@object_init",
                "__init__",
                Some(Receiver::Strong(Box::new(self))),
            ));
        }
        Err(format!("AttributeError: super object has no attribute {key}").into())
    }
    fn load_attr(self, key: &str, state: &State) -> Result<Self, PyError> {
        if let Self::Instance(obj) | Self::List(_, Some(obj)) = &self {
            if let Some(hook) = obj.0.class_member("__getattr__") {
                return match self.clone().object_getattribute(key, state) {
                    Err(e) if e.matches_kind("AttributeError") => self
                        .bind_member(hook, state)?
                        .user_call(state, vec![Self::text(key.into())]),
                    result => result,
                };
            }
        }
        self.object_getattribute(key, state)
    }
    fn object_getattribute(self, key: &str, state: &State) -> Result<Self, PyError> {
        if key == "__subclasses__" && self.is_class() && self.class_member(key).is_none() {
            return if matches!(self, Self::BuiltinType("type")) {
                Ok(Self::MethodDescriptor(
                    "@subclasses",
                    "__subclasses__",
                    "method_descriptor",
                ))
            } else {
                Ok(Self::UserCallable(
                    "@subclasses",
                    "__subclasses__",
                    Some(Receiver::Strong(Box::new(self))),
                ))
            };
        }
        if let Self::Mapping("dict", map) = &self {
            if let Some(factory) = map
                .default_factory
                .as_ref()
                .filter(|_| key == "default_factory")
            {
                return Ok(factory.borrow().clone());
            }
        }
        if let Self::MethodDescriptor(getter, name, kind @ ("property" | "readwrite_property")) =
            &self
        {
            match key {
                "__set__" | "__get__" => {
                    return Ok(Self::UserCallable(
                        if key == "__set__" {
                            "@property_set"
                        } else {
                            "@property_get"
                        },
                        if key == "__set__" {
                            "__set__"
                        } else {
                            "__get__"
                        },
                        Some(Receiver::Strong(Box::new(self))),
                    ))
                }
                "fget" => return Ok(Self::UserCallable(getter, name, None)),
                "fset" => {
                    return Ok(property_setter(getter, kind)
                        .map(|s| Self::UserCallable(s, name, None))
                        .unwrap_or(Self::None))
                }
                _ => (),
            }
        }
        if let Self::Contextual(c) = &self {
            if let Some(field) = c.attr(key) {
                return Ok(field);
            }
        }
        if matches!(self, Self::BuiltinType("_contextvars.Token")) && key == "MISSING" {
            return Ok(Self::Contextual(ContextValue::Missing));
        }
        if let Self::Coroutine(coro) = &self {
            let generator = coro.kind == "async_generator";
            match (generator, key) {
                (_, "__name__") => return Ok(Self::text(coro.code.name.into())),
                (_, "__qualname__") => return Ok(Self::text(coro.name.into())),
                (true, "ag_code") | (false, "cr_code") => return Ok(Self::Code(coro.code)),
                (true, "ag_running") => return Ok(Self::Bool(coro.in_use.get())),
                (false, "cr_running") => return Ok(Self::Bool(coro.running.get())),
                _ => (),
            }
            let methods: &[&'static str] = if generator {
                &["__aiter__", "__anext__", "asend"]
            } else {
                &["send", "close", "throw"]
            };
            if let Some(&method) = methods.iter().find(|&&m| m == key) {
                return Ok(Self::UserCallable(
                    "@coroutine_method",
                    method,
                    Some(Receiver::Strong(Box::new(self))),
                ));
            }
        }
        if let Self::Deque(q) = &self {
            if key == "maxlen" {
                return Ok(q.maxlen.map_or(Self::None, |n| Self::Int(n.to_string())));
            }
            if let Some(name) = PyDeque::method_name(key) {
                return Ok(Self::UserCallable(
                    "@deque_method",
                    name,
                    Some(Receiver::Strong(Box::new(self))),
                ));
            }
        }
        if matches!(self, Self::BuiltinType("object") | Self::Class(..))
            && self.class_member(key).is_none()
        {
            if let Some(name) = ["__lt__", "__le__", "__gt__", "__ge__", "__eq__", "__ne__"]
                .iter()
                .copied()
                .find(|&name| name == key)
            {
                return Ok(Self::MethodDescriptor(
                    "@object_compare",
                    name,
                    "wrapper_descriptor",
                ));
            }
        }
        if key == "fromhex"
            && matches!(
                self,
                Self::Bytes(_) | Self::ByteArray(_) | Self::BuiltinType("bytes" | "bytearray")
            )
        {
            let kind = if matches!(self, Self::ByteArray(_) | Self::BuiltinType("bytearray")) {
                "bytearray"
            } else {
                "bytes"
            };
            return Ok(Self::UserCallable(
                "@bytes.fromhex",
                "fromhex",
                Some(Receiver::Strong(Box::new(Self::BuiltinType(kind)))),
            ));
        }
        if matches!(key, "to_bytes" | "from_bytes" | "bit_length")
            && (self.number().is_some() || matches!(self, Self::BuiltinType("int" | "bool")))
        {
            let (slot, name, receiver) = if key == "from_bytes" {
                let boolean = matches!(self, Self::BuiltinType("bool") | Self::Bool(_));
                (
                    "@int.from_bytes",
                    "from_bytes",
                    Some(Self::BuiltinType(if boolean { "bool" } else { "int" })),
                )
            } else {
                let receiver = if self.is_class() { None } else { Some(self) };
                if key == "bit_length" {
                    ("@int.bit_length", "bit_length", receiver)
                } else {
                    ("@int.to_bytes", "to_bytes", receiver)
                }
            };
            return Ok(Self::UserCallable(
                slot,
                name,
                receiver.map(|v| Receiver::Strong(Box::new(v))),
            ));
        }
        if key == "maketrans" && matches!(self, Self::BuiltinType("str") | Self::Str(_)) {
            return Ok(Self::UserCallable("@str.maketrans", "maketrans", None));
        }
        if key == "sort" && self.runtime_type().class_member(key).is_none() {
            match &self {
                Self::List(_, _) => {
                    return Ok(Self::UserCallable(
                        "@list_sort",
                        "sort",
                        Some(Receiver::Strong(Box::new(self))),
                    ))
                }
                Self::BuiltinType("list") => {
                    return Ok(Self::MethodDescriptor(
                        "@list_sort",
                        "sort",
                        "method_descriptor",
                    ))
                }
                _ => (),
            }
        }
        if key == "fromkeys" && matches!(self, Self::BuiltinType("dict") | Self::Mapping("dict", _))
        {
            return Ok(Self::UserCallable(
                "@dict_fromkeys",
                "fromkeys",
                Some(Receiver::Strong(Box::new(Self::BuiltinType("dict")))),
            ));
        }
        if key == "__flags__" && self.is_class() {
            let name = match &self {
                Self::BuiltinType(n) => *n,
                Self::Class(..) if self.subclass(&Self::BuiltinType("BaseException"))? => {
                    "@exception"
                }
                Self::Class(..) => "@class",
                _ => return Err("UnsupportedOperation: flags for this type".into()),
            };
            let flags = target_type_flags(name)
                .ok_or("UnsupportedOperation: target type flags unavailable")?;
            return Ok(Self::Int(flags.to_string()));
        }
        if key == "copy" {
            let tag = match &self {
                Self::BuiltinType("bytearray") | Self::ByteArray(_) => Some("@bytearray_copy"),
                Self::BuiltinType("list") | Self::List(_, _) => Some("@list_copy"),
                Self::BuiltinType("set") | Self::Set(false, _) => Some("@set_copy"),
                Self::BuiltinType("dict") | Self::Mapping("dict", _) => Some("@dict_copy"),
                _ => None,
            };
            if let Some(slot) = tag {
                return Ok(if self.is_class() {
                    Self::MethodDescriptor(slot, "copy", "method_descriptor")
                } else {
                    Self::UserCallable(slot, "copy", Some(Receiver::Strong(Box::new(self))))
                });
            }
        }
        if HAS_OBJECT_GETSTATE && key == "__getstate__" {
            match &self {
                Self::BuiltinType(_) | Self::Class(..) if self.class_member(key).is_none() => {
                    return Ok(Self::MethodDescriptor(
                        "@object_getstate",
                        "__getstate__",
                        "method_descriptor",
                    ))
                }
                Self::Instance(obj) if obj.0.class_member(key).is_none() => {
                    if let Some((_, v)) = obj.1.borrow().iter().find(|(k, _)| k.named(key)) {
                        return Ok(v.clone());
                    }
                    return Ok(Self::UserCallable(
                        "@object_getstate",
                        "__getstate__",
                        Some(Receiver::Strong(Box::new(self))),
                    ));
                }
                Self::Object(_) => {
                    return Ok(Self::UserCallable(
                        "@object_getstate",
                        "__getstate__",
                        Some(Receiver::Strong(Box::new(self))),
                    ))
                }
                _ => (),
            }
        }
        if key == "__prepare__" && self.is_class() && self.class_member(key).is_none() {
            return Ok(Self::UserCallable(
                "@type_prepare",
                "__prepare__",
                Some(Receiver::Strong(Box::new(Self::BuiltinType("type")))),
            ));
        }
        match (&self, key) {
            (Self::BuiltinType("function"), "__code__" | "__globals__") => {
                return Ok(Self::Descriptor("function".into(), key.into()))
            }
            (Self::UserCallable(slot, _, _), "__code__") if compiled_code(slot).is_some() => {
                return Ok(Self::Code(compiled_code(slot).unwrap()))
            }
            (Self::UserCallable(slot, _, _), "__globals__") if callable_info(slot).is_some() => {
                return Ok(state.frame_globals(callable_info(slot).unwrap().0))
            }
            (Self::WeakRef(r), "__callback__") => {
                return Ok(r.callback.borrow().clone().unwrap_or(Self::None))
            }
            (Self::Union(members), "__args__") => return Ok(Self::Tuple(members.as_ref().clone())),
            (Self::Exception(e), "__traceback__") => {
                return Ok(e
                    .trace
                    .borrow()
                    .clone()
                    .map_or(Self::None, Self::ExceptionTrace))
            }
            (Self::ExceptionTrace(tb), "tb_frame") => return Ok(Self::Frame(tb.frame.clone())),
            (Self::ExceptionTrace(tb), "tb_lineno") => return Ok(Self::Int(tb.line.to_string())),
            (Self::ExceptionTrace(tb), "tb_next") => {
                return Ok(tb.next.clone().map_or(Self::None, Self::ExceptionTrace))
            }
            _ => (),
        }
        match (&self, key) {
            (Self::BuiltinType("object") | Self::Class(..), "__new__")
                if self.class_member("__new__").is_none() =>
            {
                return Ok(Self::MethodDescriptor(
                    "@object_new",
                    "__new__",
                    "builtin_function_or_method",
                ));
            }
            (Self::BuiltinType("int" | "bool"), "__add__") => {
                return Ok(Self::MethodDescriptor(
                    "int",
                    "__add__",
                    "wrapper_descriptor",
                ));
            }
            (Self::BuiltinType("list"), "append") => {
                return Ok(Self::MethodDescriptor(
                    "list",
                    "append",
                    "method_descriptor",
                ));
            }
            (Self::MethodDescriptor(owner @ ("int" | "list"), _, _), "__objclass__") => {
                return Ok(Self::BuiltinType(owner));
            }
            (Self::MethodDescriptor(_, name, _), "__name__") => {
                return Ok(Self::text((*name).into()))
            }
            (Self::BuiltinType("int"), "__new__") => {
                return Ok(Self::MethodDescriptor(
                    "@int_new",
                    "__new__",
                    "builtin_function_or_method",
                ))
            }
            (Self::MethodDescriptor("@int_new", _, _), "__self__") => {
                return Ok(Self::BuiltinType("int"))
            }
            (Self::MethodDescriptor("@object_new", _, _), "__self__") => {
                return Ok(Self::BuiltinType("object"))
            }
            (
                Self::BuiltinType(
                    owner @ ("bool" | "int" | "float" | "str" | "bytes" | "bytearray" | "list"
                    | "tuple" | "dict" | "set" | "frozenset"),
                ),
                "__repr__",
            ) => {
                return Ok(Self::MethodDescriptor(
                    owner,
                    "__repr__",
                    "wrapper_descriptor",
                ));
            }
            (Self::BuiltinType("object"), "__getattribute__") => {
                return Ok(Self::MethodDescriptor(
                    "@object_getattribute",
                    "__getattribute__",
                    "wrapper_descriptor",
                ))
            }
            (Self::BuiltinType("object"), "__setattr__") => {
                return Ok(Self::MethodDescriptor(
                    "@object_setattr",
                    "__setattr__",
                    "wrapper_descriptor",
                ));
            }
            (Self::BuiltinType("object"), "__init__") => {
                return Ok(Self::MethodDescriptor(
                    "@object_init",
                    "__init__",
                    "wrapper_descriptor",
                ))
            }
            (Self::BuiltinType("str"), "strip" | "lstrip" | "rstrip" | "lower")
            | (Self::Str(_), "strip" | "lstrip" | "rstrip" | "lower") => {
                let name = match key {
                    "lower" => "lower",
                    "lstrip" => "lstrip",
                    "rstrip" => "rstrip",
                    _ => "strip",
                };
                if self.is_class() {
                    return Ok(Self::MethodDescriptor(
                        "@str_method",
                        name,
                        "method_descriptor",
                    ));
                }
                return Ok(Self::UserCallable(
                    "@text_method",
                    name,
                    Some(Receiver::Strong(Box::new(self))),
                ));
            }
            (Self::BuiltinType("str"), "capitalize") => {
                return Ok(Self::MethodDescriptor(
                    "@str_capitalize",
                    "capitalize",
                    "method_descriptor",
                ))
            }
            (Self::Str(_), "format" | "capitalize") => {
                return Ok(Self::UserCallable(
                    "@text_method",
                    if key == "format" {
                        "format"
                    } else {
                        "capitalize"
                    },
                    Some(Receiver::Strong(Box::new(self))),
                ))
            }
            (Self::BuiltinType("str"), "join") => {
                return Ok(Self::MethodDescriptor(
                    "@str_join",
                    "join",
                    "method_descriptor",
                ))
            }
            (Self::Object(_), "__str__") => {
                return Ok(Self::UserCallable(
                    "@object_str",
                    "__str__",
                    Some(Receiver::Strong(Box::new(self))),
                ))
            }
            _ => (),
        }
        if let Self::Nested(f) = &self {
            return Ok(f.field(key, state)?);
        }
        if let Self::Cell(c) = &self {
            if key == "cell_contents" {
                return Ok(c.borrow().clone().ok_or("ValueError: Cell is empty")?);
            }
        }
        if key == "__closure__"
            && matches!(&self, Self::UserCallable(slot,_,_) if callable_info(slot).is_some())
        {
            return Ok(Self::None);
        }
        if let Self::Inspect(v) = &self {
            if let InspectValue::BoundFunction(func, receiver) = v.as_ref() {
                return match key {
                    "__func__" => Ok(func.clone()),
                    "__self__" => Ok(receiver.clone()),
                    "__class__" => Ok(Self::BuiltinType("method")),
                    _ => func.clone().load_attr(key, state),
                };
            }
            if let InspectValue::LruWrapper(target, limit, _, cache) = v.as_ref() {
                if key == "__wrapped__" {
                    return Ok(target.clone());
                }
                if matches!(key, "__name__" | "__module__" | "__doc__" | "__qualname__") {
                    return target.clone().load_attr(key, state);
                }
                if let Some(method) = ["cache_info", "cache_clear"]
                    .iter()
                    .copied()
                    .find(|k| *k == key)
                {
                    return Ok(inspected(InspectValue::LruMethod(
                        cache.clone(),
                        *limit,
                        method,
                    )));
                }
            }
            if let InspectValue::Unwrapped(slot, name) = v.as_ref() {
                if matches!(key, "__name__" | "__module__" | "__qualname__" | "__doc__") {
                    return Self::UserCallable(slot, name, None).load_attr(key, state);
                }
            }
        }
        if let Self::StringIO(s) = &self {
            match key {
                "closed" => return Ok(Self::Bool(s.0.borrow().closed)),
                "newlines" => {
                    if s.0.borrow().closed {
                        return Err("ValueError: I/O operation on closed file".into());
                    }
                    return Ok(s.0.borrow().newlines());
                }
                "encoding" | "errors" => return Ok(Self::None),
                _ => (),
            }
            if let Some(name) = [
                "getvalue", "read", "readline", "write", "flush", "tell", "seek", "close",
                "truncate", "fileno", "isatty", "readable", "writable", "seekable",
            ]
            .iter()
            .copied()
            .find(|&s| s == key)
            {
                return Ok(Self::UserCallable(
                    "@stringio_method",
                    name,
                    Some(Receiver::Strong(Box::new(self))),
                ));
            }
        }
        if matches!(self, Self::Iterator(..)) && key == "__next__" {
            return Ok(Self::UserCallable(
                "@iter_next",
                "__next__",
                Some(Receiver::Strong(Box::new(self))),
            ));
        }
        if matches!(self, Self::Poll(_)) {
            if let Some(name) = ["register", "modify", "unregister", "poll"]
                .iter()
                .copied()
                .find(|n| *n == key)
            {
                return Ok(Self::UserCallable(
                    "@poll_method",
                    name,
                    Some(Receiver::Strong(Box::new(self))),
                ));
            }
        }
        if matches!(self, Self::Lock(_)) {
            let name = match key {
                "acquire" => Some("acquire"),
                "release" => Some("release"),
                "locked" => Some("locked"),
                _ => None,
            };
            if let Some(name) = name {
                return Ok(Self::UserCallable(
                    "@lock_method",
                    name,
                    Some(Receiver::Strong(Box::new(self))),
                ));
            }
        }
        if matches!(self, Self::InputStream(_) | Self::OutputStream(..))
            && matches!(key, "fileno" | "isatty")
        {
            return Ok(Self::UserCallable(
                "@stream_method",
                if key == "fileno" { "fileno" } else { "isatty" },
                Some(Receiver::Strong(Box::new(self))),
            ));
        }
        if let Self::OutputStream(stderr, binary) = self {
            match key {
                "buffer" if !binary => return Ok(Self::OutputStream(stderr, true)),
                "write" | "flush" => {
                    return Ok(Self::UserCallable(
                        "@stream_method",
                        if key == "write" { "write" } else { "flush" },
                        Some(Receiver::Strong(Box::new(self))),
                    ))
                }
                _ => (),
            }
        }
        if matches!(&self, Self::InputStream(_)) && matches!(key, "read" | "readline") {
            return Ok(Self::UserCallable(
                "@stream_method",
                if key == "read" { "read" } else { "readline" },
                Some(Receiver::Strong(Box::new(self))),
            ));
        }
        if matches!(&self, Self::InputStream(false)) && key == "buffer" {
            return Ok(Self::InputStream(true));
        }
        if let Self::Frame(f) = &self {
            match key {
                "clear" => {
                    return Ok(Self::UserCallable(
                        "@frame.clear",
                        "clear",
                        Some(Receiver::Strong(Box::new(self))),
                    ))
                }
                "f_trace" => return Ok(f.tracer.borrow().clone().unwrap_or(Value::None)),
                "f_trace_lines" => return Ok(Value::Bool(f.trace_lines.get())),
                "f_back" => return Ok(f.caller.borrow().clone().map_or(Self::None, Self::Frame)),
                "f_code" => return Ok(Self::Code(f.code)),
                "f_lineno" => return Ok(Self::Int(f.line.get().to_string())),
                "f_locals" => return Ok(f.local_dict(state)),
                "f_globals" => return Ok(state.frame_globals(f.module)),
                _ => (),
            }
        }
        if let Self::Code(code) = &self {
            match key {
                "co_firstlineno" => return Ok(Value::Int(code.first_line.to_string())),
                "co_flags" => return Ok(Self::Int(code.flags.to_string())),
                "co_freevars" => {
                    return Ok(Self::Tuple(
                        code.freevars
                            .iter()
                            .map(|name| Self::text((*name).into()))
                            .collect(),
                    ))
                }
                "co_filename" => return Ok(state.code_filename(*code)),
                "co_name" => return Ok(Self::text(code.name.into())),
                _ => (),
            }
        }
        if let Self::TraceFrame(site) = &self {
            match key {
                "filename" => return Ok(Self::text(site.filename.into())),
                "lineno" => return Ok(Self::Int(site.lineno.to_string())),
                _ => (),
            }
        }
        if matches!(&self, Self::Traceback(_)) && key == "total_nframe" {
            return Ok(Self::None);
        }
        if let Self::File(file) = &self {
            match key {
                "read" | "readline" => {
                    let (slot, name) = if key == "read" {
                        ("@io.read", "read")
                    } else {
                        ("@io.readline", "readline")
                    };
                    return Ok(Self::UserCallable(
                        slot,
                        name,
                        Some(Receiver::Strong(Box::new(self))),
                    ));
                }
                "buffer" if file.wrapper.is_some() => {
                    return Ok(Self::File(file.wrapper.as_ref().unwrap().buffer.clone()))
                }
                "write_through" if file.encoding.is_some() => {
                    return Ok(Self::Bool(
                        file.wrapper.as_ref().is_some_and(|w| w.write_through),
                    ))
                }
                "line_buffering" if file.encoding.is_some() => {
                    return Ok(Self::Bool(file.line_buffering))
                }
                "errors" if file.encoding.is_some() => return Ok(Self::text("strict".into())),
                "closefd" if file.raw => return Ok(Self::Bool(file.closefd)),
                "mode" if file.wrapper.is_none() => return Ok(Self::text(file.mode.clone())),
                "name" => return Ok(file.name.clone()),
                "encoding" if file.encoding.is_some() => {
                    return Ok(Self::text(file.encoding.clone().unwrap()))
                }
                _ => (),
            }
            if key == "closed" {
                return Ok(Self::Bool(file.handle.borrow().is_none()));
            }
        }
        if let Self::Compiled(p) = &self {
            match key {
                "pattern" => return Ok(Self::text(p.source.clone())),
                "flags" => return Ok(Self::Int(p.flags.to_string())),
                _ => (),
            }
        }
        if let Self::Module(name) = &self {
            if key != "__class__" {
                return module_field(name, key, state);
            }
        }
        if key == "__contains__" && matches!(self, Self::Set(..)) {
            return Ok(Self::BoundContains(Box::new(self)));
        }
        if let Self::UserCallable(slot, name, _) = &self {
            if cache_size(slot).is_some() {
                if key == "__wrapped__" {
                    return Ok(inspected(InspectValue::Unwrapped(slot, name)));
                }
                if let Some(method) = ["cache_info", "cache_clear"]
                    .iter()
                    .copied()
                    .find(|m| *m == key)
                {
                    return Ok(inspected(InspectValue::CacheMethod(slot, method)));
                }
            }
        }
        if let Self::UserCallable(slot, name, receiver) = &self {
            if let Some((module, qualname, doc)) = callable_info(slot) {
                if key == "__func__" && receiver.is_some() {
                    return Ok(Self::UserCallable(slot, name, None));
                }
                if key == "__dict__" {
                    return Ok(state
                        .callables
                        .borrow_mut()
                        .entry(slot)
                        .or_default()
                        .dictionary
                        .clone());
                }
                if let Some(attrs) = state.callables.borrow().get(slot) {
                    if let Some(v) = attrs.special.get(key) {
                        return Ok(v.clone());
                    }
                }
                match key {
                    "__annotations__" => {
                        let v = function_annotations(slot);
                        state
                            .callables
                            .borrow_mut()
                            .entry(slot)
                            .or_default()
                            .special
                            .insert(key.into(), v.clone());
                        return Ok(v);
                    }
                    "__type_params__" if HAS_TYPE_PARAMS => return Ok(Self::Tuple(Vec::new())),
                    "__qualname__" => return Ok(Self::text(qualname.into())),
                    "__module__" => return Ok(Self::text(module.into())),
                    "__doc__" => return Ok(doc.map_or(Self::None, |d| Self::text(d.into()))),
                    "__name__" => {
                        return Ok(Self::text(
                            qualname.rsplit('.').next().unwrap_or(qualname).into(),
                        ))
                    }
                    "__class__" => return Ok(self.record_field(key)?),
                    "__self__" if receiver.is_some() => return Ok(self.record_field(key)?),
                    _ => (),
                }
                if let Some(attrs) = state.callables.borrow().get(slot) {
                    if let Self::Mapping(_, items) = &attrs.dictionary {
                        if let Some((_, v)) = items.borrow().iter().find(|(k, _)| k.named(key)) {
                            return Ok(v.clone());
                        }
                    }
                }
            }
        }
        let class = match &self {
            Self::Instance(obj) | Self::List(_, Some(obj)) => &obj.0,
            Self::Class(..) => &self,
            _ => return Ok(self.record_field(key)?),
        };
        if let Some(member @ Self::SlotDescriptor(..)) = class.class_member(key) {
            return self.bind_member(member, state);
        }
        if let Some(member) = class
            .class_member(key)
            .filter(|v| matches!(v, Self::MethodDescriptor(..)) || v.is_partialmethod())
        {
            if !matches!(
                member,
                Self::MethodDescriptor(_, _, "property" | "readwrite_property")
            ) {
                if let Self::Instance(obj) | Self::List(_, Some(obj)) = &self {
                    if let Some((_, value)) =
                        obj.1.borrow().iter().find(|(name, _)| name.named(key))
                    {
                        return Ok(value.clone());
                    }
                }
            }
            return self.bind_member(member, state);
        }
        Ok(self.record_field(key)?)
    }
    fn user_call(self, state: &State, mut args: Vec<Self>) -> Result<Self, PyError> {
        if matches!(
            self,
            Self::Nested(_)
                | Self::MethodDescriptor("@object_compare" | "@str_method", _, _)
                | Self::WeakRef(_)
                | Self::Instance(_)
                | Self::BuiltinType(
                    "_io.StringIO"
                        | "_io.FileIO"
                        | "_io.TextIOWrapper"
                        | "collections.deque"
                        | "collections.defaultdict"
                        | "collections.OrderedDict"
                        | "types.GenericAlias"
                        | "re.Pattern"
                        | "re.Match"
                        | "bytearray"
                        | "cell"
                        | "weakref.ReferenceType"
                        | "enumerate"
                        | "operator.attrgetter"
                        | "operator.itemgetter"
                        | "functools.partial"
                        | "functools.partialmethod"
                        | "itertools.accumulate"
                        | "itertools.filterfalse"
                        | "itertools.count"
                        | "itertools.islice"
                        | "itertools.zip_longest"
                        | "_tokenize.TokenizerIter"
                        | "itertools.permutations"
                        | "itertools.product"
                )
        ) {
            return self.call_packed(
                state,
                CallArgs {
                    pos: args,
                    keywords: Vec::new(),
                },
            );
        }
        if let Self::EnumType(spec) = self {
            if matches!(args.as_slice(),[Self::FlagCombination(kind,..)] if *kind == spec) {
                return Ok(args[0].clone());
            }
            if let [Self::EnumMember(kind, i)] = args.as_slice() {
                if *kind == spec {
                    return Ok(Self::EnumMember(spec, *i));
                }
            }
            if args.len() != 1 {
                return Err("TypeError: Enum lookup requires one value".into());
            }
            if spec.string {
                return string_value(&args[0])
                    .ok()
                    .and_then(|s| spec.by_number(s))
                    .ok_or_else(|| format!("ValueError: invalid {} member", spec.name).into());
            }
            if let Self::Float(f) = args[0] {
                if f.is_finite() && f.fract() == 0.0 {
                    if let Some(member) =
                        spec.by_number(&format!("{:.0}", if f == 0.0 { 0.0 } else { f }))
                    {
                        return Ok(member);
                    }
                }
            }
            if spec.flags {
                if let Some(n) = args[0].number() {
                    return Ok(spec.flag_value(n)?);
                }
            }
            return args[0]
                .number()
                .and_then(|n| spec.by_number(n))
                .ok_or_else(|| format!("ValueError: invalid {} member", spec.name).into());
        }
        if let Self::Inspect(v) = &self {
            if matches!(
                v.as_ref(),
                InspectValue::Partial(..)
                    | InspectValue::LruWrapper(..)
                    | InspectValue::LruDecorator(..)
                    | InspectValue::LruMethod(..)
                    | InspectValue::KeyWrapper(..)
                    | InspectValue::Getter(..)
                    | InspectValue::BoundFunction(..)
                    | InspectValue::GenericAlias { .. }
            ) {
                return self.call_packed(
                    state,
                    CallArgs {
                        pos: args,
                        keywords: Vec::new(),
                    },
                );
            }
            if let InspectValue::Unwrapped(slot, _) = v.as_ref() {
                return uncached_dispatch(
                    slot,
                    state,
                    CallArgs {
                        pos: args,
                        keywords: Vec::new(),
                    },
                );
            }
            if let InspectValue::CacheMethod(slot, method) = v.as_ref() {
                if !args.is_empty() {
                    return Err("TypeError: cache method takes no arguments".into());
                }
                let cache = state.caches.borrow_mut().entry(slot).or_default().clone();
                return Ok(cache.method(method, cache_size(slot).unwrap()));
            }
        }
        if matches!(
            self,
            Self::Class(..)
                | Self::BuiltinType(
                    "dict"
                        | "object"
                        | "str"
                        | "types.SimpleNamespace"
                        | "_contextvars.Context"
                        | "_contextvars.ContextVar"
                        | "_contextvars.Token"
                )
        ) || (self.is_class() && self.subclass(&Self::BuiltinType("BaseException"))?)
        {
            return self.call_packed(
                state,
                CallArgs {
                    pos: args,
                    keywords: Vec::new(),
                },
            );
        }
        if let Self::BoundContains(set) = self {
            if args.len() != 1 {
                return Err("TypeError: __contains__ requires one argument".into());
            }
            return Ok(Self::Bool(compare(args.pop().unwrap(), "in", *set)?));
        }
        if matches!(
            self,
            Self::MethodDescriptor(
                _,
                _,
                "wrapper_descriptor" | "method_descriptor" | "builtin_function_or_method"
            ) | Self::UserCallable(
                "@frame.clear"
                    | "@list_sort"
                    | "@deque_method"
                    | "@text_method"
                    | "@stringio_method"
                    | "@poll_method"
                    | "@lock_method"
                    | "@stream_method"
                    | "@bytearray_copy"
                    | "@list_copy"
                    | "@set_copy"
                    | "@dict_copy"
                    | "@dict_fromkeys"
                    | "@object_getstate"
                    | "@context_method"
                    | "@coroutine_method"
                    | "@iter_next"
                    | "@object_str"
                    | "@type_prepare",
                _,
                _
            )
        ) {
            return self.call_packed(
                state,
                CallArgs {
                    pos: args,
                    keywords: Vec::new(),
                },
            );
        }
        if let Self::MethodDescriptor(slot, _, "function" | "staticmethod") = self {
            return dispatch_method(slot, state, args);
        }
        if let Self::UserCallable("@object_init", _, _) = self {
            return if args.is_empty() {
                Ok(Self::None)
            } else {
                Err("TypeError: object.__init__ takes no arguments".into())
            };
        }
        if let Self::UserCallable(slot, _, recv) = self {
            if let Some(value) = recv {
                args.insert(0, value.value())
            }
            return dispatch_method(slot, state, args);
        }
        if matches!(self, Self::BoundAppend(_)) && args.len() == 1 {
            return Ok(self.invoke(args.pop().unwrap())?);
        }
        Err("TypeError: object is not callable".into())
    }
    fn record_field(self, key: &str) -> Result<Self, String> {
        if let Self::EnumType(spec) = &self {
            if let Some(member) = spec.member(key) {
                return Ok(member);
            }
            match key {
                "__name__" | "__qualname__" => return Ok(Self::text(spec.name.into())),
                "__module__" => return Ok(Self::text(spec.module.into())),
                "__members__" => {
                    let rows = spec
                        .members
                        .iter()
                        .map(|(key, _)| (Self::text((*key).into()), spec.member(key).unwrap()))
                        .collect();
                    let Self::Mapping(_, map) = Self::from_map_rows(rows) else {
                        unreachable!()
                    };
                    return Ok(Self::Mapping("mappingproxy", map));
                }
                _ => (),
            }
        }
        if let Self::FlagCombination(_, number, name, _) = &self {
            match key {
                "name" => {
                    return Ok(name
                        .as_ref()
                        .map(|s| Self::text(s.clone()))
                        .unwrap_or(Self::None))
                }
                "value" => return Ok(Self::Int(number.clone())),
                _ => (),
            }
        }
        if let Self::EnumMember(spec, index) = &self {
            let (name, number) = spec.members[*index];
            match key {
                "name" | "_name_" => return Ok(Self::text(name.into())),
                "value" | "_value_" if spec.string => return Ok(Self::text(number.into())),
                "value" | "_value_" => return Ok(Self::Int(number.into())),
                _ => (),
            }
        }

        if let Self::Uuid(n) = self {
            match key {
                "int" => return Ok(Self::Int(n.to_string())),
                "hex" => return Ok(Self::text(format!("{n:032x}"))),
                "urn" => return Ok(Self::text(format!("urn:uuid:{self}"))),
                "bytes" => return Ok(Self::Bytes(n.to_be_bytes().to_vec())),
                _ => (),
            }
        }
        if let Self::Inspect(v) = &self {
            if let Some(field) = v.field(key) {
                return Ok(field);
            }
        }
        if let Self::BoundContains(set) = &self {
            match key {
                "__self__" => return Ok((**set).clone()),
                "__name__" => return Ok(Self::text("__contains__".into())),
                _ => (),
            }
        }
        if let Self::UserCallable(_, name, receiver) = &self {
            if key == "__name__" {
                return Ok(Self::text((*name).into()));
            }
            if key == "__self__" {
                if let Some(value) = receiver {
                    return Ok(value.value());
                }
            }
        }
        if key == "__class__" {
            return Ok(self.runtime_type());
        }
        if key == "__mro__" && self.is_class() {
            return Ok(Self::Tuple(self.class_order()?));
        }
        if key == "__bases__" && self.is_class() {
            return Ok(Self::Tuple(self.direct_bases()));
        }
        if let Self::DetachedModule(m) = &self {
            if key == "__dict__" {
                return Ok(Self::Mapping("dict", m.fields.clone()));
            }
            return m
                .fields
                .borrow()
                .iter()
                .find(|(k, _)| k.named(key))
                .map(|(_, v)| v.clone())
                .ok_or_else(|| format!("AttributeError: module has no attribute '{key}'"));
        }
        if let Self::Namespace(items) = &self {
            if key == "__dict__" {
                return Ok(Self::Mapping("dict", items.clone()));
            }
            return items
                .borrow()
                .iter()
                .find(|(name, _)| name.named(key))
                .map(|(_, v)| v.clone())
                .ok_or_else(|| format!("AttributeError: missing attribute {key}"));
        }
        if let Self::BuiltinType(n) = self {
            if key == "__module__" {
                return Ok(Self::text(
                    n.rsplit_once('.')
                        .map_or("builtins", |(module, _)| module)
                        .into(),
                ));
            }
            if matches!(key, "__name__" | "__qualname__") {
                return Ok(Self::text(n.rsplit('.').next().unwrap().into()));
            }
        }
        if let Self::Instance(obj) | Self::List(_, Some(obj)) = &self {
            if key == "__dict__" {
                if obj.0.class_member(key).is_none() {
                    return Err("AttributeError: instance has no __dict__".into());
                }
                return Ok(Self::Mapping("dict", MapHandle::owned_by(obj)));
            }
            if let Some((_, v)) = obj.1.borrow().iter().find(|(k, _)| k.named(key)) {
                return Ok(v.clone());
            }
            if matches!(key, "__name__" | "__qualname__" | "__bases__") {
                return Err(format!("AttributeError: missing {key}"));
            }
            if key == "__init__" {
                return Err("UnsupportedOperation: bound constructor lookup".into());
            }
            return obj.0.clone().record_field(key);
        }
        if let Self::Exception(e) = &self {
            match key {
                "__cause__" => return Ok(e.cause.borrow().clone().unwrap_or(Self::None)),
                "__context__" => return Ok(e.context.borrow().clone().unwrap_or(Self::None)),
                "__suppress_context__" => return Ok(Self::Bool(e.suppress_context.get())),
                _ => (),
            }
            if key == "value" && e.class.subclass(&Self::BuiltinType("StopIteration"))? {
                return Ok(e.args.first().cloned().unwrap_or(Self::None));
            }
            if matches!(e.class, Self::BuiltinType("UnicodeDecodeError")) {
                if let Some(i) = ["encoding", "object", "start", "end", "reason"]
                    .iter()
                    .position(|k| *k == key)
                {
                    return Ok(e.args[i].clone());
                }
            }
            if key == "__dict__" {
                return Ok(e
                    .attributes
                    .get_or_init(|| Self::dictionary(Vec::new()))
                    .clone());
            }
            if key == "code" {
                if let Some(value) = e.exit_code.borrow().as_ref() {
                    return Ok(value.clone());
                }
            }
            if key == "args" {
                return Ok(Self::Tuple(e.args.clone()));
            }
            if matches!(key, "__name__" | "__qualname__") {
                return Err(format!("AttributeError: missing {key}"));
            }
            if let Some(Self::Mapping(_, attrs)) = e.attributes.get() {
                if let Some((_, v)) = attrs.borrow().iter().find(|(k, _)| k.named(key)) {
                    return Ok(v.clone());
                }
            }
            if matches!(key, "name" | "path")
                && e.class.subclass(&Self::BuiltinType("ImportError"))?
            {
                return Ok(Self::None);
            }
            return e.class.clone().record_field(key);
        }
        if let Self::Class(name, fields, _) = &self {
            if key == "__dict__" {
                return Ok(Self::Mapping(
                    "mappingproxy",
                    std::rc::Rc::new(MapHandle {
                        entries: fields.clone(),
                        owner: None,
                        default_factory: None,
                        ordered: false,
                    }),
                ));
            }
            if matches!(key, "__name__" | "__qualname__") {
                return Ok(Self::text(name.rsplit('.').next().unwrap().into()));
            }
            return self
                .class_member(key)
                .ok_or_else(|| format!("AttributeError: missing {key}"));
        }
        if let Self::Calendar(c) = &self {
            return c
                .field(key)
                .ok_or_else(|| format!("AttributeError: missing {key}"));
        }
        if let Self::Delta(us) = self {
            return match key {
                "days" => Ok(Self::Int(us.div_euclid(DAY_US).to_string())),
                "seconds" => Ok(Self::Int((us.rem_euclid(DAY_US) / 1_000_000).to_string())),
                "microseconds" => Ok(Self::Int(us.rem_euclid(1_000_000).to_string())),
                _ => Err(format!("AttributeError: missing attribute {key}")),
            };
        }
        if let Self::Record(kind, items) = self {
            if let Some(i) = Self::record_keys(kind).iter().position(|k| *k == key) {
                return Ok(items.get(i).cloned().unwrap_or(Self::None));
            }
        }
        Err(format!("AttributeError: missing attribute {key}"))
    }
    fn sequence(&self) -> Option<&[Self]> {
        match self {
            Self::Tuple(t) => Some(t),
            Self::Record("inspect.FrameInfo", t) => Some(&t[..6]),
            Self::Record("dis.Positions", t) => Some(t),
            Self::Record(
                "inspect.Attribute" | "asyncgen_hooks" | "CacheInfo" | "sys.flags"
                | "grp.struct_group" | "pwd.struct_passwd",
                t,
            ) => Some(t),
            Self::Record(kind, t) => Some(&t[..if *kind == "time.struct_time" { 9 } else { 5 }]),
            _ => None,
        }
    }
    fn map_element(kind: &str, key: &Value, value: &Self) -> Self {
        match kind {
            "dict_items" => Self::Tuple(vec![key.clone(), value.clone()]),
            "dict_values" => value.clone(),
            _ => key.clone(),
        }
    }
    fn named(&self, key: &str) -> bool {
        matches!(self,Self::Str(name) if name.as_ref()==key)
    }
    fn key_supported(&self) -> bool {
        match self {
            Self::Contextual(ContextValue::Var(_) | ContextValue::Missing)
            | Self::EnumMember(..)
            | Self::FlagCombination(..) => true,
            Self::BuiltinType(_)
            | Self::Class(..)
            | Self::EnumType(_)
            | Self::Str(_)
            | Self::Bytes(_)
            | Self::Int(_)
            | Self::Bool(_)
            | Self::NotImplemented
            | Self::None => true,
            Self::Instance(obj) => {
                obj.0.class_member("__eq__").is_none() && obj.0.class_member("__hash__").is_none()
            }
            Self::UserCallable(_, _, None) | Self::Nested(_) => true,
            Self::Float(x) => !x.is_nan(),
            Self::Tuple(items) => items.iter().all(Self::key_supported),
            _ => false,
        }
    }
    fn map_put(items: &mut Vec<(Self, Self)>, key: Self, value: Self) {
        if let Some((_, v)) = items.iter_mut().find(|(k, _)| equal(k, &key)) {
            *v = value;
        } else {
            items.push((key, value));
        }
    }
    fn contains_map(&self, target: &SharedMap) -> bool {
        self.contains_map_visited(target, &mut std::collections::HashSet::new())
    }
    fn contains_map_visited(
        &self,
        target: &SharedMap,
        seen: &mut std::collections::HashSet<*const InstanceData>,
    ) -> bool {
        if let Self::Instance(obj) = self {
            if !seen.insert(std::rc::Rc::as_ptr(obj)) {
                return false;
            }
        }
        match self {
            Self::Inspect(p) if matches!(p.as_ref(), InspectValue::Getter(..)) => {
                let InspectValue::Getter(_, keys) = p.as_ref() else {
                    unreachable!()
                };
                keys.iter()
                    .any(|key| key.contains_map_visited(target, seen))
            }
            Self::Inspect(p) if matches!(p.as_ref(), InspectValue::Partial(..)) => {
                let InspectValue::Partial(binding, f, args, kw) = p.as_ref() else {
                    unreachable!()
                };
                [f, args, kw]
                    .iter()
                    .copied()
                    .chain(match binding {
                        PartialBinding::BoundPartial(v) | PartialBinding::Method(v) => v.as_ref(),
                        _ => None,
                    })
                    .any(|v| v.contains_map_visited(target, seen))
            }
            Self::UserCallable(_, _, Some(Receiver::Strong(v))) => {
                v.contains_map_visited(target, seen)
            }
            Self::Mapping(_, m) | Self::Namespace(m) => {
                std::rc::Rc::ptr_eq(m.as_ref(), target)
                    || m.borrow()
                        .iter()
                        .any(|(_, v)| v.contains_map_visited(target, seen))
            }
            Self::List(l, _) | Self::BoundAppend(l) | Self::Set(_, l) => l
                .borrow()
                .iter()
                .any(|v| v.contains_map_visited(target, seen)),
            Self::Instance(obj) => {
                std::rc::Rc::ptr_eq(&obj.1, target)
                    || obj
                        .1
                        .borrow()
                        .iter()
                        .any(|(_, v)| v.contains_map_visited(target, seen))
            }
            Self::Exception(e) => e.args.iter().any(|v| v.contains_map_visited(target, seen)),
            Self::Tuple(t) | Self::Record(_, t) => {
                t.iter().any(|v| v.contains_map_visited(target, seen))
            }
            _ => false,
        }
    }
    fn dictionary(entries: Vec<(String, Value)>) -> Self {
        let mut items = Vec::new();
        for (key, value) in entries {
            Self::map_put(&mut items, Self::text(key), value);
        }
        Self::from_map_rows(items)
    }
    fn from_map_rows(items: Vec<(Self, Self)>) -> Self {
        Self::map_with_options(items, None, false)
    }
    fn map_with_options(items: Vec<(Self, Self)>, factory: Option<Value>, ordered: bool) -> Self {
        Self::Mapping(
            "dict",
            std::rc::Rc::new(MapHandle {
                entries: std::rc::Rc::new(std::cell::RefCell::new(items)),
                owner: None,
                default_factory: factory.map(std::cell::RefCell::new),
                ordered,
            }),
        )
    }
    fn mapping_entries(self) -> Result<Vec<(Value, Value)>, String> {
        match self {
            Self::Mapping("dict" | "mappingproxy", entries) => Ok(entries.borrow().clone()),
            _ => Err("TypeError: dictionary unpacking requires a mapping".into()),
        }
    }
    fn parse_uuid(self) -> Result<Self, String> {
        let Self::Str(text) = self else {
            return Err("TypeError: UUID hex argument requires a string".into());
        };
        let raw = text.replace("urn:", "").replace("uuid:", "");
        let hex = raw.trim_matches(['{', '}']).replace('-', "");
        if hex.chars().count() != 32 {
            return Err("ValueError: badly formed hexadecimal UUID string".into());
        }
        let value = hex.trim();
        let value = value.strip_prefix('+').unwrap_or(value);
        let digits = value
            .strip_prefix("0x")
            .or_else(|| value.strip_prefix("0X"))
            .unwrap_or(value);
        let digits = if digits.len() != value.len() {
            digits.strip_prefix('_').unwrap_or(digits)
        } else {
            digits
        };
        if digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
            return Err("ValueError: invalid hexadecimal digits".into());
        }
        u128::from_str_radix(&digits.replace('_', ""), 16)
            .map(Self::Uuid)
            .map_err(|_| "ValueError: invalid hexadecimal digits".into())
    }
    fn list(items: Vec<Value>) -> Self {
        Self::List(std::rc::Rc::new(std::cell::RefCell::new(items)), None)
    }
    fn bind_append(self, state: &State) -> Result<Self, PyError> {
        if matches!(
            self,
            Self::BuiltinType("list") | Self::Deque(_) | Self::Instance(_) | Self::Class(..)
        ) {
            return self.load_attr("append", state);
        }
        if let Self::List(l, _) = self {
            Ok(Self::BoundAppend(l))
        } else {
            Err("AttributeError: append requires list".into())
        }
    }
    fn invoke(self, v: Self) -> Result<Self, String> {
        if let Self::BoundAppend(l) = self {
            Self::List(l, None).append(v)
        } else {
            Err("TypeError: object is not callable".into())
        }
    }
    fn append(&self, value: Self) -> Result<Self, String> {
        let Self::List(items, _) = self else {
            return Err("AttributeError: append requires list".into());
        };
        // Keep the supported heap acyclic until recursive repr/equality are implemented.
        if value.contains_list(items) {
            return Err("UnsupportedOperation: cyclic list".into());
        }
        items.borrow_mut().push(value);
        Ok(Self::None)
    }
    fn contains_list(&self, needle: &std::rc::Rc<std::cell::RefCell<Vec<Value>>>) -> bool {
        self.contains_list_visited(needle, &mut std::collections::HashSet::new())
    }
    fn contains_list_visited(
        &self,
        needle: &std::rc::Rc<std::cell::RefCell<Vec<Value>>>,
        seen: &mut std::collections::HashSet<*const InstanceData>,
    ) -> bool {
        if let Self::Instance(obj) = self {
            if !seen.insert(std::rc::Rc::as_ptr(obj)) {
                return false;
            }
        }
        match self {
            Self::Inspect(p) if matches!(p.as_ref(), InspectValue::Getter(..)) => {
                let InspectValue::Getter(_, keys) = p.as_ref() else {
                    unreachable!()
                };
                keys.iter()
                    .any(|key| key.contains_list_visited(needle, seen))
            }
            Self::Inspect(p) if matches!(p.as_ref(), InspectValue::Partial(..)) => {
                let InspectValue::Partial(binding, f, args, kw) = p.as_ref() else {
                    unreachable!()
                };
                [f, args, kw]
                    .iter()
                    .copied()
                    .chain(match binding {
                        PartialBinding::BoundPartial(v) | PartialBinding::Method(v) => v.as_ref(),
                        _ => None,
                    })
                    .any(|v| v.contains_list_visited(needle, seen))
            }
            Self::UserCallable(_, _, Some(Receiver::Strong(v))) => {
                v.contains_list_visited(needle, seen)
            }
            Self::BoundAppend(items) | Self::List(items, _) => {
                std::rc::Rc::ptr_eq(items, needle)
                    || items
                        .borrow()
                        .iter()
                        .any(|v| v.contains_list_visited(needle, seen))
            }
            // Object attributes do not recurse when formatting a container. The
            // collector traverses object/list cycles when their last owner drops.
            Self::Instance(_) => false,
            Self::Exception(e) => e.args.iter().any(|v| v.contains_list_visited(needle, seen)),
            Self::Record(_, t) | Self::Tuple(t) => {
                t.iter().any(|v| v.contains_list_visited(needle, seen))
            }
            Self::Mapping(_, d) | Self::Namespace(d) => d
                .borrow()
                .iter()
                .any(|(_, v)| v.contains_list_visited(needle, seen)),
            _ => false,
        }
    }
    fn iter_values(self) -> Result<Box<dyn Iterator<Item = Self>>, String> {
        if let Self::EnumMember(spec, i) = &self {
            if spec.string {
                return Self::text(spec.members[*i].1.into()).iter_values();
            }
        }
        if let Self::Inspect(alias) = &self {
            if let InspectValue::GenericAlias { origin, args, .. } = alias.as_ref() {
                return Ok(Box::new(std::iter::once(inspected(
                    InspectValue::GenericAlias {
                        origin: origin.clone(),
                        args: args.clone(),
                        unpacked: true,
                    },
                ))));
            }
        }
        if let Self::Record(_, _) = &self {
            return Ok(Box::new(self.sequence().unwrap().to_vec().into_iter()));
        }
        match self {
            Self::Contextual(ContextValue::Map(c)) => Ok(Box::new(
                c.entries
                    .borrow()
                    .iter()
                    .map(|(v, _)| Self::Contextual(ContextValue::Var(v.clone())))
                    .collect::<Vec<_>>()
                    .into_iter(),
            )),
            Self::Traceback(t) => Ok(Box::new(
                t.iter()
                    .copied()
                    .map(Self::TraceFrame)
                    .collect::<Vec<_>>()
                    .into_iter(),
            )),
            Self::ByteArray(b) => {
                let mut index = 0;
                Ok(Box::new(std::iter::from_fn(move || {
                    let byte = b.borrow().get(index).copied()?;
                    index += 1;
                    Some(Self::Int(byte.to_string()))
                })))
            }
            Self::Bytes(b) => Ok(Box::new(b.into_iter().map(|n| Self::Int(n.to_string())))),
            Self::List(items, _) => {
                let mut i = 0;
                Ok(Box::new(std::iter::from_fn(move || {
                    let value = items.borrow().get(i).cloned();
                    i += 1;
                    value
                })))
            }
            Self::Deque(q) => Ok(Box::new(q.items.borrow().clone().into_iter())),
            Self::EnumType(spec) => Ok(Box::new(spec.canonical())),
            Self::Tuple(t) => Ok(Box::new(t.into_iter())),
            Self::Str(s) => Ok(Box::new(
                s.chars()
                    .map(|c| Self::text(c.to_string()))
                    .collect::<Vec<_>>()
                    .into_iter(),
            )),
            Self::Set(_, items) => Ok(Box::new(items.borrow().clone().into_iter())),
            Self::Mapping(kind, d) => Ok(Box::new(
                d.borrow()
                    .iter()
                    .map(|(k, v)| Self::map_element(kind, k, v))
                    .collect::<Vec<_>>()
                    .into_iter(),
            )),
            _ => Err("TypeError: object is not iterable".into()),
        }
    }
    fn iter_in(self, state: &State) -> Result<Self, PyError> {
        if let Some(method) = self.runtime_type().class_member("__iter__") {
            let it = self
                .bind_member(method, state)?
                .user_call(state, Vec::new())?;
            return if matches!(it, Self::Iterator(..))
                || it.runtime_type().class_member("__next__").is_some()
            {
                Ok(it)
            } else {
                Err("TypeError: __iter__ returned a non-iterator".into())
            };
        }
        Ok(self.as_iterator()?)
    }
    fn python_iter(self, state: &State) -> Result<PythonIter, PyError> {
        if matches!(self, Self::Iterator(..))
            || matches!(self, Self::Instance(_) | Self::List(_, Some(_)))
                && self.runtime_type().class_member("__iter__").is_some()
        {
            let it = self.iter_in(state)?;
            let owned = State(state.0.clone());
            return Ok(Box::new(std::iter::from_fn(move || {
                match it.clone().next_in(&owned, None) {
                    Ok(v) => Some(Ok(v)),
                    Err(e) if e.matches_kind("StopIteration") => None,
                    Err(e) => Some(Err(e)),
                }
            })));
        }
        Ok(Box::new(
            self.checked_iter()?.map(|item| item.map_err(PyError::from)),
        ))
    }
    fn checked_iter_in(self, state: &State) -> Result<FallibleIter, PyError> {
        Ok(Box::new(
            self.python_iter(state)?
                .map(|item| item.map_err(|e| e.to_string())),
        ))
    }
    fn unpack_in(self, state: &State, size: usize) -> Result<Vec<Self>, PyError> {
        let values = self
            .checked_iter_in(state)?
            .take(size + 1)
            .collect::<Result<Vec<_>, _>>()?;
        if values.len() != size {
            return Err("ValueError: unpacking length mismatch".into());
        }
        Ok(values)
    }
    fn unpack(self, size: usize) -> Result<Vec<Self>, String> {
        let values = self
            .checked_iter()?
            .take(size + 1)
            .collect::<Result<Vec<_>, _>>()?;
        if values.len() != size {
            return Err("ValueError: unpacking length mismatch".into());
        }
        Ok(values)
    }
    fn truth(&self) -> bool {
        match self {
            Self::Deque(q) => !q.items.borrow().is_empty(),
            Self::List(t, _) => !t.borrow().is_empty(),
            Self::Set(_, items) => !items.borrow().is_empty(),
            Self::Mapping(_, d) => !d.borrow().is_empty(),
            Self::Record(_, _) => true,
            Self::Tuple(t) => !t.is_empty(),
            Self::Str(s) => !s.is_empty(),
            Self::ByteArray(b) => !b.borrow().is_empty(),
            Self::Bytes(b) => !b.is_empty(),
            Self::Contextual(ContextValue::Map(ctx)) => !ctx.entries.borrow().is_empty(),
            Self::Contextual(_) => true,
            Self::FlagCombination(_, n, ..) => n != "0",
            Self::EnumMember(spec, i) if spec.string => !spec.members[*i].1.is_empty(),
            Self::EnumMember(spec, i) if spec.integer => spec.members[*i].1 != "0",
            Self::BoundAppend(_)
            | Self::DetachedModule(_)
            | Self::Module(_)
            | Self::Uuid(_)
            | Self::EnumMember(..)
            | Self::EnumType(_)
            | Self::Compiled(_)
            | Self::Pattern(_)
            | Self::Match(_)
            | Self::Object(_)
            | Self::ExceptionTrace(_)
            | Self::WeakRef(_)
            | Self::Union(_)
            | Self::Cell(_)
            | Self::Nested(_)
            | Self::Traceback(_)
            | Self::Frame(_)
            | Self::Coroutine(_)
            | Self::Code(_)
            | Self::TraceFrame(_)
            | Self::File(_)
            | Self::Namespace(_)
            | Self::InputStream(_)
            | Self::Lock(_)
            | Self::StringIO(_)
            | Self::SqliteConnection(_)
            | Self::Poll(_)
            | Self::OutputStream(..) => true,
            Self::Inspect(v) => !matches!(v.as_ref(), InspectValue::Kind(0)),
            Self::Descriptor(..)
            | Self::SlotDescriptor(..)
            | Self::BuiltinType(_)
            | Self::MethodDescriptor(..)
            | Self::UserCallable(..)
            | Self::Iterator(..)
            | Self::BoundContains(_)
            | Self::Instance(_)
            | Self::Exception(_)
            | Self::Class(_, _, _)
            | Self::Calendar(_)
            | Self::Zone(_) => true,
            Self::Delta(us) => *us != 0,
            Self::Float(n) => *n != 0.0,
            Self::Int(n) => n != "0",
            Self::Bool(b) => *b,
            Self::NotImplemented => true,
            Self::None => false,
        }
    }
    fn join_strings(self, separator: &str) -> Result<Self, String> {
        let items: Vec<String> = self.iter_values()?.map(|v| v.to_string()).collect();
        Ok(Self::text(items.join(separator)))
    }
    fn utc_time_fields(&self) -> Result<Self, String> {
        if matches!(self, Self::Float(_) | Self::None) {
            return Err(
                "UnsupportedOperation: gmtime requires an explicit integer timestamp".into(),
            );
        }
        let timestamp: i64 = self
            .number()
            .ok_or("TypeError: expected integer timestamp")?
            .parse()
            .map_err(|_| "OverflowError: timestamp outside integer range")?;
        let days = timestamp.div_euclid(86_400);
        let seconds = timestamp.rem_euclid(86_400);
        // Gregorian civil date from a day number. Shift the origin to March
        // so that the leap day is the last day in each four-year cycle.
        let z = days + 719468;
        let era = z.div_euclid(146097);
        let day_of_era = z.rem_euclid(146097);
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
        let march_day = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let march_month = (5 * march_day + 2) / 153;
        let day = march_day - (153 * march_month + 2) / 5 + 1;
        let month = if march_month < 10 {
            march_month + 3
        } else {
            march_month - 9
        };
        let year = era * 400 + year_of_era + i64::from(month <= 2);
        if !(1..=9999).contains(&year) {
            return Err("UnsupportedOperation: UTC calendar years outside 1..9999".into());
        }
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let year_day = if month <= 2 {
            day + 31 * (month - 1)
        } else {
            march_day + 60 + i64::from(leap)
        };
        let fields = [
            year,
            month,
            day,
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60,
            (days + 3).rem_euclid(7),
            year_day,
            0,
        ];
        let mut values: Vec<_> = fields.iter().map(|n| Self::Int(n.to_string())).collect();
        values.extend([Self::text("GMT".into()), Self::Int("0".into())]);
        Ok(Self::Record("time.struct_time", values))
    }
    fn length_in(&self, state: &State) -> Result<Self, PyError> {
        if matches!(self, Self::Instance(_) | Self::List(_, Some(_)))
            && self.runtime_type().class_member("__len__").is_some()
        {
            let length = self.clone().item_method("__len__", state, vec![])?;
            return match ssize(&length)? {
                n if n < 0 => Err("ValueError: __len__() should return >= 0".into()),
                n => Ok(Self::Int(n.to_string())),
            };
        }
        Ok(self.length()?)
    }
    fn length(&self) -> Result<Self, String> {
        let n = match self {
            Self::Contextual(ContextValue::Map(c)) => c.entries.borrow().len(),
            Self::EnumType(spec) => spec.canonical().count(),
            Self::Traceback(t) => t.len(),
            Self::Deque(q) => q.items.borrow().len(),
            Self::List(t, _) => t.borrow().len(),
            Self::Set(_, items) => items.borrow().len(),
            Self::Mapping(_, d) => d.borrow().len(),
            Self::Record(_, _) => self.sequence().unwrap().len(),
            Self::Tuple(items) => items.len(),
            Self::Str(s) => s.chars().count(),
            Self::EnumMember(spec, i) if spec.string => spec.members[*i].1.chars().count(),
            Self::ByteArray(b) => b.borrow().len(),
            Self::Bytes(b) => b.len(),
            _ => return Err("TypeError: object has no len()".into()),
        };
        Ok(Self::Int(n.to_string()))
    }
    fn offset(&self, len: usize) -> Result<i128, String> {
        let n = self
            .number()
            .ok_or("TypeError: expected an integer index")?;
        let n = n.parse::<i128>().unwrap_or_else(|_| {
            if n.starts_with('-') {
                i128::MIN
            } else {
                i128::MAX
            }
        });
        Ok(if n < 0 { n + len as i128 } else { n })
    }
    fn hashable(&self) -> bool {
        match self {
            Self::Contextual(ContextValue::Map(_) | ContextValue::Token(_)) => false,
            Self::Inspect(k) if matches!(k.as_ref(), InspectValue::KeyWrapper(..)) => false,
            Self::WeakRef(r) => r.is_hashable(),
            Self::Set(frozen, _) => *frozen,
            Self::Mapping(kind, _) => *kind == "dict_values",
            Self::Deque(_)
            | Self::ByteArray(_)
            | Self::List(_, _)
            | Self::Namespace(_)
            | Self::Cell(_) => false,
            _ => self
                .sequence()
                .is_none_or(|items| items.iter().all(Self::hashable)),
        }
    }
    fn item_method(self, name: &str, state: &State, args: Vec<Value>) -> Result<Value, PyError> {
        let class = self.runtime_type();
        let method = class
            .class_member(name)
            .ok_or_else(|| format!("TypeError: {} does not implement {name}", self.type_name()))?;
        self.bind_member(method, state)?.user_call(state, args)
    }
    fn load_item(self, index: Self, state: &State) -> Result<Self, PyError> {
        if matches!(
            &self,
            Self::BuiltinType(
                "dict"
                    | "list"
                    | "tuple"
                    | "set"
                    | "frozenset"
                    | "type"
                    | "collections.deque"
                    | "collections.defaultdict"
                    | "collections.OrderedDict"
                    | "re.Pattern"
                    | "re.Match"
            )
        ) {
            return Ok(generic_alias(self, index));
        }
        if let Self::Mapping("dict", map) = &self {
            if let Some(factory) = &map.default_factory {
                match self.clone().index(index.clone()) {
                    Err(err) if err.starts_with("KeyError:") => {
                        let factory = factory.borrow().clone();
                        if matches!(factory, Self::None) {
                            return Err(err.into());
                        }
                        let value = factory.call_packed(state, CallArgs::default())?;
                        self.store_item(index, value.clone())?;
                        return Ok(value);
                    }
                    result => return Ok(result?),
                }
            }
        }
        if matches!(self, Self::Instance(_)) {
            return self.item_method("__getitem__", state, vec![index]);
        }
        Ok(self.index(index)?)
    }
    fn assign_item(self, index: Self, value: Self, state: &State) -> Result<(), PyError> {
        if matches!(self, Self::Instance(_)) {
            self.item_method("__setitem__", state, vec![index, value])?;
            Ok(())
        } else {
            Ok(self.store_item(index, value)?)
        }
    }
    fn delete_item(self, index: Self, state: &State) -> Result<(), PyError> {
        if matches!(self, Self::Instance(_)) {
            self.item_method("__delitem__", state, vec![index])?;
        } else if matches!(self, Self::List(_, _) | Self::Mapping("dict", _)) {
            self.method("pop", vec![index])?;
        } else {
            return Err("TypeError: object does not support item deletion".into());
        }
        Ok(())
    }
    fn index(self, index: Self) -> Result<Self, String> {
        if let Self::EnumMember(spec, i) = &self {
            if spec.string {
                return Self::text(spec.members[*i].1.into()).index(index);
            }
        }
        if let Self::Contextual(ContextValue::Map(c)) = self {
            return c
                .lookup(context_variable(&index)?)
                .ok_or_else(|| format!("KeyError: {index}"));
        }
        if let Self::Traceback(t) = self {
            return Value::Tuple(t.iter().copied().map(Value::TraceFrame).collect()).index(index);
        }
        if let Self::EnumType(spec) = self {
            return match index {
                Self::Str(key) => spec.member(&key).ok_or_else(|| format!("KeyError: {key}")),
                _ => Err("KeyError: unknown Enum member".into()),
            };
        }
        if let Self::Match(m) = self {
            return m.group_at(RegexMatch::group_index(&index)?);
        }

        if let Self::ByteArray(b) = &self {
            let b = b.borrow();
            let i = index.offset(b.len())?;
            return usize::try_from(i)
                .ok()
                .and_then(|i| b.get(i))
                .map(|v| Self::Int(v.to_string()))
                .ok_or_else(|| "IndexError: bytearray index out of range".into());
        }
        if let Self::Bytes(b) = &self {
            return usize::try_from(index.offset(b.len())?)
                .ok()
                .and_then(|i| b.get(i))
                .map(|n| Self::Int(n.to_string()))
                .ok_or_else(|| "IndexError: index out of range".into());
        }
        if let Self::Deque(q) = &self {
            let items = q.items.borrow();
            return usize::try_from(index.offset(items.len())?)
                .ok()
                .and_then(|i| items.get(i))
                .cloned()
                .ok_or_else(|| "IndexError: deque index out of range".into());
        }
        if let Self::List(items, _) = &self {
            let t = items.borrow();
            return usize::try_from(index.offset(t.len())?)
                .ok()
                .and_then(|i| t.get(i))
                .cloned()
                .ok_or_else(|| "IndexError: list index out of range".into());
        }
        if let Self::Mapping("dict" | "mappingproxy", items) = self {
            if !index.hashable() {
                return Err("TypeError: unhashable key".into());
            }
            if let Some((_, v)) = items.borrow().iter().find(|(k, _)| equal(k, &index)) {
                return Ok(v.clone());
            }
            return Err(format!("KeyError: {index}"));
        }
        if let Self::Str(s) = &self {
            let i = index.offset(s.chars().count())?;
            return usize::try_from(i)
                .ok()
                .and_then(|i| s.chars().nth(i))
                .map(|c| Self::text(c.to_string()))
                .ok_or_else(|| "IndexError: string index out of range".into());
        }
        let Some(t) = self.sequence() else {
            return Err("UnsupportedOperation: indexing requires a tuple".into());
        };
        let i = index.offset(t.len())?;
        usize::try_from(i)
            .ok()
            .and_then(|i| t.get(i))
            .cloned()
            .ok_or_else(|| "IndexError: tuple index out of range".into())
    }
    fn store_slice(self, start: Self, stop: Self, value: Self) -> Result<(), String> {
        if let Self::Instance(obj) = &self {
            let bytes = value.into_buffer()?;
            let mut slot = obj.5.borrow_mut();
            let region = slot
                .as_deref_mut()
                .and_then(|s| s.downcast_mut::<Box<dyn NativeByteRegion>>())
                .ok_or("TypeError: object does not support slice assignment")?;
            return region.write(byte_region_bounds(&start, &stop, region.len()?)?, &bytes);
        }
        let len = match &self {
            Self::List(items, _) => items.borrow().len(),
            Self::ByteArray(bytes) => bytes.borrow().len(),
            _ => return Err("TypeError: object does not support slice assignment".into()),
        };
        let bound = |v: Self, default| {
            if matches!(v, Self::None) {
                Ok(default)
            } else {
                v.offset(len).map(|n| n.clamp(0, len as i128) as usize)
            }
        };
        let first = bound(start, 0)?;
        let last = bound(stop, len)?.max(first);
        let replacement = value.checked_iter()?.collect::<Result<Vec<_>, _>>()?;
        if let Self::ByteArray(bytes) = self {
            let replacement = replacement
                .iter()
                .map(Value::byte_value)
                .collect::<Result<Vec<_>, _>>()?;
            bytes.borrow_mut().splice(first..last, replacement);
            return Ok(());
        }
        let Self::List(items, _) = self else {
            unreachable!()
        };
        if replacement.iter().any(|v| v.contains_list(&items)) {
            return Err("UnsupportedOperation: cyclic list".into());
        }
        items.borrow_mut().splice(first..last, replacement);
        Ok(())
    }
    fn slice_in(self, start: Self, stop: Self, state: &State) -> Result<Self, PyError> {
        if let Self::Instance(obj) = &self {
            let payload = obj.5.borrow();
            if let Some(region) = payload
                .as_deref()
                .and_then(|v| v.downcast_ref::<Box<dyn NativeByteRegion>>())
            {
                return Ok(Self::Bytes(region.read(byte_region_bounds(
                    &start,
                    &stop,
                    region.len()?,
                )?)?));
            }
            if let Some(array) = payload
                .as_deref()
                .and_then(|v| v.downcast_ref::<NativeArray>())
            {
                let len = array.bytes.len() / array.width;
                let bound = |v: Self, default| -> Result<usize, String> {
                    if v == Self::None {
                        Ok(default)
                    } else {
                        Ok(v.offset(len)?.clamp(0, len as i128) as usize)
                    }
                };
                let first = bound(start, 0)?;
                let end = bound(stop, len)?.max(first);
                let out = obj.0.clone().new_instance(state)?;
                if let Self::Instance(instance) = &out {
                    *instance.5.borrow_mut() = Some(Box::new(NativeArray {
                        code: array.code,
                        width: array.width,
                        bytes: array.bytes[first * array.width..end * array.width].to_vec(),
                    }));
                }
                return Ok(out);
            }
        }
        Ok(self.slice(start, stop)?)
    }
    fn slice(self, start: Self, stop: Self) -> Result<Self, String> {
        if let Self::EnumMember(spec, i) = &self {
            if spec.string {
                return Self::text(spec.members[*i].1.into()).slice(start, stop);
            }
        }
        if let Self::Bytes(bytes) = self {
            let bound = |v: Self, default| {
                if v == Self::None {
                    Ok(default)
                } else {
                    v.offset(bytes.len())
                        .map(|i| i.clamp(0, bytes.len() as i128) as usize)
                }
            };
            let start = bound(start, 0)?;
            let stop = bound(stop, bytes.len())?;
            return Ok(Self::Bytes(bytes[start..stop.max(start)].to_vec()));
        }
        let list = matches!(self, Self::List(_, _));
        let t = match self {
            Self::List(v, _) => v.borrow().clone(),
            Self::Record(_, _) => self.sequence().unwrap().to_vec(),
            Self::Tuple(v) => v,
            Self::Str(s) => {
                let len = if s.is_ascii() {
                    s.len()
                } else {
                    s.chars().count()
                };
                let bound = |v: Self, default| -> Result<usize, String> {
                    if v == Self::None {
                        Ok(default)
                    } else {
                        Ok(v.offset(len)?.clamp(0, len as i128) as usize)
                    }
                };
                let first = bound(start, 0)?;
                let end = bound(stop, len)?.max(first);
                if first == 0 && end == len {
                    return Ok(Self::Str(s));
                }
                if s.is_ascii() {
                    return Ok(Self::text(s[first..end].into()));
                }
                return Ok(Self::text(
                    s.chars().skip(first).take(end - first).collect(),
                ));
            }
            _ => return Err("TypeError: value does not support slices".into()),
        };
        let bound = |v: Self, default| {
            if v == Self::None {
                Ok(default)
            } else {
                v.offset(t.len())
                    .map(|i| i.clamp(0, t.len() as i128) as usize)
            }
        };
        let start = bound(start, 0)?;
        let stop = bound(stop, t.len())?;
        let items = t[start..stop.max(start)].to_vec();
        Ok(if list {
            Self::list(items)
        } else {
            Self::Tuple(items)
        })
    }
    fn index_int(self) -> Result<Self, String> {
        self.number()
            .map(|s| Self::Int(s.into()))
            .ok_or_else(|| "TypeError: integer required".into())
    }
    fn as_float(&self) -> Result<f64, String> {
        if let Self::Float(x) = self {
            return Ok(*x);
        }
        let x: f64 = self
            .number()
            .ok_or("TypeError: real number required")?
            .parse()
            .map_err(|_| "OverflowError: float conversion")?;
        if !x.is_finite() {
            return Err("OverflowError: int too large to convert to float".into());
        }
        Ok(x)
    }
    fn modf(self) -> Result<Self, String> {
        let x = self.as_float()?;
        Ok(Self::Tuple(vec![
            Self::Float(if x.is_infinite() {
                0.0_f64.copysign(x)
            } else {
                x.fract().copysign(x)
            }),
            Self::Float(x.trunc()),
        ]))
    }
    fn number(&self) -> Option<&str> {
        match self {
            Self::FlagCombination(_, n, ..) => Some(n.as_str()),
            Self::EnumMember(spec, i) if spec.integer => Some(spec.members[*i].1),
            Self::Int(n) => Some(n),
            Self::Inspect(v) => match v.as_ref() {
                InspectValue::Kind(i) => Some(["0", "1", "2", "3", "4"][*i]),
                _ => None,
            },
            Self::Bool(true) => Some("1"),
            Self::Bool(false) => Some("0"),
            _ => None,
        }
    }
    fn into_buffer(self) -> Result<Vec<u8>, String> {
        match self {
            Self::Bytes(b) => Ok(b),
            Self::ByteArray(b) => Ok(b.borrow().clone()),
            Self::Instance(obj) => {
                let slot = obj.5.borrow();
                if let Some(a) = slot
                    .as_deref()
                    .and_then(|v| v.downcast_ref::<NativeArray>())
                {
                    return Ok(a.bytes.clone());
                }
                let region = slot
                    .as_deref()
                    .and_then(|v| v.downcast_ref::<Box<dyn NativeByteRegion>>())
                    .ok_or("TypeError: a bytes-like object is required")?;
                region.read(0..region.len()?)
            }
            other => Err(format!(
                "TypeError: can't concat {} to bytes",
                other.type_name()
            )),
        }
    }
    fn add(self, other: Self) -> Result<Self, String> {
        if matches!(&self, Self::EnumMember(spec, _) if spec.string)
            || matches!(&other, Self::EnumMember(spec, _) if spec.string)
        {
            if let (Some(a), Some(b)) = (text_value(&self), text_value(&other)) {
                return Ok(Self::text(format!("{a}{b}")));
            }
        }
        if let (Self::Delta(a), Self::Delta(b)) = (&self, &other) {
            return Self::checked_delta(a + b);
        }
        if matches!(self, Self::Float(_)) || matches!(other, Self::Float(_)) {
            return Ok(Self::Float(self.as_float()? + other.as_float()?));
        }
        match (self, other) {
            (Self::Bytes(mut a), b) => {
                a.extend(b.into_buffer()?);
                Ok(Self::Bytes(a))
            }
            (Self::ByteArray(a), b) => {
                let mut bytes = a.borrow().clone();
                bytes.extend(b.into_buffer()?);
                Ok(Self::ByteArray(std::rc::Rc::new(bytes.into())))
            }
            (Self::Str(a), Self::Str(b)) => Ok(if a.is_empty() {
                Self::Str(b)
            } else if b.is_empty() {
                Self::Str(a)
            } else {
                Self::text(format!("{a}{b}"))
            }),
            (Self::List(a, _), Self::List(b, _)) => Ok(Self::list(
                a.borrow()
                    .iter()
                    .chain(b.borrow().iter())
                    .cloned()
                    .collect(),
            )),
            (Self::Tuple(mut a), Self::Tuple(b)) => {
                a.extend(b);
                Ok(Self::Tuple(a))
            }
            (a, b) => match (a.number(), b.number()) {
                (Some(a), Some(b)) => Ok(Self::Int(integer_add(a, b))),
                _ => Err("TypeError: unsupported operand types for +".into()),
            },
        }
    }
    fn aug_add(self, other: Self) -> Result<Self, String> {
        if let Self::ByteArray(b) = &self {
            let bytes = other.into_buffer()?;
            b.borrow_mut().extend(bytes);
            return Ok(self);
        }
        if let Self::List(t, _) = &self {
            let values: Vec<_> = other.iter_values()?.collect();
            if values.iter().any(|v| v.contains_list(t)) {
                return Err("UnsupportedOperation: cyclic list".into());
            }
            t.borrow_mut().extend(values);
            Ok(self)
        } else {
            self.add(other)
        }
    }
    fn integer_op(&self, op: &str, other: &Self) -> Result<Self, String> {
        if op == "|"
            && (self.is_class()
                || other.is_class()
                || matches!(self, Self::Union(_))
                || matches!(other, Self::Union(_)))
        {
            let mut members = Vec::new();
            for operand in [self, other] {
                let types = match operand {
                    Self::Union(items) => items.as_slice(),
                    Self::None => &[Self::BuiltinType("NoneType")],
                    t if t.is_class() => std::slice::from_ref(t),
                    _ => return Err("TypeError: invalid union member".into()),
                };
                for t in types {
                    if !members.iter().any(|member| equal(member, t)) {
                        members.push(t.clone());
                    }
                }
            }
            return Ok(if members.len() == 1 {
                members.pop().unwrap()
            } else {
                Self::Union(std::rc::Rc::new(members))
            });
        }
        if matches!(self, Self::Delta(_)) || matches!(other, Self::Delta(_)) {
            return self.duration_op(op, other);
        }
        if op == "*" {
            let sequence = |v: &Self| {
                matches!(
                    v,
                    Self::Bytes(_)
                        | Self::ByteArray(_)
                        | Self::Str(_)
                        | Self::Tuple(_)
                        | Self::List(..)
                )
            };
            let pair = if sequence(self) {
                Some((self, other))
            } else if sequence(other) {
                Some((other, self))
            } else {
                None
            };
            if let Some((items, count)) = pair {
                let n = count
                    .number()
                    .ok_or("TypeError: sequence repeat count must be an integer")?
                    .parse::<isize>()
                    .map_err(|_| "OverflowError: repeat count does not fit in an index")?
                    .max(0) as usize;
                return Ok(match items {
                    Self::Bytes(data) => Self::Bytes(repeat_slice(data, n)?),
                    Self::ByteArray(data) => {
                        Self::ByteArray(std::rc::Rc::new(repeat_slice(&data.borrow(), n)?.into()))
                    }
                    Self::List(data, _) => Self::list(repeat_slice(&data.borrow(), n)?),
                    Self::Tuple(data) => Self::Tuple(repeat_slice(data, n)?),
                    Self::Str(data) => {
                        let bytes = repeat_slice(data.as_bytes(), n)?;
                        Self::text(String::from_utf8(bytes).expect("repetition preserves UTF-8"))
                    }
                    _ => unreachable!(),
                });
            }
            if matches!(self, Self::Float(_)) || matches!(other, Self::Float(_)) {
                return Ok(Self::Float(self.as_float()? * other.as_float()?));
            }
        }
        let a = self.number().ok_or("TypeError: integer operand required")?;
        let b = other
            .number()
            .ok_or("TypeError: integer operand required")?;
        // Unsigned division already rounds down. Keep decimal arithmetic for
        // negative or large operands, overflow and Python's zero-division error.
        if matches!(op, "*" | "//") {
            if let (Ok(x), Ok(y)) = (a.parse::<u64>(), b.parse::<u64>()) {
                let result = if op == "*" {
                    x.checked_mul(y)
                } else {
                    x.checked_div(y)
                };
                if let Some(n) = result {
                    return Ok(Self::Int(n.to_string()));
                }
            }
        }
        if op == "*" {
            let mut product = String::from("0");
            for digit in b.trim_start_matches('-').bytes() {
                if product != "0" {
                    product.push('0');
                }
                for _ in b'0'..digit {
                    product = integer_add(&product, a);
                }
            }
            return Ok(Self::Int(if b.starts_with('-') {
                integer_negate(&product)
            } else {
                product
            }));
        }
        if matches!(op, "&" | "|" | "^") {
            if let Some(spec) = self.flag_type().or_else(|| other.flag_type()) {
                let value = Self::Int(a.into()).integer_op(op, &Self::Int(b.into()))?;
                return spec.flag_value(value.number().unwrap());
            }
            let combine = |left: bool, right: bool| match op {
                "&" => left & right,
                "|" => left | right,
                _ => left ^ right,
            };
            if let (Self::Bool(a), Self::Bool(b)) = (self, other) {
                return Ok(Self::Bool(combine(*a, *b)));
            }
            if let (Ok(a), Ok(b)) = (a.parse::<i128>(), b.parse::<i128>()) {
                return Ok(Self::Int(
                    (match op {
                        "&" => a & b,
                        "|" => a | b,
                        _ => a ^ b,
                    })
                    .to_string(),
                ));
            }
            let (mut x, mut y) = (a.to_owned(), b.to_owned());
            let mut bits = Vec::new();
            while !matches!(x.as_str(), "0" | "-1") || !matches!(y.as_str(), "0" | "-1") {
                let (qx, rx) = integer_divmod(&x, "2")?;
                let (qy, ry) = integer_divmod(&y, "2")?;
                bits.push(combine(rx == "1", ry == "1"));
                (x, y) = (qx, qy);
            }
            let negative = combine(x == "-1", y == "-1");
            let mut result = String::from(if negative { "-1" } else { "0" });
            for bit in bits.into_iter().rev() {
                result = integer_add(&result, &result);
                if bit {
                    result = integer_add(&result, "1");
                }
            }
            return Ok(Self::Int(result));
        }
        if op == "<<" {
            if b.starts_with('-') {
                return Err("ValueError: negative shift count".into());
            }
            let mut result = a.to_owned();
            if a != "0" {
                for _ in 0..b
                    .parse::<usize>()
                    .map_err(|_| "OverflowError: shift count too large")?
                {
                    result = integer_add(&result, &result);
                }
            }
            return Ok(Self::Int(result));
        }
        if op == ">>" {
            if b.starts_with('-') {
                return Err("ValueError: negative shift count".into());
            }
            let mut result = a.to_owned();
            for _ in 0..b.parse::<usize>().unwrap_or(usize::MAX) {
                if result == "0" || result == "-1" {
                    break;
                }
                result = integer_divmod(&result, "2")?.0;
            }
            return Ok(Self::Int(result));
        }
        let (q, r) = integer_divmod(a, b)?;
        Ok(match op {
            "//" => Self::Int(q),
            "%" => Self::Int(r),
            "divmod" => Self::Tuple(vec![Self::Int(q), Self::Int(r)]),
            _ => unreachable!(),
        })
    }
    fn subtract(self, other: Self) -> Result<Self, String> {
        if let (Self::Delta(a), Self::Delta(b)) = (&self, &other) {
            return Self::checked_delta(a - b);
        }
        if matches!(self, Self::Float(_)) || matches!(other, Self::Float(_)) {
            return Ok(Self::Float(self.as_float()? - other.as_float()?));
        }
        match (self.number(), other.number()) {
            (Some(a), Some(b)) => Ok(Self::Int(integer_add(a, &integer_negate(b)))),
            _ => Err("TypeError: unsupported operand types for -".into()),
        }
    }
    fn absolute(self, state: &State) -> Result<Self, PyError> {
        if let Some(n) = self.number() {
            return Ok(Self::Int(n.trim_start_matches('-').into()));
        }
        match self {
            Self::Float(n) => Ok(Self::Float(n.abs())),
            Self::Delta(n) => Ok(Self::checked_delta(n.abs())?),
            _ => {
                if let Some(method) = self.runtime_type().class_member("__abs__") {
                    self.bind_member(method, state)?
                        .call_packed(state, CallArgs::default())
                } else {
                    Err("TypeError: bad operand type for abs()".into())
                }
            }
        }
    }
    fn flag_type(&self) -> Option<&'static EnumSpec> {
        match self {
            Self::EnumMember(spec, _) | Self::FlagCombination(spec, ..) if spec.flags => Some(spec),
            _ => None,
        }
    }
    fn invert(self) -> Result<Self, String> {
        let n = self
            .number()
            .ok_or("TypeError: integer operand required for ~")?;
        let inverse = integer_negate(&integer_add(n, "1"));
        if let Some(spec) = self.flag_type() {
            return spec.flag_value(&inverse);
        }
        Ok(Self::Int(inverse))
    }
    fn signed(self, negative: bool) -> Result<Self, String> {
        if let Self::Delta(us) = self {
            return Self::checked_delta(if negative { -us } else { us });
        }
        if let Self::Float(n) = self {
            return Ok(Self::Float(if negative { -n } else { n }));
        }
        match self.number() {
            Some(n) => Ok(Self::Int(if negative {
                integer_negate(n)
            } else {
                n.into()
            })),
            _ => Err("TypeError: invalid operand for unary sign".into()),
        }
    }
}
// Decimal long division. Adjust the signed result to floor division.
fn integer_divmod(a: &str, b: &str) -> Result<(String, String), String> {
    if b == "0" {
        return Err("ZeroDivisionError: integer division or modulo by zero".into());
    }
    let divisor = b.trim_start_matches('-');
    let negative_divisor = integer_negate(divisor);
    let mut quotient = String::new();
    let mut remainder = String::from("0");
    for digit in a.trim_start_matches('-').chars() {
        if remainder == "0" {
            remainder.clear();
        }
        remainder.push(digit);
        let mut q = b'0';
        while !magnitude_order(&remainder, divisor).is_lt() {
            remainder = integer_add(&remainder, &negative_divisor);
            q += 1;
        }
        if q != b'0' || !quotient.is_empty() {
            quotient.push(char::from(q));
        }
    }
    if quotient.is_empty() {
        quotient.push('0');
    }
    if a.starts_with('-') != b.starts_with('-') {
        quotient = integer_negate(&quotient);
        if remainder != "0" {
            quotient = integer_add(&quotient, "-1");
            remainder = integer_add(divisor, &integer_negate(&remainder));
        }
    }
    if b.starts_with('-') {
        remainder = integer_negate(&remainder);
    }
    Ok((quotient, remainder))
}
fn integer_negate(n: &str) -> String {
    if n == "0" {
        "0".into()
    } else if let Some(abs) = n.strip_prefix('-') {
        abs.into()
    } else {
        format!("-{n}")
    }
}
fn magnitude_order(a: &str, b: &str) -> std::cmp::Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}
fn integer_order(a: &str, b: &str) -> std::cmp::Ordering {
    let na = a.starts_with('-');
    let nb = b.starts_with('-');
    if na != nb {
        return nb.cmp(&na);
    }
    let order = magnitude_order(a.trim_start_matches('-'), b.trim_start_matches('-'));
    if na {
        order.reverse()
    } else {
        order
    }
}
// Base-10 addition/subtraction without narrowing Python integers to machine words.
fn integer_add(a: &str, b: &str) -> String {
    let na = a.starts_with('-');
    let nb = b.starts_with('-');
    let a = a.trim_start_matches('-');
    let b = b.trim_start_matches('-');
    let mut digits = Vec::new();
    let negative;
    if na == nb {
        negative = na;
        let mut a = a.bytes().rev();
        let mut b = b.bytes().rev();
        let mut carry = 0u8;
        loop {
            let x = a.next();
            let y = b.next();
            if x.is_none() && y.is_none() && carry == 0 {
                break;
            }
            let sum = x.map(|d| d - b'0').unwrap_or(0) + y.map(|d| d - b'0').unwrap_or(0) + carry;
            digits.push(b'0' + sum % 10);
            carry = sum / 10;
        }
    } else {
        let (large, small) = if magnitude_order(a, b).is_lt() {
            negative = nb;
            (b, a)
        } else {
            negative = na;
            (a, b)
        };
        let mut small = small.bytes().rev();
        let mut borrow = 0i16;
        for d in large.bytes().rev() {
            let mut diff = i16::from(d - b'0')
                - i16::from(small.next().map(|d| d - b'0').unwrap_or(0))
                - borrow;
            borrow = if diff < 0 {
                diff += 10;
                1
            } else {
                0
            };
            digits.push(b'0' + diff as u8);
        }
        while digits.len() > 1 && digits.last() == Some(&b'0') {
            digits.pop();
        }
    }
    digits.reverse();
    let result = String::from_utf8(digits).expect("decimal digits");
    if negative && result != "0" {
        format!("-{result}")
    } else {
        result
    }
}
fn write_repr(f: &mut std::fmt::Formatter<'_>, v: &Value) -> std::fmt::Result {
    if let Value::FlagCombination(spec, n, name, _) = v {
        return match name {
            Some(key) => write!(f, "<{}.{key}: {n}>", spec.name),
            None => write!(f, "<{}: {n}>", spec.name),
        };
    }
    if let Value::EnumMember(spec, i) = v {
        let (name, num) = spec.members[*i];
        if spec.string {
            write!(f, "<{}.{name}: ", spec.name)?;
            write_repr(f, &Value::text(num.into()))?;
            return f.write_str(">");
        }
        return write!(f, "<{}.{name}: {num}>", spec.name);
    }
    if let Value::Inspect(v) = v {
        match v.as_ref() {
            InspectValue::Kind(i) => {
                return write!(f, "<_ParameterKind.{}: {i}>", PARAMETER_KINDS[*i])
            }
            InspectValue::Parameter(p) => return write!(f, "<Parameter \"{p}\">"),
            InspectValue::Signature(..) => return write!(f, "<Signature {v}>"),
            _ => (),
        }
    }
    if matches!(v, Value::Uuid(_)) {
        return write!(f, "UUID('{v}')");
    }
    if matches!(v, Value::Mapping("mappingproxy", _)) {
        return write!(f, "mappingproxy({v})");
    }
    if let Value::Exception(e) = v {
        write!(f, "{}(", v.type_name())?;
        for (i, arg) in e.args.iter().enumerate() {
            if i != 0 {
                f.write_str(", ")?;
            }
            write_repr(f, arg)?;
        }
        return f.write_str(")");
    }
    if let Value::Delta(us) = v {
        let parts = [
            ("days", us.div_euclid(DAY_US)),
            ("seconds", us.rem_euclid(DAY_US) / 1_000_000),
            ("microseconds", us.rem_euclid(1_000_000)),
        ];
        let fields: Vec<_> = parts
            .iter()
            .filter(|(_, n)| *n != 0)
            .map(|(k, n)| format!("{k}={n}"))
            .collect();
        return write!(
            f,
            "datetime.timedelta({})",
            if fields.is_empty() {
                "0".into()
            } else {
                fields.join(", ")
            }
        );
    }
    if let Value::Str(s) = v {
        let quote = if s.contains('\'') && !s.contains('"') {
            '"'
        } else {
            '\''
        };
        write!(f, "{quote}")?;
        for c in s.chars() {
            match c {
                '\n' => f.write_str("\\n")?,
                '\r' => f.write_str("\\r")?,
                '\t' => f.write_str("\\t")?,
                c if c == quote || c == '\\' => write!(f, "\\{c}")?,
                c if c.is_control() || (c != ' ' && c.is_whitespace()) => {
                    let n = c as u32;
                    if n <= 255 {
                        write!(f, "\\x{n:02x}")?;
                    } else {
                        write!(f, "\\u{n:04x}")?;
                    }
                }
                c => write!(f, "{c}")?,
            }
        }
        write!(f, "{quote}")
    } else {
        write!(f, "{v}")
    }
}
impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Frame(frame) => write!(
                f,
                "<frame at {:p}, file '{}', line {}, code {}>",
                std::rc::Rc::as_ptr(frame),
                frame.code.filename,
                frame.line.get(),
                frame.code.name
            ),
            Self::Contextual(c) => write!(f, "{c}"),
            Self::Coroutine(c) => write!(
                f,
                "<coroutine object {} at {:p}>",
                c.name,
                std::rc::Rc::as_ptr(c)
            ),
            Self::Code(code) => write!(f, "<code object {} in '{}'>", code.name, code.filename),
            Self::TraceFrame(site) => write!(f, "{}:{}", site.filename, site.lineno),
            Self::Traceback(t) => write!(f, "{}:{}", t[0].filename, t[0].lineno),
            Self::File(file) => write!(
                f,
                "<_io.{} name={}>",
                file.kind(),
                file.name.format_field(true)
            ),
            Self::InputStream(binary) => write!(
                f,
                "<{} name='<stdin>'>",
                if *binary {
                    "_io.BufferedReader"
                } else {
                    "_io.TextIOWrapper"
                }
            ),
            Self::StringIO(s) => write!(
                f,
                "<_io.StringIO object at {:p}>",
                std::rc::Rc::as_ptr(&s.0)
            ),
            Self::SqliteConnection(db) => write!(
                f,
                "<sqlite3.Connection object at {:p}>",
                std::rc::Rc::as_ptr(&db.0)
            ),
            Self::Poll(p) => write!(f, "<select.poll object at {:p}>", std::rc::Rc::as_ptr(&p.0)),
            Self::Lock(l) => write!(
                f,
                "<{} _thread.lock object at {:p}>",
                if *l.0.held.lock().unwrap() {
                    "locked"
                } else {
                    "unlocked"
                },
                std::sync::Arc::as_ptr(&l.0)
            ),
            Self::OutputStream(stderr, _) => {
                write!(f, "<{}>", if *stderr { "stderr" } else { "stdout" })
            }
            Self::Object(obj) => write!(f, "<object object at {:p}>", std::rc::Rc::as_ptr(&obj.0)),
            Self::Match(m) => write!(
                f,
                "<re.Match object; span=({}, {}), match={}>",
                m.first,
                m.last,
                m.group().format_field(true)
            ),
            Self::Compiled(p) => {
                let source: String = Self::text(p.source.clone())
                    .format_field(true)
                    .chars()
                    .take(200)
                    .collect();
                let names: Vec<_> = [
                    (2, "re.IGNORECASE"),
                    (8, "re.MULTILINE"),
                    (16, "re.DOTALL"),
                    (64, "re.VERBOSE"),
                    (256, "re.ASCII"),
                ]
                .iter()
                .filter_map(|(bit, name)| (p.flags & bit != 0).then_some(*name))
                .collect();
                write!(f, "re.compile({source}")?;
                if !names.is_empty() {
                    write!(f, ", {}", names.join("|"))?;
                }
                write!(f, ")")
            }
            Self::Pattern(p) => write!(
                f,
                "re.compile({})",
                Self::text(p.source.into()).format_field(true)
            ),
            Self::FlagCombination(_, n, ..) => f.write_str(n),
            Self::EnumType(spec) if spec.flags => write!(f, "<flag '{}'>", spec.name),
            Self::EnumType(spec) => write!(f, "<enum '{}'>", spec.name),
            Self::EnumMember(spec, i) if spec.integer || spec.string => {
                f.write_str(spec.members[*i].1)
            }
            Self::EnumMember(spec, i) => write!(f, "{}.{}", spec.name, spec.members[*i].0),
            Self::Module(name) if TARGET_BUILTINS.contains(name) => {
                write!(f, "<module '{name}' (built-in)>")
            }
            Self::Module(name) => write!(f, "<module '{name}' from '{}'>", module_origin(name)),
            Self::Uuid(n) => write!(
                f,
                "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
                n >> 96,
                (n >> 80) & 0xffff,
                (n >> 64) & 0xffff,
                (n >> 48) & 0xffff,
                n & 0xffffffffffff
            ),
            Self::Inspect(v) => write!(f, "{v}"),
            Self::Set(frozen, items) => {
                let items = items.borrow();
                if items.is_empty() {
                    return f.write_str(if *frozen { "frozenset()" } else { "set()" });
                }
                if *frozen {
                    f.write_str("frozenset(")?;
                }
                f.write_str("{")?;
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?
                    }
                    write_repr(f, v)?;
                }
                f.write_str(if *frozen { "})" } else { "}" })
            }
            Self::DetachedModule(m) => {
                let rows = m.fields.borrow();
                let name = rows
                    .iter()
                    .find(|(k, _)| k.named("__name__"))
                    .and_then(|(_, v)| {
                        if let Self::Str(s) = v {
                            Some(s.as_ref())
                        } else {
                            None
                        }
                    })
                    .unwrap_or("?");
                write!(f, "<module '{name}'>")
            }
            Self::Namespace(items) => {
                f.write_str("namespace(")?;
                let mut separator = "";
                for (key, value) in items.borrow().iter() {
                    if let Self::Str(name) = key {
                        write!(f, "{separator}{name}=")?;
                        write_repr(f, value)?;
                        separator = ", ";
                    }
                }
                f.write_str(")")
            }
            Self::SlotDescriptor(owner, key) => write!(
                f,
                "<member '{key}' of '{}' objects>",
                owner.rsplit('.').next().unwrap()
            ),
            Self::Descriptor(owner, key) => write!(f, "<attribute '{key}' of '{owner}' objects>"),
            Self::Mapping("dict", map) if map.ordered => {
                let rows = map.borrow();
                if rows.is_empty() {
                    return f.write_str("OrderedDict()");
                }
                f.write_str(if HAS_TYPE_PARAMS {
                    "OrderedDict({"
                } else {
                    "OrderedDict(["
                })?;
                for (i, (k, v)) in rows.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    if !HAS_TYPE_PARAMS {
                        f.write_str("(")?;
                    }
                    write_repr(f, k)?;
                    f.write_str(if HAS_TYPE_PARAMS { ": " } else { ", " })?;
                    write_repr(f, v)?;
                    if !HAS_TYPE_PARAMS {
                        f.write_str(")")?;
                    }
                }
                f.write_str(if HAS_TYPE_PARAMS { "})" } else { "])" })
            }
            Self::Mapping(kind, items) if kind.starts_with("dict_") => {
                write!(f, "{kind}([")?;
                for (i, (k, v)) in items.borrow().iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write_repr(f, &Self::map_element(kind, k, v))?;
                }
                f.write_str("])")
            }
            Self::Mapping(kind, items) => {
                let factory = items.default_factory.as_ref().filter(|_| *kind == "dict");
                if let Some(factory) = factory {
                    f.write_str("defaultdict(")?;
                    write_repr(f, &factory.borrow())?;
                    f.write_str(", ")?;
                }
                let items = items.borrow();
                f.write_str("{")?;
                for (i, (k, v)) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write_repr(f, k)?;
                    f.write_str(": ")?;
                    write_repr(f, v)?;
                }
                f.write_str(if factory.is_some() { "})" } else { "}" })
            }
            Self::Deque(q) => q.display(f),
            Self::List(items, _) => {
                f.write_str("[")?;
                for (i, v) in items.borrow().iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write_repr(f, v)?;
                }
                f.write_str("]")
            }
            Self::Record(kind, _) => {
                write!(f, "{kind}(")?;
                for (i, (key, v)) in Self::record_keys(kind)
                    .iter()
                    .zip(self.sequence().unwrap())
                    .enumerate()
                {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{key}=")?;
                    write_repr(f, v)?;
                }
                f.write_str(")")
            }
            Self::Tuple(t) => {
                f.write_str("(")?;
                for (i, v) in t.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write_repr(f, v)?;
                }
                if t.len() == 1 {
                    f.write_str(",")?;
                }
                f.write_str(")")
            }
            Self::BoundAppend(l) => write!(
                f,
                "<built-in method append of list object at {:p}>",
                std::rc::Rc::as_ptr(l)
            ),
            Self::MethodDescriptor(_, name, _) | Self::UserCallable(_, name, _) => {
                write!(f, "<method {name}>")
            }
            Self::Iterator(kind, it) => write!(
                f,
                "<itertools.{kind} object at {:p}>",
                std::rc::Rc::as_ptr(&it.0)
            ),
            Self::BoundContains(receiver) => {
                let Self::Set(_, items) = receiver.as_ref() else {
                    unreachable!()
                };
                write!(
                    f,
                    "<built-in method __contains__ of {} object at {:p}>",
                    receiver.type_name(),
                    std::rc::Rc::as_ptr(items)
                )
            }
            Self::Instance(obj) => {
                let Self::Class(name, ..) = &obj.0 else {
                    unreachable!()
                };
                write!(f, "<{name} object at {:p}>", std::rc::Rc::as_ptr(obj))
            }
            Self::Exception(e) if matches!(e.class, Self::BuiltinType("UnicodeDecodeError")) => {
                display_decode_error(f, &e.args)
            }
            Self::ByteArray(b) => {
                write!(f, "bytearray(")?;
                display_bytes(f, &b.borrow())?;
                write!(f, ")")
            }
            Self::Bytes(b) => display_bytes(f, b),
            Self::Exception(e) => match e.args.as_slice() {
                [] => Ok(()),
                [v] if matches!(e.class, Self::BuiltinType("KeyError")) => write_repr(f, v),
                [v] => write!(f, "{v}"),
                _ => write!(f, "{}", Value::Tuple(e.args.clone())),
            },
            Self::ExceptionTrace(tb) => {
                write!(f, "<traceback object at {:p}>", std::rc::Rc::as_ptr(tb))
            }
            Self::WeakRef(r) => r.display(f),
            Self::Nested(fun) => write!(f, "<function {} at {:p}>", fun.qualname, &**fun),
            Self::Union(members) => {
                for (i, t) in members.iter().enumerate() {
                    if i > 0 {
                        f.write_str(" | ")?;
                    }
                    f.write_str(match t {
                        Self::BuiltinType("NoneType") => "None",
                        Self::BuiltinType(name) => name,
                        Self::Class(name, ..) => name.strip_prefix("__main__.").unwrap_or(name),
                        Self::EnumType(spec) => spec.name,
                        _ => unreachable!(),
                    })?;
                }
                Ok(())
            }
            Self::Cell(c) => write!(
                f,
                "<cell at {:p}: {}>",
                std::rc::Rc::as_ptr(c),
                c.borrow().as_ref().map_or("empty", Self::type_name)
            ),
            Self::BuiltinType(n) => write!(f, "<class '{n}'>"),
            Self::Class(n, _, _) => write!(f, "<class '{n}'>"),
            Self::Zone(z) => f.write_str(&z.label()),
            Self::Calendar(c) => f.write_str(&c.iso(" ")),
            Self::Delta(us) => display_delta(*us, f),
            Self::Float(n) => {
                let text = format!("{n:?}");
                if let Some((m, e)) = text.split_once('e') {
                    let exp: i32 = e.parse().map_err(|_| std::fmt::Error)?;
                    write!(f, "{m}e{exp:+03}")
                } else {
                    f.write_str(&text.to_lowercase())
                }
            }
            Self::Str(s) => f.write_str(s),
            Self::Int(s) => f.write_str(s),
            Self::Bool(true) => f.write_str("True"),
            Self::Bool(false) => f.write_str("False"),
            Self::NotImplemented => f.write_str("NotImplemented"),
            Self::None => f.write_str("None"),
        }
    }
}
fn float_order(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => x.partial_cmp(y),
        (Value::Float(x), y) => {
            let n = y.number()?;
            if !x.is_finite() {
                return x.partial_cmp(&0.0);
            }
            let t = x.trunc();
            let text = if t == 0.0 {
                "0".into()
            } else {
                format!("{t:.0}")
            };
            Some(integer_order(&text, n).then_with(|| x.partial_cmp(&t).unwrap_or(Ordering::Equal)))
        }
        (x, Value::Float(_)) => float_order(b, x).map(|o| o.reverse()),
        _ => None,
    }
}
fn equal(a: &Value, b: &Value) -> bool {
    if let (Value::Contextual(ContextValue::Map(x)), Value::Contextual(ContextValue::Map(y))) =
        (a, b)
    {
        return ContextRc::ptr_eq(x, y)
            || (x.entries.borrow().len() == y.entries.borrow().len()
                && x.entries
                    .borrow()
                    .iter()
                    .all(|(k, v)| y.lookup(k).is_some_and(|w| equal(v, &w))));
    }
    if let (Value::Bytes(x), Value::ByteArray(y)) | (Value::ByteArray(y), Value::Bytes(x)) = (a, b)
    {
        return *x == *y.borrow();
    }
    if let (Value::Deque(x), Value::Deque(y)) = (a, b) {
        return x.same_items(y).unwrap_or(false);
    }
    if let (Value::Union(x), Value::Union(y)) = (a, b) {
        return x.len() == y.len() && x.iter().all(|v| y.iter().any(|other| equal(v, other)));
    }
    if let (Value::Cell(x), Value::Cell(y)) = (a, b) {
        return std::rc::Rc::ptr_eq(x, y)
            || match (&*x.borrow(), &*y.borrow()) {
                (Some(a), Some(b)) => equal(a, b),
                (None, None) => true,
                _ => false,
            };
    }
    if let (Value::Namespace(x), Value::Namespace(y)) = (a, b) {
        return equal(
            &Value::Mapping("dict", x.clone()),
            &Value::Mapping("dict", y.clone()),
        );
    }
    if let (Value::Inspect(x), Value::Inspect(y)) = (a, b) {
        if matches!(
            x.as_ref(),
            InspectValue::Partial(..) | InspectValue::Getter(..)
        ) || matches!(
            y.as_ref(),
            InspectValue::Partial(..) | InspectValue::Getter(..)
        ) {
            return std::rc::Rc::ptr_eq(x, y);
        }
    }
    if let (Value::Match(x), Value::Match(y)) = (a, b) {
        return std::rc::Rc::ptr_eq(x, y);
    }
    if let (Value::Instance(x), Value::Instance(y)) = (a, b) {
        return std::rc::Rc::ptr_eq(x, y);
    }
    if let (Value::Exception(a), Value::Exception(b)) = (a, b) {
        return std::rc::Rc::ptr_eq(a, b);
    }
    if let (Value::Class(_, a, _), Value::Class(_, b, _)) = (a, b) {
        return std::rc::Rc::ptr_eq(a, b);
    }
    if let (Value::UserCallable(f, _, x), Value::UserCallable(g, _, y)) = (a, b) {
        return f == g
            && match (x, y) {
                (Some(x), Some(y)) => x == y,
                (None, None) => true,
                _ => false,
            };
    }
    if let (Value::BoundContains(a), Value::BoundContains(b)) = (a, b) {
        return matches!((a.as_ref(),b.as_ref()),(Value::Set(_,x),Value::Set(_,y)) if std::rc::Rc::ptr_eq(x,y));
    }
    if let (Value::BoundAppend(a), Value::BoundAppend(b)) = (a, b) {
        return std::rc::Rc::ptr_eq(a, b);
    }
    if let (Some(left), Some(right)) = (text_value(a), text_value(b)) {
        return left == right;
    }
    if let Some(ord) = float_order(a, b) {
        return ord.is_eq();
    }
    if let (Value::Set(_, x), Value::Set(_, y)) = (a, b) {
        let x = x.borrow();
        let y = y.borrow();
        return x.len() == y.len() && x.iter().all(|v| y.iter().any(|w| equal(v, w)));
    }
    if matches!(a, Value::Mapping("dict_items" | "dict_keys", _))
        || matches!(b, Value::Mapping("dict_items" | "dict_keys", _))
    {
        if ![a, b].iter().all(|v| {
            matches!(
                v,
                Value::Mapping("dict_keys" | "dict_items", _) | Value::Set(..)
            )
        }) {
            return false;
        }
        let left: Vec<_> = a.clone().iter_values().unwrap().collect();
        let right: Vec<_> = b.clone().iter_values().unwrap().collect();
        return left.len() == right.len() && left.iter().all(|v| right.iter().any(|w| equal(v, w)));
    }
    if let (Value::Mapping(k, x), Value::Mapping(j, y)) = (a, b) {
        if [*k, *j].contains(&"dict_values") {
            return k == j && std::rc::Rc::ptr_eq(x, y);
        }
        if x.ordered && y.ordered && *k == "dict" && *j == "dict" {
            let x = x.borrow();
            let y = y.borrow();
            return x.len() == y.len()
                && x.iter()
                    .zip(y.iter())
                    .all(|((k, v), (l, w))| equal(k, l) && equal(v, w));
        }
        let x = x.borrow();
        let y = y.borrow();
        return x.len() == y.len()
            && x.iter()
                .all(|(k, v)| y.iter().any(|(j, w)| equal(k, j) && equal(v, w)));
    }
    if let (Value::List(x, _), Value::List(y, _)) = (a, b) {
        let x = x.borrow();
        let y = y.borrow();
        return x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| equal(a, b));
    }
    if let (Some(x), Some(y)) = (a.sequence(), b.sequence()) {
        return x.len() == y.len() && x.iter().zip(y).all(|(a, b)| equal(a, b));
    }
    match (a.number(), b.number()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}
fn binary_special(
    state: &State,
    left: &Value,
    right: &Value,
    forward_name: &str,
    reverse_name: &str,
) -> Result<Option<Value>, PyError> {
    if !matches!(left, Value::Instance(_)) && !matches!(right, Value::Instance(_)) {
        return Ok(None);
    }
    let a = left.runtime_type();
    let b = right.runtime_type();
    let reverse = if equal(&a, &b) {
        None
    } else {
        b.class_member(reverse_name)
    };
    let priority = !equal(&a, &b)
        && b.subclass(&a)?
        && reverse.is_some()
        && reverse != a.class_member(reverse_name);
    let mut methods = [
        (left, a.class_member(forward_name), right),
        (right, reverse, left),
    ];
    if priority {
        methods.swap(0, 1);
    }
    for (receiver, member, other) in methods.iter() {
        if let Some(member) = member {
            let result = (*receiver)
                .clone()
                .bind_member(member.clone(), state)?
                .user_call(state, vec![(*other).clone()])?;
            if !matches!(result, Value::NotImplemented) {
                return Ok(Some(result));
            }
        }
    }
    Ok(None)
}

fn add_values(state: &State, left: Value, right: Value) -> Result<Value, PyError> {
    if let Some(value) = binary_special(state, &left, &right, "__add__", "__radd__")? {
        return Ok(value);
    }
    Ok(left.add(right)?)
}

fn operator_call(name: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() {
        return Err(format!("TypeError: {name} takes no keyword arguments").into());
    }
    let arity = if name == "setitem" { 3 } else { 2 };
    if args.pos.len() != arity {
        return Err(format!("TypeError: {name} expects {arity} arguments").into());
    }
    let mut values = args.pos.into_iter();
    let a = values.next().unwrap();
    let b = values.next().unwrap();
    match name {
        "add" => add_values(state, a, b),
        "eq" => rich_compare(state, a, "==", b),
        "ne" => rich_compare(state, a, "!=", b),
        "lt" => rich_compare(state, a, "<", b),
        "le" => rich_compare(state, a, "<=", b),
        "gt" => rich_compare(state, a, ">", b),
        "ge" => rich_compare(state, a, ">=", b),
        "getitem" => a.load_item(b, state),
        "setitem" => {
            a.assign_item(b, values.next().unwrap(), state)?;
            Ok(Value::None)
        }
        "delitem" => {
            a.delete_item(b, state)?;
            Ok(Value::None)
        }
        "contains" => Ok(Value::Bool(contains_value(b, a, true, state)?)),
        _ => Err(format!("RuntimeError: unknown operator {name}").into()),
    }
}

fn rich_compare(state: &State, a: Value, op: &str, b: Value) -> Result<Value, PyError> {
    if matches!(op, "in" | "not in") {
        return Ok(Value::Bool(contains_value(a, b, op == "in", state)?));
    }
    if matches!(op, "<" | "<=" | ">" | ">=" | "==" | "!=") {
        let wrapper = |v: &Value| match v {
            Value::Inspect(key) => match key.as_ref() {
                InspectValue::KeyWrapper(cmp, obj) => Some((cmp.clone(), obj.borrow().clone())),
                _ => None,
            },
            _ => None,
        };
        match (wrapper(&a), wrapper(&b)) {
            (Some((cmp, Some(x))), Some((_, Some(y)))) => {
                let result = cmp.user_call(state, vec![x, y])?;
                return rich_compare(state, result, op, Value::Int("0".into()));
            }
            (Some(_), _) | (_, Some(_)) => {
                return Err("TypeError: other argument must be K instance".into())
            }
            _ => (),
        }
        if let (Value::List(left, _), Value::List(right, _)) = (&a, &b) {
            let mut index = 0;
            loop {
                let pair = left
                    .borrow()
                    .get(index)
                    .cloned()
                    .zip(right.borrow().get(index).cloned());
                let Some((x, y)) = pair else {
                    return Ok(Value::Bool(compare(
                        Value::Int(left.borrow().len().to_string()),
                        op,
                        Value::Int(right.borrow().len().to_string()),
                    )?));
                };
                if !compare(x.clone(), "is", y.clone()).unwrap_or(false)
                    && !rich_compare(state, x.clone(), "==", y.clone())?.truth()
                {
                    return match op {
                        "==" => Ok(Value::Bool(false)),
                        "!=" => Ok(Value::Bool(true)),
                        _ => rich_compare(state, x, op, y),
                    };
                }
                index += 1;
            }
        }
    }
    if !matches!(a, Value::Instance(_)) && !matches!(b, Value::Instance(_)) {
        return Ok(Value::Bool(compare(a, op, b)?));
    }
    let (forward, reflected) = match op {
        "<" => ("__lt__", "__gt__"),
        "<=" => ("__le__", "__ge__"),
        ">" => ("__gt__", "__lt__"),
        ">=" => ("__ge__", "__le__"),
        "==" => ("__eq__", "__eq__"),
        "!=" => ("__ne__", "__ne__"),
        _ => return Ok(Value::Bool(compare(a, op, b)?)),
    };
    let mut candidates = [(&a, forward, &b), (&b, reflected, &a)];
    let first = a.runtime_type();
    let second = b.runtime_type();
    if !equal(&first, &second) && second.subclass(&first)? {
        candidates.swap(0, 1);
    }
    for (receiver, name, other) in &candidates {
        let class = receiver.runtime_type();
        let member = class.class_member(name);
        let invert = member.is_none() && *name == "__ne__";
        if let Some(method) = member.or_else(|| {
            if invert {
                class.class_member("__eq__")
            } else {
                None
            }
        }) {
            let bound = (*receiver).clone().bind_member(method, state)?;
            let value = bound.call_packed(
                state,
                CallArgs {
                    pos: vec![(*other).clone()],
                    keywords: vec![],
                },
            )?;
            if !matches!(value, Value::NotImplemented) {
                return Ok(if invert {
                    Value::Bool(!value.truth())
                } else {
                    value
                });
            }
        }
    }
    Ok(Value::Bool(compare(a, op, b)?))
}
fn compare(a: Value, op: &str, b: Value) -> Result<bool, String> {
    if matches!(op, "in" | "not in") {
        let found = match &b {
            Value::Contextual(ContextValue::Map(c)) => c.lookup(context_variable(&a)?).is_some(),
            Value::Set(_, items) => {
                if !a.hashable() && !matches!(a, Value::Set(false, _)) {
                    return Err("TypeError: unhashable set member".into());
                }
                items.borrow().iter().any(|v| equal(v, &a))
            }
            Value::Mapping("dict_values", items) => {
                items.borrow().iter().any(|(_, v)| equal(v, &a))
            }
            Value::Mapping("dict_items", items) => items
                .borrow()
                .iter()
                .any(|(k, v)| equal(&Value::map_element("dict_items", k, v), &a)),
            Value::Mapping(_, items) => match &a {
                v if !v.hashable() => return Err("TypeError: unhashable key".into()),
                _ => items.borrow().iter().any(|(k, _)| equal(k, &a)),
            },
            Value::Deque(q) => q.items.borrow().iter().any(|v| equal(v, &a)),
            Value::List(items, _) => items.borrow().iter().any(|item| equal(&a, item)),
            Value::Record(_, _) => b.sequence().unwrap().iter().any(|v| equal(&a, v)),
            Value::Tuple(items) => items.iter().any(|item| equal(&a, item)),
            Value::Str(s) => match &a {
                Value::Str(part) => s.contains(part.as_ref()),
                _ => return Err("TypeError: string membership requires a string".into()),
            },
            _ => return Err("TypeError: object is not iterable".into()),
        };
        return Ok(found == (op == "in"));
    }
    if op == "==" || op == "!=" {
        if let (Value::Deque(x), Value::Deque(y)) = (&a, &b) {
            return Ok(x.same_items(y)? == (op == "=="));
        }
        return Ok(equal(&a, &b) == (op == "=="));
    }
    if op == "is" || op == "is not" {
        use std::rc::Rc;
        let same = match (&a, &b) {
            (Value::Contextual(x), Value::Contextual(y)) => x == y,
            (Value::Coroutine(x), Value::Coroutine(y)) => Rc::ptr_eq(x, y),
            (Value::Object(x), Value::Object(y)) => x == y,
            (Value::Instance(x), Value::Instance(y)) => Rc::ptr_eq(x, y),
            (Value::Exception(x), Value::Exception(y)) => Rc::ptr_eq(x, y),
            (Value::Class(_, x, _), Value::Class(_, y, _)) => Rc::ptr_eq(x, y),
            (Value::ByteArray(x), Value::ByteArray(y)) => Rc::ptr_eq(x, y),
            (Value::Deque(x), Value::Deque(y)) => Rc::ptr_eq(x, y),
            (Value::List(x, _), Value::List(y, _)) => Rc::ptr_eq(x, y),
            (Value::Set(_, x), Value::Set(_, y)) => Rc::ptr_eq(x, y),
            (Value::Mapping("dict", x), Value::Mapping("dict", y)) => {
                Rc::ptr_eq(&x.entries, &y.entries)
            }
            (Value::Inspect(x), Value::Inspect(y))
                if matches!(
                    x.as_ref(),
                    InspectValue::Partial(..)
                        | InspectValue::KeyWrapper(..)
                        | InspectValue::Getter(..)
                        | InspectValue::GenericAlias { .. }
                ) || matches!(
                    y.as_ref(),
                    InspectValue::Partial(..)
                        | InspectValue::KeyWrapper(..)
                        | InspectValue::Getter(..)
                        | InspectValue::GenericAlias { .. }
                ) =>
            {
                Rc::ptr_eq(x, y)
            }
            (Value::DetachedModule(x), Value::DetachedModule(y)) => Rc::ptr_eq(x, y),
            (Value::Namespace(x), Value::Namespace(y)) => Rc::ptr_eq(x, y),
            (Value::ExceptionTrace(x), Value::ExceptionTrace(y)) => Rc::ptr_eq(x, y),
            (Value::Nested(x), Value::Nested(y)) => Rc::ptr_eq(x, y),
            (Value::WeakRef(x), Value::WeakRef(y)) => Rc::ptr_eq(x, y),
            (Value::MethodDescriptor(x, n, _), Value::MethodDescriptor(y, m, _)) => {
                x == y && n == m
            }
            (Value::Union(x), Value::Union(y)) => Rc::ptr_eq(x, y),
            (Value::Cell(x), Value::Cell(y)) => Rc::ptr_eq(x, y),
            (Value::Compiled(x), Value::Compiled(y)) => Rc::ptr_eq(x, y),
            (Value::Frame(x), Value::Frame(y)) => Rc::ptr_eq(x, y),
            (Value::Code(x), Value::Code(y)) => x == y,
            (Value::Match(x), Value::Match(y)) => Rc::ptr_eq(x, y),
            (Value::Iterator(_, x), Value::Iterator(_, y)) => x == y,
            (Value::StringIO(x), Value::StringIO(y)) => x == y,
            (Value::SqliteConnection(x), Value::SqliteConnection(y)) => x == y,
            (Value::Poll(x), Value::Poll(y)) => x == y,
            (Value::File(x), Value::File(y)) => x == y,
            (Value::Lock(x), Value::Lock(y)) => x == y,
            (Value::OutputStream(x, b), Value::OutputStream(y, c)) => x == y && b == c,
            (Value::InputStream(x), Value::InputStream(y)) | (Value::Bool(x), Value::Bool(y)) => {
                x == y
            }
            (Value::Str(a), Value::Str(b)) => Rc::ptr_eq(a, b),
            (Value::NotImplemented, Value::NotImplemented) | (Value::None, Value::None) => true,
            (Value::BuiltinType(x), Value::BuiltinType(y)) => x == y,
            (Value::Module(x), Value::Module(y)) => x == y,
            (Value::FlagCombination(x, a, _, left), Value::FlagCombination(y, b, _, right)) => {
                x == y
                    && a == b
                    && match (left, right) {
                        (Some(l), Some(r)) => Rc::ptr_eq(l, r),
                        (None, None) => true,
                        _ => false,
                    }
            }
            (Value::EnumMember(x, i), Value::EnumMember(y, j)) => x == y && i == j,
            (Value::EnumType(x), Value::EnumType(y)) => x == y,
            (Value::UserCallable(x, _, None), Value::UserCallable(y, _, None)) => x == y,
            (Value::UserCallable(_, _, Some(_)), Value::UserCallable(_, _, None))
            | (Value::UserCallable(_, _, None), Value::UserCallable(_, _, Some(_))) => false,
            (a, b) if std::mem::discriminant(a) != std::mem::discriminant(b) => false,
            _ => return Err("UnsupportedOperation: identity for this value representation".into()),
        };
        return Ok(same == (op == "is"));
    }
    if (matches!(a,Value::Float(x) if x.is_nan())
        && (b.number().is_some() || matches!(b, Value::Float(_))))
        || (matches!(b,Value::Float(x) if x.is_nan())
            && (a.number().is_some() || matches!(a, Value::Float(_))))
    {
        return Ok(false);
    }
    let order = if let (Some(a), Some(b)) = (text_value(&a), text_value(&b)) {
        a.cmp(b)
    } else if let Some(o) = float_order(&a, &b) {
        o
    } else {
        match (a.number(), b.number()) {
            (Some(a), Some(b)) => integer_order(a, b),
            _ => match (&a, &b) {
                (a, b) if a.sequence().is_some() && b.sequence().is_some() => {
                    let (a, b) = (a.sequence().unwrap(), b.sequence().unwrap());
                    for (x, y) in a.iter().zip(b) {
                        if !equal(x, y) {
                            return compare(x.clone(), op, y.clone());
                        }
                    }
                    a.len().cmp(&b.len())
                }
                (Value::Delta(a), Value::Delta(b)) => a.cmp(b),
                (Value::Bytes(a), Value::Bytes(b)) => a.cmp(b),
                _ => return Err("TypeError: values are not orderable".into()),
            },
        }
    };
    Ok(match op {
        "<" => order.is_lt(),
        "<=" => order.is_le(),
        ">" => order.is_gt(),
        ">=" => order.is_ge(),
        _ => unreachable!(),
    })
}
struct CallableAttrs {
    special: std::collections::BTreeMap<String, Value>,
    dictionary: Value,
}
impl Default for CallableAttrs {
    fn default() -> Self {
        Self {
            special: Default::default(),
            dictionary: Value::dictionary(Vec::new()),
        }
    }
}
#[derive(Default)]
struct State(std::rc::Rc<StateData>);
impl std::ops::Deref for State {
    type Target = StateData;
    fn deref(&self) -> &StateData {
        &self.0
    }
}
#[derive(Default)]
struct StateData {
    subclasses: std::cell::RefCell<Vec<WeakClass>>,
    hooks: ExecutionHooks,
    code_paths: std::cell::RefCell<
        std::collections::BTreeMap<(&'static str, &'static str), std::rc::Rc<str>>,
    >,
    current_context: std::cell::RefCell<ContextRc<NativeContext>>,
    coroutine_marker: std::cell::OnceCell<Value>,
    process_env: std::cell::OnceCell<Value>,
    fork_hooks: ForkHooks,
    thread_stack_size: std::cell::Cell<usize>,
    exit_funcs: std::cell::RefCell<Vec<(Value, CallArgs)>>,
    handled: std::cell::RefCell<Vec<PyError>>,
    gc: std::cell::RefCell<InstanceCollector>,
    pending_weak_callbacks: std::cell::Cell<bool>,
    weak_callbacks: std::cell::RefCell<Vec<(Value, Value)>>,
    audit_hooks: std::cell::RefCell<Vec<Value>>,
    modules: std::cell::OnceCell<Value>,
    namespaces: std::cell::RefCell<std::collections::BTreeMap<&'static str, Value>>,
    codecs: std::cell::RefCell<CodecRegistry>,
    values: std::cell::RefCell<std::collections::BTreeMap<String, Value>>,
    caches: std::cell::RefCell<std::collections::BTreeMap<&'static str, CacheHandle>>,
    callables: std::cell::RefCell<std::collections::BTreeMap<&'static str, CallableAttrs>>,
    initialized: std::cell::RefCell<std::collections::BTreeSet<String>>,
}
impl State {
    fn code_filename(&self, code: SourceCode) -> Value {
        match self.code_paths.borrow().get(&(code.filename, code.slot)) {
            Some(path) => Value::Str(path.clone()),
            None => Value::text(code.filename.into()),
        }
    }
    fn warnoptions(&self) -> Result<Value, String> {
        if let Some(options) = self.get("@sys.warnoptions") {
            return Ok(options);
        }
        let mut flags = Vec::new();
        if std::env::var_os("PYTHONDEVMODE").is_some_and(|v| !v.is_empty()) {
            flags.push(Value::text("default".into()));
        }
        if let Some(raw) = std::env::var_os("PYTHONWARNINGS") {
            let raw = raw
                .to_str()
                .ok_or("UnsupportedOperation: non-Unicode warning option")?;
            for option in raw.split(',').filter(|s| !s.is_empty()) {
                if !flags.iter().any(|v| v.named(option)) {
                    flags.push(Value::text(option.into()));
                }
            }
        }
        let options = Value::list(flags);
        self.insert("@sys.warnoptions".into(), options.clone());
        Ok(options)
    }
    fn argv(&self) -> Result<Value, String> {
        if let Some(args) = self.get("@sys.argv") {
            return Ok(args);
        }
        let args = std::env::args_os()
            .map(|s| {
                s.into_string()
                    .map(Value::text)
                    .map_err(|_| "UnsupportedOperation: non-Unicode process argument")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let value = Value::list(args);
        self.insert("@sys.argv".into(), value.clone());
        Ok(value)
    }

    fn frame_globals(&self, module: &'static str) -> Value {
        if let Some(dict) = self.namespaces.borrow().get(module) {
            return dict.clone();
        }
        let mut fields = vec![("__name__".into(), Value::text(module.into()))];
        if !TARGET_BUILTINS.contains(&module) {
            fields.push(("__file__".into(), Value::text(module_origin(module).into())));
        } else {
            fields.push(("__package__".into(), Value::text(String::new())));
        }
        for &key in frame_exports(module) {
            if let Ok(value) = module_field(module, key, self) {
                fields.push((key.into(), value));
            }
        }
        let dict = Value::dictionary(fields);
        self.namespaces.borrow_mut().insert(module, dict.clone());
        dict
    }
    fn exposed_slot(&self, name: &str) -> Option<(std::rc::Rc<MapHandle>, &'static str)> {
        if !EXEC_FRAMES || self.namespaces.borrow().is_empty() {
            return None;
        }
        let (module, key) = frame_slot(name)?;
        let namespaces = self.namespaces.borrow();
        let Value::Mapping(_, entries) = namespaces.get(module)? else {
            return None;
        };
        Some((entries.clone(), key))
    }
    fn new() -> Self {
        Self::default()
    }
    fn get(&self, name: &str) -> Option<Value> {
        if let Some((rows, key)) = self.exposed_slot(name) {
            return rows
                .borrow()
                .iter()
                .find(|(k, _)| k.named(key))
                .map(|(_, v)| v.clone());
        }
        self.values.borrow().get(name).cloned()
    }
    fn insert(&self, name: String, value: Value) {
        // Start the namespace with the first assignment so globals() iterates
        // module data in Python execution order.
        if EXEC_FRAMES {
            if let Some((module, _)) = frame_slot(&name) {
                self.frame_globals(module);
            }
        }
        if let Some((rows, key)) = self.exposed_slot(&name) {
            Value::map_put(&mut rows.borrow_mut(), Value::text(key.into()), value);
            return;
        }
        self.values.borrow_mut().insert(name, value);
    }
    fn remove(&self, name: &str) -> Option<Value> {
        if let Some((rows, key)) = self.exposed_slot(name) {
            let mut rows = rows.borrow_mut();
            let i = rows.iter().position(|(k, _)| k.named(key))?;
            return Some(rows.remove(i).1);
        }
        self.values.borrow_mut().remove(name)
    }
    fn audit_event(&self, event: &str, args: Vec<Value>) -> Result<(), PyError> {
        let args = Value::Tuple(args);
        let mut i = 0;
        loop {
            let Some(hook) = self.audit_hooks.borrow().get(i).cloned() else {
                return Ok(());
            };
            let busy = self.hooks.busy.get();
            let tracing = HOOKS
                && !busy
                && (self.hooks.trace.borrow().is_some() || self.hooks.profile.borrow().is_some());
            if tracing {
                let enabled = hook
                    .clone()
                    .load_attr("__cantrace__", self)
                    .is_ok_and(|v| v.truth());
                self.hooks.busy.set(!enabled);
            }
            let result = hook.user_call(self, vec![Value::text(event.into()), args.clone()]);
            self.hooks.busy.set(busy);
            result?;
            i += 1;
        }
    }
    fn audit_call(&self, slot: &str, args: CallArgs) -> Result<Value, PyError> {
        if !args.keywords.is_empty() {
            return Err("TypeError: audit functions take positional arguments".into());
        }
        let mut values = args.pos.into_iter();
        if slot == "@sys.addaudithook" {
            if values.len() != 1 {
                return Err("TypeError: addaudithook takes exactly one argument".into());
            }
            match self.audit_event("sys.addaudithook", vec![]) {
                Ok(()) => self.audit_hooks.borrow_mut().push(values.next().unwrap()),
                Err(e) if e.matches_kind("Exception") => (),
                Err(e) => return Err(e),
            }
        } else {
            let event = values
                .next()
                .ok_or("TypeError: audit() missing 1 required positional argument: 'event'")?;
            if !self.audit_hooks.borrow().is_empty() {
                let Value::Str(name) = event else {
                    return Err(format!(
                        "TypeError: expected str for argument 'event', not {}",
                        event.type_name()
                    )
                    .into());
                };
                self.audit_event(name.split('\0').next().unwrap(), values.collect())?;
            }
        }
        Ok(Value::None)
    }
    fn module_registry(&self) -> Value {
        self.modules
            .get_or_init(|| {
                Value::dictionary(
                    ["sys", "builtins", "__main__"]
                        .iter()
                        .copied()
                        .map(|n| (n.into(), Value::Module(n)))
                        .collect(),
                )
            })
            .clone()
    }
    fn bind_os_path(&self) -> Result<(), PyError> {
        if TRACK_MODULES {
            let Value::Mapping(_, entries) = self.module_registry() else {
                unreachable!()
            };
            let mut entries = entries.borrow_mut();
            match entries
                .iter()
                .find(|(k, _)| k.named("os.path"))
                .map(|(_, v)| v)
            {
                None => entries.push((Value::text("os.path".into()), Value::Module("posixpath"))),
                Some(Value::Module("posixpath")) => (),
                Some(_) => {
                    return Err(
                        "UnsupportedOperation: os.path has been replaced in sys.modules".into(),
                    )
                }
            }
        }
        Ok(())
    }
    fn begin_module(&self, name: &'static str) -> Result<bool, PyError> {
        let fresh = !self.initialized.borrow().contains(name);
        if TRACK_MODULES {
            let Value::Mapping(_, map) = self.module_registry() else {
                unreachable!()
            };
            let mut entries = map.borrow_mut();
            match entries
                .iter()
                .find(|(key, _)| key.named(name))
                .map(|(_, v)| v)
            {
                Some(Value::Module(actual)) if *actual == name => (),
                Some(Value::None) => {
                    return Err(format!(
                        "ModuleNotFoundError: import of {name} halted; None in sys.modules"
                    )
                    .into())
                }
                Some(_) => {
                    return Err(
                        "UnsupportedOperation: static import replaced in sys.modules".into(),
                    )
                }
                None if fresh => {
                    entries.push((Value::text(name.into()), Value::Module(name)));
                    for &(alias, target) in BOOTSTRAP_ALIASES {
                        if target == name && !entries.iter().any(|(k, _)| k.named(alias)) {
                            entries.push((Value::text(alias.into()), Value::Module(name)));
                        }
                    }
                }
                None => return Err(
                    "UnsupportedOperation: reloading a deleted module requires a fresh namespace"
                        .into(),
                ),
            }
        }
        if fresh {
            self.initialized.borrow_mut().insert(name.into());
        }
        Ok(fresh)
    }
    fn failed_module(&self, name: &str) {
        self.initialized.borrow_mut().remove(name);
        if let Some(Value::Mapping(_, map)) = self.modules.get() {
            map.borrow_mut().retain(|(k, v)| {
                !k.named(name)
                    && !BOOTSTRAP_ALIASES.iter().any(|(a, t)| {
                        *t == name && k.named(a) && matches!(v, Value::Module(m) if *m == name)
                    })
            });
        }
        self.namespaces.borrow_mut().remove(name);
        self.caches
            .borrow_mut()
            .retain(|slot, _| !callable_info(slot).is_some_and(|(module, _, _)| module == name));
        self.callables
            .borrow_mut()
            .retain(|slot, _| !callable_info(slot).is_some_and(|(module, _, _)| module == name));
        let encoded = name.bytes().map(|b| format!("{b:02x}")).collect::<String>();
        let prefix = format!("__pyr_{encoded}_");
        self.values.borrow_mut().retain(|key, _| {
            !(key.starts_with(&prefix)
                || key
                    .strip_prefix("@class:")
                    .and_then(|key| key.rsplit_once('.'))
                    .is_some_and(|(module, _)| module == name))
        });
    }
}

fn native_range(args: Vec<Value>) -> Result<impl Iterator<Item = Value>, String> {
    let values: Vec<&str> = args
        .iter()
        .map(|v| v.number().ok_or("TypeError: range requires integers"))
        .collect::<Result<_, _>>()?;
    let (start, stop, step) = match values.as_slice() {
        [stop] => ("0", *stop, "1"),
        [start, stop] => (*start, *stop, "1"),
        [start, stop, step] => (*start, *stop, *step),
        _ => unreachable!(),
    };
    if step == "0" {
        return Err("ValueError: range() arg 3 must not be zero".into());
    }
    let (mut current, stop, step) = (start.to_owned(), stop.to_owned(), step.to_owned());
    Ok(std::iter::from_fn(move || {
        let order = integer_order(&current, &stop);
        if (step.starts_with('-') && order.is_gt()) || (!step.starts_with('-') && order.is_lt()) {
            let next = integer_add(&current, &step);
            Some(Value::Int(std::mem::replace(&mut current, next)))
        } else {
            None
        }
    }))
}
impl Value {
    fn integer_method(&self, name: &str, state: &State) -> Result<Option<Self>, PyError> {
        if let Some(method) = self.runtime_type().class_member(name) {
            let result = self
                .clone()
                .bind_member(method, state)?
                .user_call(state, vec![])?;
            let n = result
                .number()
                .ok_or_else(|| format!("TypeError: {name} returned a non-integer"))?;
            return Ok(Some(Self::Int(n.into())));
        }
        Ok(None)
    }
    fn decimal_int(self, state: &State) -> Result<Self, PyError> {
        if let Some(n) = self.number() {
            return Ok(Self::Int(n.into()));
        }
        let text = match self {
            Self::Float(f) if f.is_nan() => {
                return Err("ValueError: cannot convert float NaN to integer".into())
            }
            Self::Float(f) if !f.is_finite() => {
                return Err("OverflowError: cannot convert float infinity to integer".into())
            }
            Self::Float(f) => {
                return Ok(Self::Int(if f.abs() < 1.0 {
                    "0".into()
                } else {
                    format!("{:.0}", f.trunc())
                }))
            }
            Self::Str(s) => s.to_string(),
            Self::Bytes(_) | Self::ByteArray(_) => {
                let bytes = match self {
                    Self::Bytes(b) => b,
                    Self::ByteArray(b) => b.borrow().clone(),
                    _ => unreachable!(),
                };
                if !bytes.is_ascii() || bytes.iter().any(|b| (0x1c..=0x1f).contains(b)) {
                    return Err("ValueError: invalid literal for int".into());
                }
                String::from_utf8(bytes).unwrap()
            }
            value => {
                for method in ["__int__", "__index__"] {
                    if let Some(n) = value.integer_method(method, state)? {
                        return Ok(n);
                    }
                }
                return Err(format!("TypeError: int cannot convert {}", value.type_name()).into());
            }
        };
        let text = text.trim_matches(py_space);
        let normalized;
        let text = if !text.is_ascii() {
            if DECIMAL_ZEROES.is_empty() {
                return Err("UnsupportedOperation: non-ASCII integer digits".into());
            }
            normalized = text
                .chars()
                .map(|c| {
                    target_digit(c)
                        .and_then(|d| char::from_digit(d, 10))
                        .unwrap_or(c)
                })
                .collect::<String>();
            &normalized
        } else {
            text
        };
        let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
        if digits.is_empty()
            || digits.starts_with('_')
            || digits.ends_with('_')
            || digits.contains("__")
            || !digits.bytes().all(|b| b.is_ascii_digit() || b == b'_')
        {
            return Err("ValueError: invalid literal for int".into());
        }
        let clean = digits.replace('_', "");
        let n = clean.trim_start_matches('0');
        Ok(Self::Int(if n.is_empty() {
            "0".into()
        } else if text.starts_with('-') {
            format!("-{n}")
        } else {
            n.into()
        }))
    }
    fn byte_value(&self) -> Result<u8, String> {
        self.number()
            .ok_or("TypeError: expected an integer")?
            .parse()
            .map_err(|_| "ValueError: byte must be in range(0, 256)".into())
    }
    fn store_item(self, index: Self, value: Self) -> Result<(), String> {
        if let Self::ByteArray(b) = self {
            let mut data = b.borrow_mut();
            let i = index.offset(data.len())?;
            let item = usize::try_from(i)
                .ok()
                .and_then(|i| data.get_mut(i))
                .ok_or("IndexError: bytearray index out of range")?;
            *item = value.byte_value()?;
            return Ok(());
        }
        if let Self::Mapping("dict", items) = self {
            if !index.hashable() {
                return Err("TypeError: unhashable key".into());
            }
            if !index.key_supported() {
                return Err("UnsupportedOperation: dictionary key type".into());
            }
            if let (Some(owner), Self::UserCallable(slot, name, Some(Receiver::Strong(receiver)))) =
                (&items.owner, &value)
            {
                if matches!(receiver.as_ref(),Self::Instance(obj) if std::rc::Rc::ptr_eq(obj,owner))
                {
                    let method = Self::UserCallable(
                        slot,
                        name,
                        Some(Receiver::InNamespace(std::rc::Rc::downgrade(owner))),
                    );
                    Self::map_put(&mut items.borrow_mut(), index, method);
                    return Ok(());
                }
            }
            if !(items.owner.is_some() && matches!(value, Self::Instance(_)))
                && value.contains_map(&items)
            {
                return Err("UnsupportedOperation: cyclic dictionary".into());
            }
            Self::map_put(&mut items.borrow_mut(), index, value);
            return Ok(());
        }
        let Self::List(items, _) = self else {
            return Err("UnsupportedOperation: item assignment requires list".into());
        };
        let offset = index.offset(items.borrow().len())?;
        if value.contains_list(&items) {
            return Err("UnsupportedOperation: cyclic list".into());
        }
        let mut target = items.borrow_mut();
        let slot = usize::try_from(offset)
            .ok()
            .and_then(|i| target.get_mut(i))
            .ok_or("IndexError: list assignment index out of range")?;
        *slot = value;
        Ok(())
    }
}

impl Value {
    fn data_class(
        name: &str,
        fields: Vec<(&str, Value)>,
        parent: Value,
        state: &State,
    ) -> Result<Self, String> {
        let (module, short) = name.rsplit_once('.').unwrap_or(("__main__", name));
        let mut members = vec![(Self::text("__module__".into()), Self::text(module.into()))];
        for (key, value) in fields {
            let value = match value {
                Self::UserCallable(slot, name, None)
                    if !matches!(
                        slot,
                        "@select.poll"
                            | "@select.select"
                            | "@math.ceil"
                            | "@str.maketrans"
                            | "@sys.intern"
                    ) =>
                {
                    Self::MethodDescriptor(slot, name, "function")
                }
                other => other,
            };
            Self::map_put(&mut members, Self::text(key.into()), value)
        }
        let inherited = |key: &str| match &parent {
            Self::Tuple(bases) => bases.iter().any(|base| base.class_member(key).is_some()),
            base => base.class_member(key).is_some(),
        };
        let slots = members
            .iter()
            .find(|(k, _)| k.named("__slots__"))
            .map(|(_, v)| v.clone());
        let mut special = std::collections::BTreeSet::new();
        if let Some(slots) = &slots {
            let fields = match slots {
                Self::Str(_) => vec![slots.clone()],
                _ => slots
                    .clone()
                    .checked_iter()?
                    .collect::<Result<Vec<_>, _>>()?,
            };
            for field in fields {
                let Self::Str(field) = field else {
                    return Err("TypeError: __slots__ items must be strings".into());
                };
                let mut chars = field.chars();
                if !chars.next().is_some_and(|c| c == '_' || c.is_alphabetic())
                    || !chars.all(|c| c == '_' || c.is_alphanumeric())
                {
                    return Err("TypeError: __slots__ must be identifiers".into());
                }
                if matches!(field.as_ref(), "__dict__" | "__weakref__") {
                    if inherited(&field) || !special.insert(field.to_string()) {
                        return Err(format!("TypeError: {field} slot disallowed"));
                    }
                    continue;
                }
                let owner = short.trim_start_matches('_');
                let key = if field.starts_with("__") && !field.ends_with("__") && !owner.is_empty()
                {
                    format!("_{owner}{field}")
                } else {
                    field.to_string()
                };
                if members.iter().any(|(k, _)| k.named(&key)) {
                    return Err(format!("ValueError: {key} conflicts with class variable"));
                }
                members.push((
                    Self::text(key.clone()),
                    Self::SlotDescriptor(name.into(), key),
                ));
            }
        }
        for key in ["__dict__", "__weakref__"] {
            if inherited(key)
                || (slots.is_some() && !special.contains(key))
                || (key == "__dict__" && matches!(parent, Self::BuiltinType("Exception")))
            {
                continue;
            }
            members.push((
                Self::text(key.into()),
                Self::Descriptor(short.into(), key.into()),
            ));
        }
        if !members.iter().any(|(k, _)| k.named("__doc__")) {
            members.push((Self::text("__doc__".into()), Self::None))
        }
        let multiple = matches!(parent, Self::Tuple(_));
        let class = Self::Class(
            name.into(),
            std::rc::Rc::new(std::cell::RefCell::new(members)),
            std::rc::Rc::new(parent),
        );
        if multiple {
            class.class_order()?;
        }
        if TRACK_SUBCLASSES {
            if let Self::Class(name, fields, bases) = &class {
                let mut registry = state.subclasses.borrow_mut();
                if registry.len() == registry.capacity() {
                    registry.retain(|c| c.bases.strong_count() != 0);
                }
                registry.push(WeakClass {
                    name: name.clone(),
                    fields: std::rc::Rc::downgrade(fields),
                    bases: std::rc::Rc::downgrade(bases),
                });
            }
        }
        Ok(class)
    }
    fn set_class_field(&self, key: &str, v: Self) -> Result<(), String> {
        if !matches!(
            v,
            Self::Object(_)
                | Self::Str(_)
                | Self::Int(_)
                | Self::Float(_)
                | Self::Bool(_)
                | Self::None
                | Self::Zone(_)
                | Self::Calendar(_)
                | Self::Delta(_)
        ) && !v.is_partialmethod()
        {
            return Err("UnsupportedOperation: class assignment requires an immutable scalar or calendar value".into());
        }
        let Self::Class(_, fields, _) = self else {
            return Err("TypeError: expected class".into());
        };
        Self::map_put(&mut fields.borrow_mut(), Self::text(key.into()), v);
        Ok(())
    }
}

fn contains_value(
    item: Value,
    container: Value,
    want_in: bool,
    state: &State,
) -> Result<bool, PyError> {
    if matches!(container, Value::Instance(_))
        && container
            .runtime_type()
            .class_member("__contains__")
            .is_some()
    {
        return Ok(container
            .item_method("__contains__", state, vec![item])?
            .truth()
            == want_in);
    }
    if matches!(container, Value::Iterator(..))
        || matches!(container, Value::Instance(_))
            && container.runtime_type().class_member("__iter__").is_some()
    {
        for entry in container.python_iter(state)? {
            let value = entry?;
            if compare(value.clone(), "is", item.clone())?
                || rich_compare(state, value, "==", item.clone())?.truth()
            {
                return Ok(want_in);
            }
        }
        return Ok(!want_in);
    }
    Ok(compare(
        item,
        if want_in { "in" } else { "not in" },
        container,
    )?)
}
fn read_binary_file(path: Value) -> Result<Value, String> {
    let Value::Str(path) = path else {
        return Err("UnsupportedOperation: binary read requires a string path".into());
    };
    std::fs::read(path.as_ref())
        .map(Value::Bytes)
        .map_err(file_error)
}

fn sort_list(
    receiver: Value,
    key: &Value,
    reverse: &Value,
    state: &State,
) -> Result<Value, PyError> {
    let Value::List(items, _) = receiver else {
        return Err("TypeError: list.sort needs a list".into());
    };
    let descending = reverse
        .number()
        .ok_or("TypeError: reverse must be an integer")?
        != "0";
    let values = std::mem::take(&mut *items.borrow_mut());
    // Callbacks see an empty list while CPython owns the entries for sorting.
    let sorted = (|| -> Result<Vec<Value>, PyError> {
        let mut keys = Vec::with_capacity(values.len());
        for value in &values {
            keys.push(if matches!(key, Value::None) {
                value.clone()
            } else {
                key.clone().user_call(state, vec![value.clone()])?
            });
        }
        let mut order: Vec<_> = (0..values.len()).collect();
        let mut next = order.clone();
        let mut width = 1;
        while width < order.len() {
            for start in (0..order.len()).step_by(2 * width) {
                let mid = (start + width).min(order.len());
                let end = (mid + width).min(order.len());
                let (mut left, mut right) = (start, mid);
                for out in &mut next[start..end] {
                    let take_right = if left == mid {
                        true
                    } else if right == end {
                        false
                    } else {
                        let (a, b) = if descending {
                            (order[left], order[right])
                        } else {
                            (order[right], order[left])
                        };
                        rich_compare(state, keys[a].clone(), "<", keys[b].clone())?.truth()
                    };
                    if take_right {
                        *out = order[right];
                        right += 1;
                    } else {
                        *out = order[left];
                        left += 1;
                    }
                }
            }
            std::mem::swap(&mut order, &mut next);
            width *= 2;
        }
        Ok(order
            .into_iter()
            .map(|index| values[index].clone())
            .collect())
    })();
    let changed = items.borrow().capacity() != 0;
    match sorted {
        Ok(sorted) => *items.borrow_mut() = sorted,
        Err(error) => {
            *items.borrow_mut() = values;
            return Err(error);
        }
    }
    if changed {
        return Err("ValueError: list modified during sort".into());
    }
    Ok(Value::None)
}

// Evaluate keys once. Rust's stable sort retains the input order of equal
// priorities in both directions, as required by Python's list.sort().
fn repeat_slice<T: Clone>(items: &[T], count: usize) -> Result<Vec<T>, String> {
    let size = items
        .len()
        .checked_mul(count)
        .ok_or("OverflowError: repeated sequence is too long")?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(size)
        .map_err(|_| "MemoryError: cannot allocate repeated sequence")?;
    if size != 0 {
        for _ in 0..count {
            result.extend_from_slice(items);
        }
    }
    Ok(result)
}

fn sort_by_index(
    obj: Value,
    key: Value,
    field: Option<&str>,
    reverse: Value,
    state: &State,
) -> Result<Value, PyError> {
    let Value::List(items, _) = obj else {
        return Err("TypeError: indexed sort requires a list".into());
    };
    let reverse = reverse
        .number()
        .ok_or("TypeError: reverse must be an integer")?
        != "0";
    let mut pairs = Vec::new();
    let values = items.borrow().clone();
    for item in values {
        let mut order_key = item.clone().load_item(key.clone(), state)?;
        if let Some(field) = field {
            order_key = order_key.load_attr(field, state)?;
        }
        pairs.push((order_key, item));
    }
    let mut failure = None;
    pairs.sort_by(|(a, _), (b, _)| {
        let (a, b) = if reverse { (b, a) } else { (a, b) };
        let order = || -> Result<std::cmp::Ordering, String> {
            if compare(a.clone(), "<", b.clone())? {
                Ok(std::cmp::Ordering::Less)
            } else if compare(b.clone(), "<", a.clone())? {
                Ok(std::cmp::Ordering::Greater)
            } else {
                Ok(std::cmp::Ordering::Equal)
            }
        };
        order().unwrap_or_else(|e| {
            failure = Some(e);
            std::cmp::Ordering::Equal
        })
    });
    if let Some(e) = failure {
        return Err(e.into());
    }
    *items.borrow_mut() = pairs.into_iter().map(|(_, v)| v).collect();
    Ok(Value::None)
}
fn to_python_float(v: Value) -> Result<Value, String> {
    let raw = match &v {
        Value::Str(s) => s.as_ref(),
        Value::Bytes(b) if b.is_ascii() => std::str::from_utf8(b).unwrap(),
        Value::Bytes(_) => return Err("ValueError: non-ASCII byte in float literal".into()),
        _ => return Ok(Value::Float(v.as_float()?)),
    };
    let mut digits = String::new();
    let mut previous_digit = false;
    let mut after_underscore = false;
    for c in raw
        .trim_matches(|c: char| matches!(c, ' ' | '\t'..='\r') || !c.is_ascii() && py_space(c))
        .chars()
    {
        if c == '_' {
            if !previous_digit {
                return Err("ValueError: invalid float separator".into());
            }
            after_underscore = true;
            previous_digit = false;
            continue;
        }
        if let Some(d) = target_digit(c) {
            digits.push(char::from(b'0' + d as u8));
            previous_digit = true;
            after_underscore = false;
        } else {
            if after_underscore {
                return Err("ValueError: invalid float separator".into());
            }
            digits.push(c);
            previous_digit = false;
        }
    }
    if after_underscore {
        return Err("ValueError: invalid float separator".into());
    }
    digits
        .parse::<f64>()
        .map(Value::Float)
        .map_err(|_| "ValueError: invalid float literal".into())
}
