// Each query owns its SQLite statement and connection for the duration of the call.
mod sqlite_query {
    use super::{PyError, SqliteConnection, Value};
    use std::convert::TryFrom;
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::ptr;

    #[cfg_attr(target_os = "linux", link(name = "sqlite3", kind = "static"))]
    #[cfg_attr(not(target_os = "linux"), link(name = "sqlite3"))]
    extern "C" {
        fn sqlite3_open_v2(
            name: *const c_char,
            db: *mut *mut c_void,
            flags: c_int,
            vfs: *const c_char,
        ) -> c_int;
        fn sqlite3_exec(
            db: *mut c_void,
            sql: *const c_char,
            callback: Option<
                extern "C" fn(*mut c_void, c_int, *mut *mut c_char, *mut *mut c_char) -> c_int,
            >,
            context: *mut c_void,
            errmsg: *mut *mut c_char,
        ) -> c_int;
        fn sqlite3_close(db: *mut c_void) -> c_int;
        fn sqlite3_errmsg(db: *mut c_void) -> *const c_char;
        fn sqlite3_busy_timeout(db: *mut c_void, ms: c_int) -> c_int;
        fn sqlite3_prepare_v2(
            db: *mut c_void,
            sql: *const c_char,
            n: c_int,
            stmt: *mut *mut c_void,
            tail: *mut *const c_char,
        ) -> c_int;
        fn sqlite3_finalize(stmt: *mut c_void) -> c_int;
        fn sqlite3_stmt_readonly(stmt: *mut c_void) -> c_int;
        fn sqlite3_bind_parameter_count(stmt: *mut c_void) -> c_int;
        fn sqlite3_bind_int64(stmt: *mut c_void, index: c_int, n: i64) -> c_int;
        fn sqlite3_bind_double(stmt: *mut c_void, index: c_int, f: f64) -> c_int;
        fn sqlite3_bind_null(stmt: *mut c_void, index: c_int) -> c_int;
        fn sqlite3_bind_blob(
            stmt: *mut c_void,
            index: c_int,
            data: *const c_void,
            n: c_int,
            release: Option<extern "C" fn(*mut c_void)>,
        ) -> c_int;
        fn sqlite3_bind_text(
            stmt: *mut c_void,
            index: c_int,
            data: *const c_char,
            n: c_int,
            release: Option<extern "C" fn(*mut c_void)>,
        ) -> c_int;
        fn sqlite3_changes64(db: *mut c_void) -> i64;
        fn sqlite3_step(stmt: *mut c_void) -> c_int;
        fn sqlite3_column_count(stmt: *mut c_void) -> c_int;
        fn sqlite3_column_type(stmt: *mut c_void, i: c_int) -> c_int;
        fn sqlite3_column_int64(stmt: *mut c_void, i: c_int) -> i64;
        fn sqlite3_column_double(stmt: *mut c_void, i: c_int) -> f64;
        fn sqlite3_column_blob(stmt: *mut c_void, i: c_int) -> *const u8;
        fn sqlite3_column_text(stmt: *mut c_void, i: c_int) -> *const u8;
        fn sqlite3_column_bytes(stmt: *mut c_void, i: c_int) -> c_int;
    }

    struct Database(*mut c_void);
    impl Drop for Database {
        fn drop(&mut self) {
            unsafe {
                sqlite3_close(self.0);
            }
        }
    }
    impl Database {
        fn check(&self, rc: c_int) -> Result<(), PyError> {
            if rc == 0 {
                return Ok(());
            }
            let message = unsafe { CStr::from_ptr(sqlite3_errmsg(self.0)) }.to_string_lossy();
            let class = match rc & 0xff {
                19 => "sqlite3.IntegrityError",
                1 | 3 | 5 | 6 | 8 | 9 | 10 | 13 | 14 | 15 | 17 | 22 => "sqlite3.OperationalError",
                _ => "sqlite3.DatabaseError",
            };
            let error =
                Value::BuiltinType(class).new_exception(vec![Value::text(message.into_owned())])?;
            Err(PyError::raised(error))
        }
    }
    struct Statement(*mut c_void);
    impl Drop for Statement {
        fn drop(&mut self) {
            unsafe {
                sqlite3_finalize(self.0);
            }
        }
    }

    pub(super) fn rows(
        path: Value,
        writable: bool,
        rowcount: bool,
        sql: Value,
        args: Value,
    ) -> Result<Value, PyError> {
        let Value::Str(path) = path else {
            return Err("TypeError: expected SQLite URI".into());
        };
        let db = open(&path, writable, writable)?;
        run(&db, writable, rowcount, sql, args)
    }
    pub(super) fn connect(path: &str) -> Result<Value, PyError> {
        let writable = path.ends_with("?mode=rw");
        let db = open(path, writable, false)?;
        Ok(Value::SqliteConnection(SqliteConnection(std::rc::Rc::new(
            move |sql, args, count| run(&db, writable, count, sql, args),
        ))))
    }
    pub(super) fn execute(
        connection: Value,
        sql: Value,
        args: Value,
        count: bool,
    ) -> Result<Value, PyError> {
        let Value::SqliteConnection(db) = connection else {
            return Err("TypeError: expected SQLite connection".into());
        };
        (db.0)(sql, args, count)
    }
    fn open(path: &str, writable: bool, foreign_keys: bool) -> Result<Database, PyError> {
        let name =
            CString::new(path.as_bytes()).map_err(|_| "ValueError: embedded null in path")?;
        let mut db = ptr::null_mut();
        let rc = unsafe {
            sqlite3_open_v2(
                name.as_ptr(),
                &mut db,
                (if writable { 0x02 } else { 0x01 }) | 0x40,
                ptr::null(),
            )
        };
        if db.is_null() {
            return Err("OperationalError: cannot allocate SQLite connection".into());
        }
        let db = Database(db);
        db.check(rc)?;
        db.check(unsafe { sqlite3_busy_timeout(db.0, 5000) })?;
        if foreign_keys {
            db.check(unsafe {
                sqlite3_exec(
                    db.0,
                    b"PRAGMA foreign_keys = ON\0".as_ptr().cast(),
                    None,
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            })?;
        }
        Ok(db)
    }
    fn run(
        db: &Database,
        writable: bool,
        rowcount: bool,
        sql: Value,
        args: Value,
    ) -> Result<Value, PyError> {
        let (Value::Str(sql), Value::Tuple(params)) = (sql, args) else {
            return Err("TypeError: expected SQLite statement and parameter tuple".into());
        };
        let dml = sql
            .trim_start()
            .split_ascii_whitespace()
            .next()
            .is_some_and(|word| {
                ["insert", "update", "delete", "replace"]
                    .iter()
                    .any(|op| word.eq_ignore_ascii_case(op))
            });
        let sql = CString::new(sql.as_bytes()).map_err(|_| "ValueError: embedded null in query")?;
        let mut stmt = ptr::null_mut();
        let mut tail = ptr::null();
        db.check(unsafe { sqlite3_prepare_v2(db.0, sql.as_ptr(), -1, &mut stmt, &mut tail) })?;
        let stmt = Statement(stmt);
        if stmt.0.is_null()
            || !writable && unsafe { sqlite3_stmt_readonly(stmt.0) } == 0
            || !unsafe { CStr::from_ptr(tail) }
                .to_bytes()
                .iter()
                .all(u8::is_ascii_whitespace)
        {
            return Err("ValueError: expected one supported SQLite statement".into());
        }
        if unsafe { sqlite3_bind_parameter_count(stmt.0) } as usize != params.len() {
            return Err("ValueError: SQLite parameter count mismatch".into());
        }
        // SQLITE_STATIC borrows buffers from params, which outlives stmt.
        for (i, value) in params.iter().enumerate() {
            let index = (i + 1) as c_int;
            let rc = unsafe {
                match value {
                    Value::None => sqlite3_bind_null(stmt.0, index),
                    Value::Bool(b) => sqlite3_bind_int64(stmt.0, index, i64::from(*b)),
                    Value::Int(n) => sqlite3_bind_int64(
                        stmt.0,
                        index,
                        n.parse()
                            .map_err(|_| "OverflowError: SQLite integer out of range")?,
                    ),
                    Value::Float(f) => sqlite3_bind_double(stmt.0, index, *f),
                    Value::Str(s) => sqlite3_bind_text(
                        stmt.0,
                        index,
                        s.as_ptr().cast(),
                        c_int::try_from(s.len())
                            .map_err(|_| "OverflowError: SQLite text too large")?,
                        None,
                    ),
                    Value::Bytes(b) => sqlite3_bind_blob(
                        stmt.0,
                        index,
                        b.as_ptr().cast(),
                        c_int::try_from(b.len())
                            .map_err(|_| "OverflowError: SQLite blob too large")?,
                        None,
                    ),
                    _ => return Err("TypeError: unsupported SQLite query parameter".into()),
                }
            };
            db.check(rc)?;
        }
        let mut rows = Vec::new();
        loop {
            match unsafe { sqlite3_step(stmt.0) } {
                101 if rowcount => {
                    let changes = if dml {
                        unsafe { sqlite3_changes64(db.0) }
                    } else {
                        -1
                    };
                    return Ok(Value::Int(changes.to_string()));
                }
                101 => return Ok(Value::list(rows)),
                100 => {}
                rc => {
                    db.check(rc)?;
                }
            }
            let mut row = Vec::new();
            for i in 0..unsafe { sqlite3_column_count(stmt.0) } {
                let value = unsafe {
                    match sqlite3_column_type(stmt.0, i) {
                        1 => Value::Int(sqlite3_column_int64(stmt.0, i).to_string()),
                        2 => Value::Float(sqlite3_column_double(stmt.0, i)),
                        3 | 4 => {
                            let text = sqlite3_column_type(stmt.0, i) == 3;
                            let data = if text {
                                sqlite3_column_text(stmt.0, i)
                            } else {
                                sqlite3_column_blob(stmt.0, i)
                            };
                            let n = sqlite3_column_bytes(stmt.0, i) as usize;
                            let bytes = if n == 0 {
                                &[]
                            } else if data.is_null() {
                                return Err("MemoryError: SQLite column allocation failed".into());
                            } else {
                                std::slice::from_raw_parts(data, n)
                            };
                            if text {
                                Value::text(
                                    std::str::from_utf8(bytes)
                                        .map_err(|_| "OperationalError: invalid UTF-8 SQLite text")?
                                        .into(),
                                )
                            } else {
                                Value::Bytes(bytes.to_vec())
                            }
                        }
                        _ => Value::None,
                    }
                };
                row.push(value);
            }
            rows.push(Value::Tuple(row));
        }
    }
}
