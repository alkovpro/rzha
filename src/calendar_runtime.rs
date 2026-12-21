// Native immutable calendar values. Fixed offsets are stored in microseconds.
#[derive(Clone)]
struct Zone {
    offset: i128,
    name: Option<String>,
}
impl PartialEq for Zone {
    fn eq(&self, other: &Self) -> bool {
        self.offset == other.offset
    }
}
fn offset_text(us: i128, colon: bool) -> String {
    let mag = us.abs();
    let sep = if colon { ":" } else { "" };
    let mut s = format!(
        "{}{:02}{sep}{:02}",
        if us < 0 { "-" } else { "+" },
        mag / 3_600_000_000,
        mag / 60_000_000 % 60
    );
    if mag % 60_000_000 != 0 {
        s.push_str(&format!("{sep}{:02}", mag / 1_000_000 % 60));
        if mag % 1_000_000 != 0 {
            s.push_str(&format!(".{:06}", mag % 1_000_000));
        }
    }
    s
}
impl Zone {
    fn label(&self) -> String {
        self.name.clone().unwrap_or_else(|| {
            if self.offset == 0 {
                "UTC".into()
            } else {
                format!("UTC{}", offset_text(self.offset, true))
            }
        })
    }
    fn method(&self, name: &str, args: &[Value]) -> Result<Value, String> {
        if !matches!(name, "utcoffset" | "tzname" | "dst") {
            return Err(format!("UnsupportedOperation: timezone.{name}"));
        }
        if !matches!(args, [Value::None])
            && !matches!(args,[Value::Calendar(c)] if c.kind=="datetime")
        {
            return Err("TypeError: expected datetime or None".into());
        }
        Ok(match name {
            "utcoffset" => Value::Delta(self.offset),
            "tzname" => Value::text(self.label()),
            _ => Value::None,
        })
    }
}
#[derive(Clone)]
struct Calendar {
    kind: &'static str,
    y: i64,
    m: i64,
    d: i64,
    h: i64,
    min: i64,
    s: i64,
    us: i64,
    fold: i64,
    zone: Option<Zone>,
}
impl PartialEq for Calendar {
    fn eq(&self, other: &Self) -> bool {
        if self.kind != other.kind || self.zone.is_some() != other.zone.is_some() {
            return false;
        }
        let instant = |c: &Calendar| {
            i128::from(c.ordinal()) * DAY_US + c.clock_us()
                - c.zone.as_ref().map_or(0, |z| z.offset)
        };
        instant(self) == instant(other)
    }
}
fn leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}
fn year_start(y: i64) -> i64 {
    let p = y - 1;
    365 * p + p.div_euclid(4) - p.div_euclid(100) + p.div_euclid(400) + 1
}
fn month_days(y: i64, m: i64) -> i64 {
    match m {
        2 => 28 + i64::from(leap(y)),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
fn vint(x: i64) -> Value {
    Value::Int(x.to_string())
}
fn calendar_int(v: &Value) -> Result<i64, String> {
    v.number()
        .ok_or("TypeError: integer required")?
        .parse()
        .map_err(|_| "OverflowError: calendar integer out of range".into())
}
fn bind_calendar<'a>(
    args: &'a [(&str, Value)],
    fields: &[&str],
    pos: usize,
) -> Result<Vec<Option<&'a Value>>, String> {
    let mut result = vec![None; fields.len()];
    for (idx, (key, value)) in args.iter().enumerate() {
        let field = if key.is_empty() {
            if idx >= pos {
                return Err("TypeError: too many positional arguments".into());
            }
            idx
        } else {
            fields
                .iter()
                .position(|f| f == key)
                .ok_or("TypeError: unexpected keyword")?
        };
        if result[field].replace(value).is_some() {
            return Err("TypeError: argument supplied twice".into());
        }
    }
    Ok(result)
}
impl Calendar {
    fn ordinal(&self) -> i64 {
        year_start(self.y) + (1..self.m).map(|m| month_days(self.y, m)).sum::<i64>() + self.d - 1
    }
    fn clock_us(&self) -> i128 {
        i128::from(((self.h * 60 + self.min) * 60 + self.s) * 1_000_000 + self.us)
    }
    fn tuple(&self) -> Value {
        let ord = self.ordinal();
        let values = [
            self.y,
            self.m,
            self.d,
            self.h,
            self.min,
            self.s,
            (ord - 1) % 7,
            ord - year_start(self.y) + 1,
            -1,
        ];
        Value::Record(
            "time.struct_time",
            values.iter().copied().map(vint).collect(),
        )
    }
    fn field(&self, key: &str) -> Option<Value> {
        let numeric = match key {
            "year" if self.kind != "time" => self.y,
            "month" if self.kind != "time" => self.m,
            "day" if self.kind != "time" => self.d,
            "hour" if self.kind != "date" => self.h,
            "minute" if self.kind != "date" => self.min,
            "second" if self.kind != "date" => self.s,
            "microsecond" if self.kind != "date" => self.us,
            "fold" if self.kind != "date" => self.fold,
            "tzinfo" if self.kind != "date" => {
                return Some(self.zone.clone().map_or(Value::None, Value::Zone))
            }
            _ => return None,
        };
        Some(vint(numeric))
    }
    fn iso(&self, sep: &str) -> String {
        let mut result = String::new();
        if self.kind != "time" {
            result = format!("{:04}-{:02}-{:02}", self.y, self.m, self.d);
        }
        if self.kind != "date" {
            if self.kind == "datetime" {
                result.push_str(sep);
            }
            result.push_str(&format!("{:02}:{:02}:{:02}", self.h, self.min, self.s));
            if self.us != 0 {
                result.push_str(&format!(".{:06}", self.us));
            }
            if let Some(z) = &self.zone {
                result.push_str(&offset_text(z.offset, true));
            }
        }
        result
    }
    fn has_method(&self, name: &str) -> bool {
        match name {
            "isoformat" => true,
            "utcoffset" | "tzname" | "dst" => self.kind != "date",
            "weekday" | "isoweekday" | "toordinal" | "timetuple" => self.kind != "time",
            "utctimetuple" | "date" | "time" | "timetz" | "timestamp" => self.kind == "datetime",
            _ => false,
        }
    }
    fn method(&self, name: &str, args: &[Value]) -> Result<Value, String> {
        if !self.has_method(name) {
            return Err(format!("AttributeError: {} has no {name}", self.kind));
        }
        if name == "isoformat" {
            let sep = match args {
                [] => "T",
                [Value::Str(s)] if self.kind == "datetime" && s.chars().count() == 1 => s,
                _ => return Err("UnsupportedOperation: isoformat arguments".into()),
            };
            return Ok(Value::text(self.iso(sep)));
        }
        if !args.is_empty() {
            return Err("TypeError: unexpected method arguments".into());
        }
        let zone = self.zone.as_ref();
        Ok(match name {
            "utcoffset" => zone.map_or(Value::None, |z| Value::Delta(z.offset)),
            "tzname" => zone.map_or(Value::None, |z| Value::text(z.label())),
            "dst" => Value::None,
            "weekday" => vint((self.ordinal() - 1) % 7),
            "isoweekday" => vint((self.ordinal() - 1) % 7 + 1),
            "toordinal" => vint(self.ordinal()),
            "timetuple" => self.tuple(),
            "date" | "time" | "timetz" => {
                let mut c = self.clone();
                if name == "date" {
                    c.kind = "date";
                    c.h = 0;
                    c.min = 0;
                    c.s = 0;
                    c.us = 0;
                    c.fold = 0;
                    c.zone = None;
                } else {
                    c.kind = "time";
                    c.y = 1900;
                    c.m = 1;
                    c.d = 1;
                    if name == "time" {
                        c.zone = None;
                    }
                }
                Value::Calendar(c)
            }
            "timestamp" | "utctimetuple" => {
                if name == "timestamp" && zone.is_none() {
                    return Err(
                        "UnsupportedOperation: naive timestamp depends on local timezone".into(),
                    );
                }
                let us = i128::from(self.ordinal() - 719163) * DAY_US + self.clock_us()
                    - zone.map_or(0, |z| z.offset);
                if name == "timestamp" {
                    let m = us.abs();
                    let dec = format!(
                        "{}{}.{:06}",
                        if us < 0 { "-" } else { "" },
                        m / 1_000_000,
                        m % 1_000_000
                    );
                    Value::Float(dec.parse().unwrap())
                } else {
                    let Value::Record(_, mut fields) =
                        Value::Int(us.div_euclid(1_000_000).to_string()).utc_time_fields()?
                    else {
                        unreachable!()
                    };
                    fields.truncate(9);
                    Value::Record("time.struct_time", fields)
                }
            }
            _ => unreachable!(),
        })
    }
}
fn wall_clock() -> f64 {
    let now = std::time::SystemTime::now();
    match now.duration_since(std::time::UNIX_EPOCH) {
        Ok(v) => v.as_secs_f64(),
        Err(e) => -e.duration().as_secs_f64(),
    }
}

// Linux and Darwin LP64 expose the POSIX struct tm with tm_gmtoff and tm_zone.
#[cfg(all(
    target_pointer_width = "64",
    any(target_os = "linux", target_os = "macos")
))]
mod local_zone {
    use super::*;
    use std::os::raw::{c_char, c_int, c_long};
    #[repr(C)]
    struct Tm {
        sec: c_int,
        min: c_int,
        hour: c_int,
        day: c_int,
        month: c_int,
        year: c_int,
        weekday: c_int,
        yearday: c_int,
        dst: c_int,
        offset: c_long,
        zone: *const c_char,
    }
    extern "C" {
        fn tzset();
        fn mktime(time: *mut Tm) -> i64;
        fn localtime_r(time: *const i64, output: *mut Tm) -> *mut Tm;
    }
    fn local_tm(timestamp: i64) -> Result<Tm, String> {
        let mut result = std::mem::MaybeUninit::<Tm>::uninit();
        // On success localtime_r initializes our buffer, including the libc-owned abbreviation.
        unsafe {
            if localtime_r(&timestamp, result.as_mut_ptr()).is_null() {
                return Err("OSError: timestamp out of range".into());
            }
            Ok(result.assume_init())
        }
    }
    pub(super) fn local_timestamp(state: &State, tuple: &Value) -> Result<Value, PyError> {
        let items = tuple
            .sequence()
            .filter(|s| s.len() == 9)
            .ok_or("TypeError: mktime requires a 9-tuple")?;
        let mut fields = [0i32; 9];
        for (out, value) in fields.iter_mut().zip(items) {
            *out = i32::try_from(bytesio_index(value, state)?)
                .map_err(|_| "OverflowError: signed integer is greater than maximum")?;
        }
        let [year, month, day, hour, min, sec, _, _, dst] = fields;
        let mut tm = Tm {
            sec,
            min,
            hour,
            day,
            month: month.wrapping_sub(1),
            year: year
                .checked_sub(1900)
                .ok_or("OverflowError: year out of range")?,
            weekday: -1,
            yearday: 0,
            dst,
            offset: 0,
            zone: std::ptr::null(),
        };
        // libc overwrites tm_wday on success, even for the valid timestamp -1.
        let seconds = unsafe { mktime(&mut tm) };
        if seconds == -1 && tm.weekday == -1 {
            return Err("OverflowError: mktime argument out of range".into());
        }
        Ok(Value::Float(seconds as f64))
    }
    fn abbreviation(t: &Tm) -> Option<&[u8]> {
        if t.zone.is_null() {
            None
        } else {
            Some(unsafe { std::ffi::CStr::from_ptr(t.zone) }.to_bytes())
        }
    }
    pub(super) fn local_calendar(timestamp: i64) -> Result<Value, String> {
        let t = local_tm(timestamp)?;
        let fields = [
            i64::from(t.year) + 1900,
            i64::from(t.month) + 1,
            t.day.into(),
            t.hour.into(),
            t.min.into(),
            t.sec.into(),
            ((t.weekday + 6) % 7).into(),
            (t.yearday + 1).into(),
            t.dst.into(),
        ];
        let mut record: Vec<_> = fields.iter().map(|v| Value::Int(v.to_string())).collect();
        record.push(match abbreviation(&t) {
            None => Value::None,
            Some(bytes) => Value::text(
                std::str::from_utf8(bytes)
                    .map_err(|_| "UnsupportedOperation: non-UTF-8 timezone name")?
                    .into(),
            ),
        });
        record.push(Value::Int(t.offset.to_string()));
        Ok(Value::Record("time.struct_time", record))
    }

    // CPython's Linux and Darwin builds sample two seasons, including in the
    // southern hemisphere, and publish offsets in seconds west of Greenwich.
    fn sample(timestamp: i64) -> Result<(i64, Value), String> {
        let t = local_tm(timestamp)?;
        let name = abbreviation(&t).unwrap_or(b"   ");
        let name = std::str::from_utf8(&name[..name.len().min(9)])
            .map_err(|_| "UnicodeDecodeError: invalid timezone abbreviation")?;
        if t.offset.unsigned_abs() > 48 * 3600 {
            return Err("RuntimeError: invalid GMT offset".into());
        }
        Ok((-t.offset, Value::text(name.into())))
    }
    pub(super) fn refresh_timezone(state: &State) -> Result<(), PyError> {
        unsafe { tzset() };
        const YEAR: i64 = (365 * 24 + 6) * 3600;
        let start = (wall_clock() as i64 / YEAR) * YEAR;
        let mut standard = sample(start)?;
        let mut summer = sample(start + YEAR / 2)?;
        if standard.0 < summer.0 {
            std::mem::swap(&mut standard, &mut summer);
        }
        state.insert(
            "@time-field:timezone".into(),
            Value::Int(standard.0.to_string()),
        );
        state.insert(
            "@time-field:altzone".into(),
            Value::Int(summer.0.to_string()),
        );
        state.insert(
            "@time-field:daylight".into(),
            Value::Int(i32::from(standard.0 != summer.0).to_string()),
        );
        state.insert(
            "@time-field:tzname".into(),
            Value::Tuple(vec![standard.1, summer.1]),
        );
        Ok(())
    }
}
#[cfg(all(
    target_pointer_width = "64",
    any(target_os = "linux", target_os = "macos")
))]
use local_zone::{local_calendar, local_timestamp, refresh_timezone};

#[cfg(not(all(
    target_pointer_width = "64",
    any(target_os = "linux", target_os = "macos")
)))]
fn local_timestamp(_: &State, _: &Value) -> Result<Value, PyError> {
    Err("UnsupportedOperation: mktime requires 64-bit Linux or macOS".into())
}

#[cfg(not(all(
    target_pointer_width = "64",
    any(target_os = "linux", target_os = "macos")
)))]
fn refresh_timezone(_: &State) -> Result<(), PyError> {
    Err("UnsupportedOperation: timezone metadata requires 64-bit Linux or macOS".into())
}

#[cfg(not(all(
    target_pointer_width = "64",
    any(target_os = "linux", target_os = "macos")
)))]
fn local_calendar(_: i64) -> Result<Value, String> {
    Err("UnsupportedOperation: localtime requires 64-bit Linux or macOS".into())
}

#[cfg(all(
    target_pointer_width = "64",
    any(target_os = "linux", target_os = "macos")
))]
fn monotonic_ns() -> Result<i128, PyError> {
    #[repr(C)]
    struct Timespec {
        sec: i64,
        nsec: i64,
    }
    extern "C" {
        fn clock_gettime(clock: i32, out: *mut Timespec) -> i32;
    }
    // CLOCK_MONOTONIC on Linux. Darwin's uptime clock uses mach_absolute_time.
    let clock = if cfg!(target_os = "linux") { 1 } else { 8 };
    let mut ts = Timespec { sec: 0, nsec: 0 };
    if unsafe { clock_gettime(clock, &mut ts) } != 0 {
        return Err(file_error(std::io::Error::last_os_error()).into());
    }
    Ok(i128::from(ts.sec) * 1_000_000_000 + i128::from(ts.nsec))
}
#[cfg(not(all(
    target_pointer_width = "64",
    any(target_os = "linux", target_os = "macos")
)))]
fn monotonic_ns() -> Result<i128, PyError> {
    Err("UnsupportedOperation: monotonic clock requires 64-bit Linux or macOS".into())
}

fn clock_info(name: &Value) -> Result<Value, PyError> {
    let Value::Str(name) = name else {
        return Err(format!(
            "TypeError: get_clock_info() argument 1 must be str, not {}",
            name.type_name()
        )
        .into());
    };
    if name.contains('\0') {
        return Err("ValueError: embedded null character".into());
    }
    let &(_, implementation, monotonic, adjustable, mut resolution, id) = CLOCK_INFO
        .iter()
        .find(|row| row.0 == name.as_ref())
        .ok_or("ValueError: unknown clock")?;
    #[cfg(all(
        target_pointer_width = "64",
        any(target_os = "macos", target_os = "linux")
    ))]
    if let Some(id) = id {
        #[repr(C)]
        struct Timespec {
            sec: i64,
            nsec: i64,
        }
        extern "C" {
            fn clock_getres(clock: i32, out: *mut Timespec) -> i32;
        }
        let mut ts = Timespec { sec: 0, nsec: 0 };
        if unsafe { clock_getres(id, &mut ts) } != 0 {
            return Err(file_error(std::io::Error::last_os_error()).into());
        }
        resolution = ts.sec as f64 + ts.nsec as f64 * 1e-9;
    }
    #[cfg(target_os = "macos")]
    if implementation == "mach_absolute_time()" {
        #[repr(C)]
        struct Timebase {
            numer: u32,
            denom: u32,
        }
        extern "C" {
            fn mach_timebase_info(out: *mut Timebase) -> i32;
        }
        let mut base = Timebase { numer: 0, denom: 0 };
        if unsafe { mach_timebase_info(&mut base) } != 0 || base.denom == 0 {
            return Err("OSError: mach_timebase_info failed".into());
        }
        resolution = base.numer as f64 / base.denom as f64 * 1e-9;
    }
    let Value::Mapping(_, fields) = Value::dictionary(vec![
        ("implementation".into(), Value::text(implementation.into())),
        ("monotonic".into(), Value::Bool(monotonic)),
        ("adjustable".into(), Value::Bool(adjustable)),
        ("resolution".into(), Value::Float(resolution)),
    ]) else {
        unreachable!()
    };
    Ok(Value::Namespace(fields))
}

fn time_call(state: &State, name: &str, args: CallArgs) -> Result<Value, PyError> {
    if !args.keywords.is_empty() {
        return Err(format!("TypeError: {name} takes no keyword arguments").into());
    }
    match (name, args.pos.as_slice()) {
        ("mktime", [tuple]) => local_timestamp(state, tuple),
        ("get_clock_info", [name]) => clock_info(name),
        ("strptime", [text]) => native_strptime(text, &Value::text("%a %b %d %H:%M:%S %Y".into())),
        ("strptime", [text, format]) => native_strptime(text, format),
        ("tzset", []) => {
            refresh_timezone(state)?;
            Ok(Value::None)
        }
        ("sleep", [value]) => {
            let indexed;
            let value = if value.number().is_some() || matches!(value, Value::Float(_)) {
                value
            } else {
                indexed = value
                    .clone()
                    .integer_method("__index__", state)?
                    .ok_or("TypeError: expected seconds")?;
                &indexed
            };
            let nanos = (value.as_float()? * 1e9).ceil();
            if nanos.is_nan() {
                return Err("ValueError: Invalid value NaN".into());
            }
            if nanos >= -(i64::MIN as f64) || nanos < i64::MIN as f64 {
                return Err("OverflowError: timestamp out of range".into());
            }
            if nanos < 0.0 {
                return Err("ValueError: sleep length must be non-negative".into());
            }
            std::thread::sleep(std::time::Duration::from_nanos(nanos as u64));
            Ok(Value::None)
        }
        ("monotonic" | "perf_counter", []) => Ok(Value::Float(monotonic_ns()? as f64 / 1e9)),
        ("monotonic_ns" | "perf_counter_ns", []) => Ok(Value::Int(monotonic_ns()?.to_string())),
        ("time", []) => Ok(Value::Float(wall_clock())),
        ("gmtime", [timestamp]) => Ok(timestamp.utc_time_fields()?),
        ("struct_time", [sequence]) => Ok(sequence.clone().record("time.struct_time")?),
        ("localtime" | "ctime" | "strftime", _) => {
            calendar_native(state, name, args.pos.into_iter().map(|v| ("", v)).collect())
        }
        _ => Err(format!("TypeError: invalid arguments for {name}").into()),
    }
}

fn calendar_native(state: &State, kind: &str, args: Vec<(&str, Value)>) -> Result<Value, PyError> {
    if kind == "wall_clock" {
        return Ok(Value::Float(wall_clock()));
    }
    if matches!(kind, "localtime" | "ctime") {
        let timestamp = match args.as_slice() {
            [] => wall_clock().floor() as i64,
            [(k, Value::None)] if k.is_empty() => wall_clock().floor() as i64,
            [(k, Value::Float(f))] if k.is_empty() => {
                if f.is_nan() {
                    return Err("ValueError: Invalid value NaN".into());
                }
                if *f < i64::MIN as f64 || *f >= -(i64::MIN as f64) {
                    return Err("OverflowError: timestamp out of range".into());
                }
                f.floor() as i64
            }
            [(k, v)] if k.is_empty() => v
                .number()
                .ok_or("TypeError: expected timestamp")?
                .parse::<i64>()
                .map_err(|_| "OverflowError: timestamp out of range")?,
            _ => return Err("TypeError: invalid localtime arguments".into()),
        };
        let fields = local_calendar(timestamp)?;
        return if kind == "ctime" {
            Ok(Value::text(c_strftime("%c", &fields)?))
        } else {
            Ok(fields)
        };
    }
    if kind == "utc" {
        return Ok(Value::Zone(Zone {
            offset: 0,
            name: None,
        }));
    }
    if kind == "timezone" {
        let p = bind_calendar(&args, &["offset", "name"], 2)?;
        let Some(Value::Delta(offset)) = p[0] else {
            return Err("TypeError: timezone requires timedelta".into());
        };
        if offset.abs() >= DAY_US {
            return Err("ValueError: offset must be strictly less than one day".into());
        }
        let name = p[1].map(string_value).transpose()?.map(str::to_owned);
        return Ok(Value::Zone(Zone {
            offset: *offset,
            name,
        }));
    }
    if kind == "setattr" {
        if args.len() != 3 || args.iter().any(|(k, _)| !k.is_empty()) {
            return Err("TypeError: setattr requires three positional arguments".into());
        }
        let key = string_value(&args[1].1)?;
        args[0].1.assign_attr(key, args[2].1.clone(), state)?;
        return Ok(Value::None);
    }
    if kind == "getattr" || kind == "hasattr" {
        if args.iter().any(|(k, _)| !k.is_empty())
            || !(2..=if kind == "getattr" { 3 } else { 2 }).contains(&args.len())
        {
            return Err("TypeError: invalid attribute arguments".into());
        }
        let obj = &args[0].1;
        let key = string_value(&args[1].1)?;
        if matches!(
            obj,
            Value::Code(_)
                | Value::Frame(_)
                | Value::Exception(_)
                | Value::ExceptionTrace(_)
                | Value::BuiltinType(_)
                | Value::OutputStream(..)
                | Value::StringIO(_)
                | Value::Int(_)
                | Value::Bool(_)
                | Value::Float(_)
                | Value::EnumType(_)
                | Value::EnumMember(..)
                | Value::FlagCombination(..)
                | Value::Contextual(_)
                | Value::Coroutine(_)
                | Value::UserCallable(..)
                | Value::Nested(_)
                | Value::DetachedModule(_)
                | Value::Module(_)
                | Value::Inspect(_)
                | Value::Uuid(_)
                | Value::Namespace(_)
        ) || matches!(
            key,
            "__get__"
                | "__set__"
                | "__delete__"
                | "__lt__"
                | "__le__"
                | "__gt__"
                | "__ge__"
                | "__eq__"
                | "__ne__"
                | "__mro_entries__"
                | "__prepare__"
                | "__flags__"
                | "__setstate__"
                | "__getstate__"
                | "__slots__"
        ) || (key == "__fspath__"
            && matches!(
                obj,
                Value::BuiltinType(_) | Value::Instance(_) | Value::Class(..)
            ))
            || (matches!(
                obj,
                Value::Instance(_) | Value::Exception(_) | Value::Class(..) | Value::None
            ) && (!key.starts_with("__")
                || matches!(
                    key,
                    "__module__"
                        | "__qualname__"
                        | "__name__"
                        | "__doc__"
                        | "__class__"
                        | "__dict__"
                )))
        {
            let result = obj.clone().load_attr(key, state);
            return match result {
                Ok(v) => Ok(if kind == "hasattr" {
                    Value::Bool(true)
                } else {
                    v
                }),
                Err(e) if matches!(obj, Value::None) || e.kind() == "AttributeError" => {
                    if kind == "hasattr" {
                        Ok(Value::Bool(false))
                    } else {
                        args.get(2)
                            .map(|v| v.1.clone())
                            .ok_or_else(|| format!("AttributeError: missing {key}").into())
                    }
                }
                Err(e) => Err(e),
            };
        }
        if let Value::Calendar(c) = obj {
            if let Some(v) = c.field(key) {
                return Ok(if kind == "hasattr" {
                    Value::Bool(true)
                } else {
                    v
                });
            }
            if c.has_method(key) {
                return if kind == "hasattr" {
                    Ok(Value::Bool(true))
                } else {
                    Err("UnsupportedOperation: escaping bound calendar method".into())
                };
            }
            // Only answer absence for attributes whose class layout is modeled.
            if !matches!(
                key,
                "microsecond"
                    | "utcoffset"
                    | "tzname"
                    | "tzinfo"
                    | "fold"
                    | "year"
                    | "month"
                    | "day"
                    | "hour"
                    | "minute"
                    | "second"
                    | "dst"
            ) {
                return Err("UnsupportedOperation: unmodeled attribute".into());
            }
            return if kind == "hasattr" {
                Ok(Value::Bool(false))
            } else {
                args.get(2)
                    .map(|v| v.1.clone())
                    .ok_or_else(|| format!("AttributeError: missing {key}").into())
            };
        }
        return Err("UnsupportedOperation: reflected calendar attributes only".into());
    }
    if kind == "strftime" {
        let p = bind_calendar(&args, &["format", "tuple"], 2)?;
        if args.iter().any(|(k, _)| !k.is_empty()) {
            return Err("TypeError: strftime does not accept keywords".into());
        }
        let format = string_value(p[0].ok_or("TypeError: missing format")?)?;
        return Ok(Value::text(c_strftime(
            format,
            p[1].ok_or("UnsupportedOperation: strftime requires explicit time tuple")?,
        )?));
    }
    let fields: &[&str] = match kind {
        "date" => &["year", "month", "day"],
        "time" => &["hour", "minute", "second", "microsecond", "tzinfo", "fold"],
        "datetime" => &[
            "year",
            "month",
            "day",
            "hour",
            "minute",
            "second",
            "microsecond",
            "tzinfo",
            "fold",
        ],
        _ => unreachable!(),
    };
    let p = bind_calendar(&args, fields, fields.len() - usize::from(kind != "date"))?;
    let get = |key: &str, default: i64| -> Result<i64, String> {
        if let Some(i) = fields.iter().position(|f| *f == key) {
            if let Some(v) = p[i] {
                return calendar_int(v);
            }
            if matches!(key, "year" | "month" | "day") {
                return Err(format!("TypeError: missing {key}"));
            }
        }
        Ok(default)
    };
    let zone = match fields
        .iter()
        .position(|f| *f == "tzinfo")
        .and_then(|i| p[i])
    {
        Some(Value::Zone(z)) => Some(z.clone()),
        None | Some(Value::None) => None,
        _ => return Err("TypeError: unsupported tzinfo".into()),
    };
    let c = Calendar {
        kind: match kind {
            "date" => "date",
            "time" => "time",
            _ => "datetime",
        },
        y: get("year", 1900)?,
        m: get("month", 1)?,
        d: get("day", 1)?,
        h: get("hour", 0)?,
        min: get("minute", 0)?,
        s: get("second", 0)?,
        us: get("microsecond", 0)?,
        fold: get("fold", 0)?,
        zone,
    };
    if !(1..=9999).contains(&c.y)
        || !(1..=12).contains(&c.m)
        || !(1..=month_days(c.y, c.m)).contains(&c.d)
        || !(0..24).contains(&c.h)
        || !(0..60).contains(&c.min)
        || !(0..60).contains(&c.s)
        || !(0..1_000_000).contains(&c.us)
        || !(0..=1).contains(&c.fold)
    {
        return Err("ValueError: calendar field out of range".into());
    }
    Ok(Value::Calendar(c))
}
// Portable C-locale subset. Interpret explicit struct_time fields, including
// caller-supplied weekday and day-of-year, as Python's time.strftime does.
fn c_strftime(format: &str, tuple: &Value) -> Result<String, String> {
    let seq = tuple
        .sequence()
        .ok_or("TypeError: strftime needs a tuple")?;
    if seq.len() != 9 {
        return Err("TypeError: strftime needs nine fields".into());
    }
    let mut t = [0; 9];
    for (dst, v) in t.iter_mut().zip(seq) {
        *dst = calendar_int(v)?;
    }
    let [year, month, day, h, min, s, wd, yd, _] = t;
    let (month, day, yd) = (
        if month == 0 { 1 } else { month },
        if day == 0 { 1 } else { day },
        if yd == 0 { 1 } else { yd },
    );
    if format != "%c" && !(1000..=9999).contains(&year) {
        return Err("UnsupportedOperation: portable strftime years 1000..9999".into());
    }
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || !(0..24).contains(&h)
        || !(0..60).contains(&min)
        || !(0..=61).contains(&s)
        || !(1..=366).contains(&yd)
        || wd < -1
    {
        return Err("ValueError: time tuple out of range".into());
    }
    let wd = wd.rem_euclid(7);
    let (weekdays, months) = (
        [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ],
        [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
    );
    let weekday = weekdays[wd as usize];
    let month_name = months[(month - 1) as usize];
    let iso_thu = yd + 3 - wd;
    let (iso_y, iso_d) = if iso_thu <= 0 {
        (year - 1, iso_thu + 365 + i64::from(leap(year - 1)))
    } else if iso_thu > 365 + i64::from(leap(year)) {
        (year + 1, iso_thu - 365 - i64::from(leap(year)))
    } else {
        (year, iso_thu)
    };
    let mut result = String::new();
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            result.push(c);
            continue;
        }
        let value = match chars.next() {
            Some('%') => "%".into(),
            Some('a') => weekday[..3].into(),
            Some('A') => weekday.into(),
            Some('b' | 'h') => month_name[..3].into(),
            Some('B') => month_name.into(),
            Some('Y') => year.to_string(),
            Some('y') => format!("{:02}", year % 100),
            Some('C') => format!("{:02}", year / 100),
            Some('m') => format!("{month:02}"),
            Some('d') => format!("{day:02}"),
            Some('e') => format!("{day:2}"),
            Some('H') => format!("{h:02}"),
            Some('I') => format!("{:02}", (h + 11) % 12 + 1),
            Some('M') => format!("{min:02}"),
            Some('S') => format!("{s:02}"),
            Some('p') => if h < 12 { "AM" } else { "PM" }.into(),
            Some('w') => ((wd + 1) % 7).to_string(),
            Some('u') => (wd + 1).to_string(),
            Some('j') => format!("{yd:03}"),
            Some('U') => format!("{:02}", (yd + 6 - (wd + 1) % 7) / 7),
            Some('W') => format!("{:02}", (yd + 6 - wd) / 7),
            Some('G') => iso_y.to_string(),
            Some('g') => format!("{:02}", iso_y % 100),
            Some('V') => format!("{:02}", (iso_d - 1) / 7 + 1),
            Some('F') => format!("{year}-{month:02}-{day:02}"),
            Some('D' | 'x') => format!("{month:02}/{day:02}/{:02}", year % 100),
            Some('T' | 'X') => format!("{h:02}:{min:02}:{s:02}"),
            Some('R') => format!("{h:02}:{min:02}"),
            Some('c') => format!(
                "{} {} {day:2} {h:02}:{min:02}:{s:02} {year}",
                &weekday[..3],
                &month_name[..3]
            ),
            Some('n') => "\n".into(),
            Some('t') => "\t".into(),
            _ => {
                return Err("UnsupportedOperation: unsupported C-locale strftime directive".into())
            }
        };
        result.push_str(&value);
    }
    Ok(result)
}
