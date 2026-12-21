// The generated ORM dispatcher uses the same connection/cursor operations for both backends.
#[cfg(app_postgres)]
mod sqlite_query {
    use super::{PyError, SqliteConnection, Value};
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::ptr;

    extern "C" {
        fn app_pg_connect(writable: c_int) -> *mut c_void;
        fn PQstatus(db: *mut c_void) -> c_int;
        fn PQfinish(db: *mut c_void);
        fn PQerrorMessage(db: *mut c_void) -> *const c_char;
        fn PQexecParams(
            db: *mut c_void,
            sql: *const c_char,
            count: c_int,
            types: *const u32,
            values: *const *const c_char,
            lengths: *const c_int,
            formats: *const c_int,
            result_format: c_int,
        ) -> *mut c_void;
        fn PQclear(result: *mut c_void);
        fn PQresultStatus(result: *mut c_void) -> c_int;
        fn PQresultErrorField(result: *mut c_void, code: c_int) -> *const c_char;
        fn PQcmdTuples(result: *mut c_void) -> *const c_char;
        fn PQntuples(result: *mut c_void) -> c_int;
        fn PQnfields(result: *mut c_void) -> c_int;
        fn PQftype(result: *mut c_void, column: c_int) -> u32;
        fn PQgetisnull(result: *mut c_void, row: c_int, column: c_int) -> c_int;
        fn PQgetvalue(result: *mut c_void, row: c_int, column: c_int) -> *const c_char;
    }
    struct Connection(*mut c_void);
    impl Drop for Connection {
        fn drop(&mut self) {
            unsafe { PQfinish(self.0) }
        }
    }
    struct QueryResult(*mut c_void);
    impl Drop for QueryResult {
        fn drop(&mut self) {
            unsafe { PQclear(self.0) }
        }
    }
    fn db_error(db: &Connection, state: &str) -> PyError {
        // The dispatcher's database wrapper maps these shared driver exception classes to Django's.
        let class = if state.starts_with("23") {
            "sqlite3.IntegrityError"
        } else {
            "sqlite3.OperationalError"
        };
        let message = unsafe { CStr::from_ptr(PQerrorMessage(db.0)) }.to_string_lossy();
        match Value::BuiltinType(class).new_exception(vec![Value::text(message.trim().into())]) {
            Ok(error) => PyError::raised(error),
            Err(error) => error.into(),
        }
    }
    pub(super) fn connect(uri: &str) -> Result<Value, PyError> {
        let writable = match uri {
            "postgresql:?mode=ro" => false,
            "postgresql:?mode=rw" => true,
            _ => return Err("ValueError: unsupported PostgreSQL connection".into()),
        };
        let ptr = unsafe { app_pg_connect(i32::from(writable)) };
        if ptr.is_null() {
            return Err("OperationalError: cannot initialize PostgreSQL connection".into());
        }
        let db = Connection(ptr);
        if unsafe { PQstatus(db.0) } != 0 {
            return Err(db_error(&db, ""));
        }
        Ok(Value::SqliteConnection(SqliteConnection(std::rc::Rc::new(
            move |sql, args, count| run(&db, sql, args, count),
        ))))
    }
    pub(super) fn execute(
        conn: Value,
        sql: Value,
        params: Value,
        count: bool,
    ) -> Result<Value, PyError> {
        let Value::SqliteConnection(conn) = conn else {
            return Err("TypeError: expected database connection".into());
        };
        (conn.0)(sql, params, count)
    }
    // Compiler-issued SQL uses positional question marks. Quoted literals and identifiers
    // (including doubled quotes) survive unchanged. User values only travel in PQexecParams.
    fn placeholders(sql: &str, count: usize) -> Result<CString, PyError> {
        let mut query = String::with_capacity(sql.len());
        let mut quote = None;
        let mut index = 0;
        for ch in sql.chars() {
            if quote == Some(ch) {
                quote = None;
            } else if quote.is_none() {
                if ch == '\'' || ch == '"' {
                    quote = Some(ch);
                } else if ch == '?' {
                    index += 1;
                    query.push('$');
                    query.push_str(&index.to_string());
                    continue;
                }
            }
            query.push(ch);
        }
        if index != count {
            return Err("ValueError: PostgreSQL parameter count mismatch".into());
        }
        CString::new(query).map_err(|_| "ValueError: NUL in SQL".into())
    }
    fn run(db: &Connection, sql: Value, args: Value, count: bool) -> Result<Value, PyError> {
        let (Value::Str(sql), Value::Tuple(params)) = (sql, args) else {
            return Err("TypeError: expected SQL and parameter tuple".into());
        };
        let query = placeholders(&sql, params.len())?;
        let mut types = Vec::new();
        let mut buffers = Vec::new();
        for value in &params {
            let (oid, text) = match value {
                Value::None => (0, None),
                Value::Bool(b) => (16, Some(b.to_string())),
                Value::Int(n) => (
                    if n.parse::<i32>().is_ok() { 23 } else { 20 },
                    Some(n.clone()),
                ),
                Value::Float(f) => (701, Some(f.to_string())),
                Value::Str(s) => (0, Some(s.to_string())),
                _ => return Err("TypeError: unsupported PostgreSQL parameter".into()),
            };
            types.push(oid);
            buffers.push(
                text.map(CString::new)
                    .transpose()
                    .map_err(|_| "ValueError: NUL in PostgreSQL parameter")?,
            );
        }
        let values: Vec<_> = buffers
            .iter()
            .map(|s| s.as_ref().map_or(ptr::null(), |v| v.as_ptr()))
            .collect();
        let r = unsafe {
            PQexecParams(
                db.0,
                query.as_ptr(),
                values.len() as c_int,
                types.as_ptr(),
                values.as_ptr(),
                ptr::null(),
                ptr::null(),
                0,
            )
        };
        if r.is_null() {
            return Err(db_error(db, ""));
        }
        let result = QueryResult(r);
        if !matches!(unsafe { PQresultStatus(result.0) }, 1 | 2) {
            let field = unsafe { PQresultErrorField(r, i32::from(b'C')) };
            let state = if field.is_null() {
                ""
            } else {
                unsafe { CStr::from_ptr(field) }.to_str().unwrap_or("")
            };
            return Err(db_error(db, state));
        }
        if count {
            let changed = unsafe { CStr::from_ptr(PQcmdTuples(r)) }
                .to_str()
                .unwrap_or("");
            return Ok(Value::Int(
                if changed.is_empty() { "-1" } else { changed }.into(),
            ));
        }
        let mut rows = Vec::new();
        for i in 0..unsafe { PQntuples(r) } {
            let mut row = Vec::new();
            for j in 0..unsafe { PQnfields(r) } {
                if unsafe { PQgetisnull(r, i, j) } != 0 {
                    row.push(Value::None);
                    continue;
                }
                let text = unsafe { CStr::from_ptr(PQgetvalue(r, i, j)) }
                    .to_str()
                    .map_err(|_| "ValueError: invalid UTF-8 from PostgreSQL")?;
                row.push(match unsafe { PQftype(r, j) } {
                    16 => Value::Bool(text == "t"),
                    20 | 21 | 23 => Value::Int(text.into()),
                    700 | 701 | 1700 => Value::Float(
                        text.parse()
                            .map_err(|_| "ValueError: invalid numeric result")?,
                    ),
                    19 | 25 | 1042 | 1043 => Value::text(text.into()),
                    _ => return Err("TypeError: unsupported PostgreSQL result type".into()),
                });
            }
            rows.push(Value::Tuple(row));
        }
        Ok(Value::list(rows))
    }
}
