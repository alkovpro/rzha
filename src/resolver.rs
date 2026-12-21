use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    process::Command,
};

#[derive(Deserialize)]
pub struct OpcodeMetadata {
    pub source: String,
    pub exports: Vec<String>,
    pub effects: BTreeMap<i32, [i32; 3]>,
    pub names: BTreeMap<i32, String>,
    pub have_argument: i32,
}

pub type ClockInfo = (String, String, bool, bool, f64, Option<i32>);

type ImplementationFields = Vec<(String, Option<String>)>;

#[derive(Default, Deserialize)]
pub struct SignalInfo {
    pub exports: Vec<String>,
    pub constants: BTreeMap<String, i64>,
    pub valid: Vec<i64>,
}

#[derive(Deserialize)]
struct PythonInfo {
    type_flags: BTreeMap<String, u64>,
    type_members: BTreeMap<String, Vec<String>>,
    implementation: Option<ImplementationFields>,
    filesystem_codec: (String, String),
    module_suffixes: Vec<String>,
    magic_number: [u8; 4],
    io_buffer_size: i64,
    io_encodings: (String, String),
    platform: String,
    sys_literals: BTreeMap<String, String>,
    pycache_prefix: Option<String>,
    byteorder: String,
    maxsize: i64,
    signal: SignalInfo,
    errno_constants: BTreeMap<String, i64>,
    errno_codes: Vec<(i64, String)>,
    fcntl_constants: BTreeMap<String, i32>,
    code_flags: BTreeMap<String, u32>,
    thread_native_id: bool,
    recursion_limit: usize,
    unwrap_stops_at_class: bool,
    flag_composite_aliases: bool,
    socket_exports: Vec<(String, serde_json::Value)>,
    select_exports: BTreeMap<String, Option<i64>>,
    posix_exports: BTreeMap<String, Option<i64>>,
    locale_exports: BTreeMap<String, Option<i64>>,
    abc_exports: BTreeSet<String>,
    codec_exports: BTreeSet<String>,
    roots: Vec<PathBuf>,
    builtin: BTreeSet<String>,
    frozen: BTreeSet<String>,
    suffixes: Vec<String>,
    version: (u32, u32, u32, String, u32),
}

#[derive(Deserialize, Serialize)]
pub struct NormalizationTables {
    pub canonical: Vec<(u32, String)>,
    pub compatibility: Vec<(u32, String)>,
    pub combining: Vec<(u32, u8)>,
    pub pairs: Vec<((u32, u32), u32)>,
}

#[derive(Deserialize, Serialize)]
pub struct RegexUnicode {
    pub folds: Vec<Vec<u32>>,
    pub word: Vec<(u32, u32)>,
    pub digit: Vec<(u32, u32)>,
    pub space: Vec<(u32, u32)>,
}

#[derive(Deserialize)]
pub struct SslMetadata {
    pub has_rand_pseudo_bytes: bool,
    pub constants: BTreeMap<String, serde_json::Value>,
    pub contexts: Vec<(i32, u64, u64, i32, i32)>,
}

pub struct Resolver {
    pub sys_flags: Vec<(String, String)>,
    pub type_flags: BTreeMap<String, u64>,
    pub type_members: BTreeMap<String, Vec<String>>,
    pub implementation: Option<ImplementationFields>,
    pub module_suffixes: Vec<String>,
    pub magic_number: Option<[u8; 4]>,
    pub io_buffer_size: Option<i64>,
    pub io_encodings: Option<(String, String)>,
    pub filesystem_codec: Option<(String, String)>,
    pub platform: Option<String>,
    pub sys_literals: BTreeMap<String, String>,
    pub pycache_prefix: Option<String>,
    pub byteorder: Option<String>,
    pub maxsize: Option<i64>,
    pub signal: SignalInfo,
    pub errno_constants: BTreeMap<String, i64>,
    pub errno_codes: Vec<(i64, String)>,
    pub fcntl_constants: BTreeMap<String, i32>,
    pub code_flags: BTreeMap<String, u32>,
    pub thread_native_id: bool,
    pub recursion_limit: usize,
    pub unwrap_stops_at_class: bool,
    pub flag_composite_aliases: bool,
    pub socket_exports: Vec<(String, serde_json::Value)>,
    pub select_exports: BTreeMap<String, Option<i64>>,
    pub posix_exports: BTreeMap<String, Option<i64>>,
    pub locale_exports: BTreeMap<String, Option<i64>>,
    pub abc_exports: BTreeSet<String>,
    pub codec_exports: BTreeSet<String>,
    python: Option<String>,
    pub roots: Vec<PathBuf>,
    builtin: BTreeSet<String>,
    frozen: BTreeSet<String>,
    pub version: Option<(u32, u32, u32, String, u32)>,
    pub stdlib: Option<PathBuf>,
    pub(crate) suffixes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Source,
    NativeExtension,
    Builtin,
    Frozen,
    Namespace,
    Missing,
}

#[derive(Clone, Debug, Serialize)]
pub struct Resolution {
    pub name: String,
    pub kind: Kind,
    pub path: Option<PathBuf>,
    pub packages: Vec<PathBuf>,
}

impl Resolver {
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self {
            sys_flags: Vec::new(),
            type_flags: Default::default(),
            type_members: Default::default(),
            filesystem_codec: None,
            implementation: None,
            module_suffixes: Vec::new(),
            magic_number: None,
            io_buffer_size: None,
            io_encodings: None,
            signal: Default::default(),
            errno_constants: Default::default(),
            errno_codes: Default::default(),
            fcntl_constants: Default::default(),
            code_flags: Default::default(),
            thread_native_id: false,
            recursion_limit: 1000,
            unwrap_stops_at_class: false,
            flag_composite_aliases: false,
            socket_exports: Default::default(),
            select_exports: Default::default(),
            posix_exports: Default::default(),
            locale_exports: Default::default(),
            abc_exports: BTreeSet::new(),
            codec_exports: Default::default(),
            python: None,
            roots,
            builtin: BTreeSet::new(),
            frozen: BTreeSet::new(),
            version: None,
            platform: None,
            sys_literals: Default::default(),
            pycache_prefix: None,
            byteorder: None,
            maxsize: None,
            stdlib: None,
            suffixes: vec![".so".into(), ".pyd".into()],
        }
    }

    // CPython builds differ in whether a managed-dict instance exposes its
    // object allocation to _tracemalloc. Probe only when that API is linked.
    pub fn traces_plain_instances(&self) -> Result<bool, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("allocation tracing needs target metadata")?;
        let source = "import _tracemalloc as t\nclass Plain: pass\nt.start()\nobj = Plain()\nprint(int(t._get_object_traceback(obj) is not None))";
        let output = Command::new(python)
            .args(["-I", "-S", "-c", source])
            .output()
            .map_err(|e| e.to_string())?;
        match (output.status.success(), output.stdout.as_slice()) {
            (true, b"1\n") => Ok(true),
            (true, b"0\n") => Ok(false),
            _ => Err("could not determine target allocation traceback behavior".into()),
        }
    }
    pub fn strict_excess_padding(&self) -> Result<bool, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("base64 decoding needs target metadata")?;
        let probe="import binascii\ntry: binascii.a2b_base64(b'AAAA=',strict_mode=True)\nexcept binascii.Error: print(1)\nelse: print(0)";
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        match (output.status.success(), output.stdout.as_slice()) {
            (true, b"1\n") => Ok(true),
            (true, b"0\n") => Ok(false),
            _ => Err("target binascii strict_mode is unavailable".into()),
        }
    }
    pub fn mmap_constants(&self) -> Result<BTreeMap<String, i64>, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("mmap constants require target metadata")?;
        let probe = "import mmap,json; print(json.dumps({k:v for k,v in vars(mmap).items() if k.isupper() and type(v) is int}))";
        let result = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err("could not read target mmap constants".into());
        }
        serde_json::from_slice(&result.stdout).map_err(|e| e.to_string())
    }
    pub fn multiprocessing_metadata(&self) -> Result<(BTreeMap<String, i64>, Option<i64>), String> {
        let python = self
            .python
            .as_ref()
            .ok_or("multiprocessing flags require target metadata")?;
        let output = Command::new(python)
            .args([
                "-I",
                "-S",
                "-c",
                "import _multiprocessing as m, json; print(json.dumps([m.flags, getattr(getattr(m, 'SemLock', None), 'SEM_VALUE_MAX', None)]))",
            ])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("could not read target multiprocessing flags".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }
    pub fn tokenizer_metadata(&self) -> Result<String, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("tokenizer requires target metadata")?;
        let out = Command::new(python)
            .args(["-I", "-S", "-c", include_str!("tokenizer_metadata.py")])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err("could not read target tokenizer tables".into());
        }
        String::from_utf8(out.stdout).map_err(|e| e.to_string())
    }
    pub fn token_exports(&self) -> Result<Vec<String>, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("token exports require target metadata")?;
        let output = Command::new(python)
            .args([
                "-I",
                "-S",
                "-c",
                "import json,token; print(json.dumps(token.__all__))",
            ])
            .output()
            .map_err(|err| err.to_string())?;
        if !output.status.success() {
            return Err("could not read target token exports".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|err| err.to_string())
    }
    pub fn opcode_metadata(&self) -> Result<OpcodeMetadata, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("opcode metadata requires a target interpreter")?;
        let out = Command::new(python)
            .args(["-I", "-S", "-c", include_str!("opcode_metadata.py")])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err("could not read target opcode metadata".into());
        }
        serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
    }
    pub fn hash_exports(&self) -> Result<(Vec<String>, Vec<String>), String> {
        let python = self
            .python
            .as_ref()
            .ok_or("hash export discovery requires a target interpreter")?;
        let probe = "import _hashlib as h, json; print(json.dumps([sorted(k for k in dir(h) if (k.startswith('openssl_') or k in ('pbkdf2_hmac','scrypt','hmac_new','hmac_digest')) and callable(getattr(h,k))), sorted(h.openssl_md_meth_names)]))";
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("could not read target hash exports".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }
    pub fn frozen_code_metadata(&self) -> Result<BTreeMap<String, (String, usize, u32)>, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("frozen metadata needs a target interpreter")?;
        let probe = r#"
import _imp, json
def describe(name):
    code = _imp.get_frozen_object(name)
    return code.co_filename, code.co_firstlineno, code.co_flags
print(json.dumps({n: describe(n) for n in _imp._frozen_module_names() if _imp.is_frozen(n)}))
"#;
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("could not read target frozen module descriptors".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }

    pub fn builtin_subclasses(&self) -> Result<BTreeMap<String, Vec<String>>, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("type metadata requires a target interpreter")?;
        let probe = r#"
pending = [object]
rows = {}
while pending:
    parent = pending.pop()
    if parent.__name__ in rows:
        continue
    children = [c for c in type.__subclasses__(parent) if c.__module__ == "builtins"]
    rows[parent.__name__] = [c.__name__ for c in children]
    pending.extend(children)
import json
print(json.dumps(rows))
"#;
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("could not read target builtin subclasses".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }

    pub fn import_metadata(&self) -> Result<String, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("import metadata requires a target interpreter")?;
        let probe = r#"
import _imp, errno, sys
print('_errno_doc =', repr(errno.__doc__))
print('_errno_constants =', repr({k:v for k,v in vars(errno).items() if type(v) is int}))
print('_errno_codes =', repr(errno.errorcode))
print('_builtins =', repr({n: _imp.is_builtin(n) for n in sys.builtin_module_names}))
names = _imp._frozen_module_names()
print('_frozen =', repr(tuple(names)))
print('_available =', repr(tuple(n for n in names if _imp.is_frozen(n))))
if hasattr(_imp, 'find_frozen'):
 print('_frozen_info =', repr({n: _imp.find_frozen(n) for n in names if _imp.is_frozen(n)}))
print('_suffixes =', repr(tuple(_imp.extension_suffixes())))
print('check_hash_based_pycs =', repr(_imp.check_hash_based_pycs))
"#;
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("could not read target import metadata".into());
        }
        String::from_utf8(output.stdout).map_err(|e| e.to_string())
    }
    pub fn lzma_exports(&self) -> Result<BTreeMap<String, Option<i64>>, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("LZMA constants require target metadata")?;
        let probe="import _lzma,json; print(json.dumps({k:v if type(v) is int else None for k,v in vars(_lzma).items() if not k.startswith('_')}))";
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("could not read LZMA exports from target interpreter".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }
    pub fn ssl_metadata(&self) -> Result<SslMetadata, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("SSL constants require target metadata")?;
        let probe = r#"
import _ssl, json
constants = {k: v for k,v in vars(_ssl).items()
                  if not k.startswith('__') and (type(v) in (bool,int,str) or
                  type(v) is tuple and all(type(n) is int for n in v))}
contexts = []
if _ssl.OPENSSL_VERSION_INFO[0] == 3:
    for protocol in sorted({v for k,v in constants.items() if k.startswith("PROTOCOL_")}):
        try:
            c = _ssl._SSLContext(protocol)
        except ValueError:
            continue
        contexts.append((protocol,c.options,c.verify_flags,c.minimum_version,c.maximum_version))
print(json.dumps(dict(constants=constants, contexts=contexts, has_rand_pseudo_bytes=hasattr(_ssl,"RAND_pseudo_bytes"))))
"#;
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("could not read SSL constants from the target interpreter".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|err| err.to_string())
    }
    pub fn clock_info(&self) -> Result<Vec<ClockInfo>, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("clock information requires target metadata")?;
        let probe = r#"
import json,time
rows=[]
for name in ("time", "monotonic","perf_counter","process_time","thread_time"):
    try: info=time.get_clock_info(name)
    except ValueError: continue
    implementation=info.implementation
    clock=None
    if implementation.startswith("clock_gettime("):
        clock=getattr(time,implementation[14:-1],None)
    rows.append((name,implementation,info.monotonic,info.adjustable,info.resolution,clock))
print(json.dumps(rows))
"#;
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("target clock information discovery failed".into());
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }
    pub fn future_converts_stop_iteration(&self) -> Result<bool, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("Future requires target metadata")?;
        let probe = r#"
from _asyncio import Future
class Loop:
    def get_debug(self): return False
f = Future(loop=Loop())
try:
    f.set_exception(StopIteration)
except TypeError:
    print(0)
else:
    print(int(isinstance(f.exception(), RuntimeError)))
"#;
        let output = Command::new(python)
            .args(["-I", "-S", "-c", probe])
            .output()
            .map_err(|e| e.to_string())?;
        match (output.status.success(), output.stdout.as_slice()) {
            (true, b"1\n") => Ok(true),
            (true, b"0\n") => Ok(false),
            _ => Err("could not determine target Future exception behavior".into()),
        }
    }
    pub fn normalization_tables(&self) -> Result<NormalizationTables, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("normalization requires a target interpreter")?;
        let out = Command::new(python)
            .args(["-I", "-S", "-c", include_str!("normalization_tables.py")])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "could not read normalization tables: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
    }
    pub fn regex_unicode(&self) -> Result<RegexUnicode, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("regex requires target Unicode metadata")?;
        let script = r#"
import _sre, json, sys
try:
    from re._casefix import _EXTRA_CASES
except ImportError:
    from sre_compile import _EXTRA_CASES
from itertools import groupby
def ranges(test):
    return [(group[0],group[-1]) for yes,items in groupby(range(sys.maxunicode+1),lambda n:test(chr(n))) if yes for group in [list(items)]]
groups={}
for n in range(sys.maxunicode+1):
    if _sre.unicode_iscased(n):
        lo=_sre.unicode_tolower(n)
        key=min((lo,)+_EXTRA_CASES.get(lo, ()))
        groups.setdefault(key,[]).append(n)
print(json.dumps(dict(folds=[g for g in groups.values() if len(g)>1],word=ranges(lambda c:c.isalnum() or c=='_'),digit=ranges(str.isdecimal),space=ranges(str.isspace))))
"#;
        let out = std::process::Command::new(python)
            .args(["-I", "-S", "-c", script])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "regex target metadata: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
    }
    pub fn decimal_zeroes(&self) -> Result<Vec<u32>, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("Unicode digit matching requires target metadata")?;
        let result=Command::new(python).args(["-I","-S","-c",
            "import json,sys; print(json.dumps([n for n in range(sys.maxunicode+1) if chr(n).isdecimal() and int(chr(n))==0]))"
        ]).output().map_err(|e|e.to_string())?;
        if !result.status.success() {
            return Err("could not read target Unicode decimal ranges".into());
        }
        serde_json::from_slice(&result.stdout).map_err(|e| e.to_string())
    }
    pub fn standard_codec_names(&self) -> Result<Vec<String>, String> {
        let python = self
            .python
            .as_ref()
            .ok_or("codec lookup requires target metadata")?;
        let script = r#"
import codecs, encodings.aliases, json, pathlib
candidates = set(encodings.aliases.aliases)
candidates.update(p.stem for p in pathlib.Path(encodings.__file__).parent.glob("*.py"))
names = set()
for name in candidates:
    try:
        codecs.lookup(name)
    except (LookupError, ImportError):
        continue
    names.add(encodings.normalize_encoding(name).lower())
print(json.dumps(sorted(names)))
"#;
        let output = Command::new(python)
            .args(["-I", "-S", "-c", script])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(format!(
                "could not discover target codecs: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }
    // Query compiler-host Python metadata only. Never import the application or
    // its dependencies. Python is a build/research tool, not an emitted runtime.
    pub fn signal_source(&self, path: &std::path::Path) -> Result<(String, Vec<String>), String> {
        let python = self
            .python
            .as_ref()
            .ok_or("signal requires target metadata")?;
        let result = Command::new(python)
            .args(["-I", "-S", "-c", include_str!("signal_adapter.py")])
            .arg(path)
            .output()
            .map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err(format!(
                "unsupported target signal module: {}",
                String::from_utf8_lossy(&result.stderr)
            ));
        }
        serde_json::from_slice(&result.stdout).map_err(|e| e.to_string())
    }
    // The metadata process uses -I, which changes several sys.flags fields.
    // Read the ordinary target launch separately without importing local modules.
    fn startup_flags(python: &str) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
        let script = "import sys\nfor k,d in vars(type(sys.flags)).items():\n if type(d).__name__=='member_descriptor': print(k,repr(getattr(sys.flags,k)))";
        let output = Command::new(python).args(["-c", script]).output()?;
        if !output.status.success() {
            return Err("target sys.flags discovery failed".into());
        }
        let mut flags = Vec::new();
        for line in std::str::from_utf8(&output.stdout)?.lines() {
            let (key, value) = line.split_once(' ').ok_or("invalid target flag")?;
            if !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                || !(matches!(value, "True" | "False" | "None") || value.parse::<i64>().is_ok())
            {
                return Err("unexpected target sys.flags field".into());
            }
            flags.push((key.into(), value.into()));
        }
        Ok(flags)
    }
    pub fn discover(&mut self, python: &str) -> Result<(), Box<dyn std::error::Error>> {
        let script = "try:\n import _socket\nexcept ImportError:\n _socket=None\ntry:\n import select\nexcept ImportError:\n select = None\ntry:\n import fcntl\nexcept ImportError:\n fcntl=None\nimport sys,sysconfig,json,importlib.machinery,importlib.util,os,_imp; s=sysconfig.get_path('stdlib'); sig=__import__('_signal'); impl=vars(sys.implementation); fields=[(k,None if v is sys.version_info else ascii(v)) for k,v in impl.items()] if all(type(v) in (str,int,bool,type(None)) or v is sys.version_info for v in impl.values()) else None; flags={t.__name__: t.__flags__ for t in vars(__import__('builtins')).values() if isinstance(t,type) and hasattr(t,'__flags__')}; flags.update({k:t.__flags__ for k,t in [('@class',type('Probe',(),{})),('@exception',type('ProbeError',(Exception,),{}))] if hasattr(t,'__flags__')}); print(json.dumps({'type_flags':flags,'type_members':{n:sorted(vars(t)) for n,t in vars(__import__('builtins')).items() if isinstance(t,type)},'implementation':fields,'module_suffixes':importlib.machinery.all_suffixes(),'magic_number':list(importlib.util.MAGIC_NUMBER),'io_buffer_size':__import__('_io').DEFAULT_BUFFER_SIZE,'io_encodings':[getattr(__import__('_io'),'text_encoding',lambda _: 'locale')(None),__import__('locale').getpreferredencoding(False)],'filesystem_codec':[sys.getfilesystemencoding(),sys.getfilesystemencodeerrors()],'signal':{'exports':getattr(sig,'__all__',[k for k in vars(sig) if not k.startswith('_')]),'constants':{k:v for k,v in vars(sig).items() if type(v) is int},'valid':sorted(sig.valid_signals()) if hasattr(sig,'valid_signals') else []},'errno_constants':{k:v for k,v in vars(__import__('errno')).items() if type(v) is int},'errno_codes':list(__import__('errno').errorcode.items()),'code_flags':{k:v for k,v in vars(__import__('inspect')).items() if k.startswith('CO_') and type(v) is int},'fcntl_constants':{k:getattr(fcntl,k) for k in ('F_GETFD','F_SETFD','F_GETFL','F_SETFL','F_GETPIPE_SZ','F_SETPIPE_SZ','F_DUPFD','F_DUPFD_CLOEXEC','FD_CLOEXEC') if hasattr(fcntl,k)},'thread_native_id':hasattr(__import__('_thread'),'get_native_id'),'recursion_limit':sys.getrecursionlimit(),'unwrap_stops_at_class':isinstance(__import__('inspect').unwrap(type('Probe',(),{'__wrapped__':0})),type),'flag_composite_aliases':__import__('enum').IntFlag('Probe',{'A':1,'PAIR':6})(7).name=='A|PAIR','socket_exports':[(k,v if type(v) in (int,bool) else None) for k,v in vars(_socket).items() if not k.startswith('_')] if _socket else [],'select_exports':{k:(v if type(v) is int else None) for k,v in vars(select).items() if not k.startswith('_')} if select else {},'posix_exports':{k:(v if type(v) is int and -2**63 <= v < 2**63 else None) for k,v in vars(__import__('posix')).items()} if 'posix' in sys.builtin_module_names else {},'locale_exports':{k:(v if type(v) is int else None) for k,v in vars(__import__('_locale')).items()} if '_locale' in sys.builtin_module_names else {},'codec_exports':[k for k in dir(__import__('_codecs')) if not k.startswith('_')], 'abc_exports':dir(__import__('_abc')) if '_abc' in sys.builtin_module_names else [],'maxsize':sys.maxsize,'byteorder':sys.byteorder,'platform':sys.platform,'sys_literals':{k:ascii(getattr(sys,k)) for k in ('version','_stdlib_dir','_git','_mercurial','_framework','prefix','base_prefix','exec_prefix','base_exec_prefix','_home','abiflags','platlibdir','_vpath','winver') if hasattr(sys,k)},'pycache_prefix':sys.pycache_prefix,'version':list(sys.version_info),'roots':[s,os.path.join(s,'lib-dynload'),sysconfig.get_path('platstdlib'),sysconfig.get_path('purelib'),sysconfig.get_path('platlib')],'builtin':sys.builtin_module_names,'frozen':_imp._frozen_module_names(),'suffixes':importlib.machinery.EXTENSION_SUFFIXES}))";
        let result = Command::new(python).args(["-I", "-c", script]).output()?;
        if !result.status.success() {
            return Err(format!(
                "Python metadata discovery failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )
            .into());
        }
        let info: PythonInfo = serde_json::from_slice(&result.stdout)?;
        self.sys_flags = Self::startup_flags(python)?;
        self.type_flags = info.type_flags;
        self.type_members = info.type_members;
        self.implementation = info.implementation;
        self.module_suffixes = info.module_suffixes;
        self.module_suffixes
            .sort_by_key(|suffix| std::cmp::Reverse(suffix.len()));
        self.magic_number = Some(info.magic_number);
        self.io_buffer_size = Some(info.io_buffer_size);
        self.io_encodings = Some(info.io_encodings);
        self.filesystem_codec = Some(info.filesystem_codec);
        self.signal = info.signal;
        self.errno_constants = info.errno_constants;
        self.errno_codes = info.errno_codes;
        self.fcntl_constants = info.fcntl_constants;
        self.code_flags = info.code_flags;
        self.thread_native_id = info.thread_native_id;
        self.recursion_limit = info.recursion_limit;
        self.unwrap_stops_at_class = info.unwrap_stops_at_class;
        self.flag_composite_aliases = info.flag_composite_aliases;
        self.socket_exports = info.socket_exports;
        self.select_exports = info.select_exports;
        self.posix_exports = info.posix_exports;
        self.locale_exports = info.locale_exports;
        self.abc_exports = info.abc_exports;
        self.codec_exports = info.codec_exports;
        self.python = Some(python.into());
        self.version = Some(info.version);
        self.platform = Some(info.platform);
        self.sys_literals = info.sys_literals;
        self.pycache_prefix = info.pycache_prefix;
        self.byteorder = Some(info.byteorder);
        self.maxsize = Some(info.maxsize);
        self.stdlib = info.roots.first().and_then(|p| p.canonicalize().ok());
        for root in info.roots {
            if let Ok(root) = std::fs::canonicalize(root) {
                if !self.roots.contains(&root) {
                    self.roots.push(root);
                }
            }
        }
        self.builtin = info.builtin;
        self.frozen = info.frozen;
        self.suffixes = info.suffixes;
        Ok(())
    }

    pub fn stdlib_extension(&self, name: &str) -> bool {
        let resolution = self.resolve(name);
        resolution.kind == Kind::Builtin
            || (resolution.kind == Kind::NativeExtension
                && self
                    .stdlib
                    .as_ref()
                    .zip(resolution.path.as_ref())
                    .is_some_and(|(root, path)| {
                        path.parent() == Some(root.join("lib-dynload").as_path())
                    }))
    }

    pub fn builtin_module_names(&self) -> &BTreeSet<String> {
        &self.builtin
    }

    pub fn resolve(&self, name: &str) -> Resolution {
        let mut result = self.resolve_source(name);
        if result.kind == Kind::Missing && self.frozen.contains(name) {
            result.kind = Kind::Frozen;
        }
        result
    }

    fn resolve_source(&self, name: &str) -> Resolution {
        let mut result = Resolution {
            name: name.into(),
            kind: Kind::Missing,
            path: None,
            packages: vec![],
        };
        if self.builtin.contains(name) {
            result.kind = Kind::Builtin;
            return result;
        }
        let parts: Vec<_> = name.split('.').collect();
        let mut locations = self.roots.clone();
        for (index, part) in parts.iter().enumerate() {
            if part.is_empty() {
                return result;
            }
            let last = index + 1 == parts.len();
            let mut namespaces = Vec::new();
            let mut found = None;
            for root in &locations {
                let directory = root.join(part);
                // FileFinder checks regular packages before same-name modules,
                // and native extensions before Python source.
                for suffix in &self.suffixes {
                    let candidate = directory.join(format!("__init__{suffix}"));
                    if candidate.is_file() {
                        found = Some((Kind::NativeExtension, candidate, true));
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
                let init = directory.join("__init__.py");
                if init.is_file() {
                    found = Some((Kind::Source, init, true));
                    break;
                }
                for suffix in &self.suffixes {
                    let candidate = root.join(format!("{part}{suffix}"));
                    if candidate.is_file() {
                        found = Some((Kind::NativeExtension, candidate, false));
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
                let source = root.join(format!("{part}.py"));
                if source.is_file() {
                    found = Some((Kind::Source, source, false));
                    break;
                }
                if directory.is_dir() {
                    namespaces.push(directory);
                }
            }
            match found {
                Some((kind, path, package)) => {
                    if last {
                        result.kind = kind;
                        result.path = Some(path);
                        return result;
                    }
                    if !package || kind != Kind::Source {
                        return result;
                    }
                    locations = vec![path.parent().unwrap().to_path_buf()];
                    result.packages.push(path);
                }
                None if !namespaces.is_empty() => {
                    locations = namespaces;
                    if last {
                        result.kind = Kind::Namespace;
                        return result;
                    }
                }
                None => return result,
            }
        }
        result
    }
}

pub fn absolute_from(package: &str, level: u32, module: Option<&str>) -> Result<String, String> {
    if level == 0 {
        return module
            .map(str::to_owned)
            .ok_or("missing absolute module".into());
    }
    let mut parts: Vec<_> = package.split('.').filter(|p| !p.is_empty()).collect();
    if level as usize > parts.len() {
        return Err("relative import beyond known package root".into());
    }
    parts.truncate(parts.len() + 1 - level as usize);
    if let Some(module) = module {
        parts.push(module);
    }
    Ok(parts.join("."))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_levels() {
        assert_eq!(absolute_from("a.b", 1, Some("c")).unwrap(), "a.b.c");
        assert_eq!(absolute_from("a.b", 2, None).unwrap(), "a");
        assert!(absolute_from("a", 2, Some("c")).is_err());
        assert!(absolute_from("", 1, None).is_err());
    }
}
