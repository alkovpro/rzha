// The HTTP transport owns every C request and invokes the handler synchronously.
use std::ffi::{c_char, c_int, c_void, CString};

extern "C" {
    fn app_listen(
        host: *const c_char,
        port: u16,
        context: *const c_void,
        callback: extern "C" fn(*const c_void, *mut c_void, *const c_char, *const u8, usize),
    ) -> c_int;
    fn app_add_header(req: *mut c_void, key: *const c_char, value: *const c_char) -> c_int;
    fn app_internal_error(req: *mut c_void);
    #[cfg(app_local_assets)]
    fn app_local_asset(req: *mut c_void, root: c_int, name: *const c_char, layers: c_int);
    #[cfg(app_server_host)]
    fn app_server_host(req: *mut c_void, out: *mut c_char, cap: usize) -> c_int;
    #[cfg(any(app_get, app_raw_query))]
    fn app_query(req: *mut c_void) -> *const c_char;
    #[cfg(app_form)]
    fn app_content_type(req: *mut c_void) -> *const c_char;
    #[cfg(any(app_body, app_post, app_files))]
    fn app_body_size(req: *mut c_void) -> usize;
    #[cfg(any(app_body, app_post, app_files))]
    fn app_body_bytes(req: *mut c_void) -> *const u8;
    #[cfg(any(app_headers, app_accept))]
    fn app_visit_headers(
        req: *mut c_void,
        context: *mut c_void,
        visit: extern "C" fn(*mut c_void, *const c_char, *const c_char),
    );
    fn app_reply(
        req: *mut c_void,
        status: c_int,
        reason: *const c_char,
        data: *const u8,
        count: usize,
        layers: c_int,
    );
}

struct HttpApplication {
    state: State,
    handler: Value,
    #[cfg(app_local_assets)]
    static_dir: Option<std::fs::File>,
}

#[cfg(any(app_body, app_post, app_files))]
fn request_body(req: *mut c_void, multipart: bool) -> Result<Value, PyError> {
    let size = unsafe { app_body_size(req) };
    if !multipart
        && env!("DJANGO_APP_BODY_LIMIT")
            .parse::<i64>()
            .is_ok_and(|limit| size as i64 > limit)
    {
        return Ok(Value::None);
    }
    if size == 0 {
        return Ok(Value::Bytes(Vec::new()));
    }
    let ptr = unsafe { app_body_bytes(req) };
    if ptr.is_null() {
        return Err("OSError: could not read buffered HTTP body".into());
    }
    Ok(Value::Bytes(
        unsafe { std::slice::from_raw_parts(ptr, size) }.to_vec(),
    ))
}

#[cfg(any(app_headers, app_accept))]
fn request_headers(req: *mut c_void) -> std::collections::BTreeMap<String,String> {
    type Headers = std::collections::BTreeMap<String, String>;
    extern "C" fn visit(context: *mut c_void, name: *const c_char, value: *const c_char) {
        let headers = unsafe { &mut *context.cast::<Headers>() };
        let name = unsafe { std::ffi::CStr::from_ptr(name) }.to_bytes();
        // Django's WSGI server drops incoming underscore names before building
        // the environ, where they would collide with ordinary hyphenated names.
        if !name.is_ascii() || name.contains(&b'_') {
            return;
        }
        let name = String::from_utf8_lossy(name).to_ascii_lowercase();
        let value: String = unsafe { std::ffi::CStr::from_ptr(value) }
            .to_bytes()
            .iter()
            .copied()
            .map(char::from)
            .collect();
        headers
            .entry(name)
            .and_modify(|s| {
                s.push(',');
                s.push_str(&value);
            })
            .or_insert(value);
    }
    let mut headers = Headers::new();
    unsafe {
        app_visit_headers(req, (&mut headers as *mut Headers).cast(), visit);
    }
    headers
}

impl HttpApplication {
    fn respond(&self, req: *mut c_void, method: &str, path: &str) -> Result<(), PyError> {
        #[allow(unused_mut)]
        let mut args = vec![Value::text(method.into()), Value::text(path.into())];
        #[cfg(app_form)]
        let media = form::MediaType::parse(
            &unsafe { std::ffi::CStr::from_ptr(app_content_type(req)) }
                .to_bytes()
                .iter()
                .copied()
                .map(char::from)
                .collect::<String>(),
        );
        #[cfg(any(app_body, app_post, app_files))]
        let body = {
            #[cfg(any(app_post, app_files))]
            let multipart = method == "POST" && media.name == "multipart/form-data";
            #[cfg(not(any(app_post, app_files)))]
            let multipart = false;
            request_body(req, multipart)?
        };
        #[cfg(any(app_post, app_files))]
        let mut files = form::FormFields::default();
        #[cfg(any(app_post, app_files))]
        let post = if method != "POST" {
            Value::dictionary(vec![])
        } else {
            match media.name.as_str() {
                "application/x-www-form-urlencoded"
                    if media
                        .charset()
                        .is_some_and(|(s, _)| !s.eq_ignore_ascii_case("utf-8")) =>
                {
                    Value::None
                }
                "application/x-www-form-urlencoded" => match &body {
                    Value::Bytes(bytes) => form::form_values(bytes, form::FormEncoding::Utf8),
                    _ => Value::None,
                },
                "multipart/form-data" => match &body {
                    Value::Bytes(data) => form::multipart(data, &media, &mut files),
                    _ => Value::None,
                },
                _ => Value::dictionary(vec![]),
            }
        };
        #[cfg(any(app_headers, app_accept))]
        let headers = request_headers(req);
        #[cfg(any(app_form, app_body, app_headers, app_raw_query))]
        args.push(Value::dictionary(vec![
            #[cfg(app_local_assets)]
            ("local_assets".into(), Value::Bool(self.static_dir.is_some())),
            #[cfg(app_raw_query)]
            ("raw_query".into(), Value::text(unsafe { std::ffi::CStr::from_ptr(app_query(req)) }.to_bytes().iter().copied().map(char::from).collect())),
            #[cfg(app_server_host)]
            ("server_host".into(), {
                let mut buf = [0 as c_char; 128];
                let len = unsafe { app_server_host(req, buf.as_mut_ptr(), buf.len()) };
                if len < 0 || len as usize >= buf.len() {return Err("OSError: cannot determine server address".into())}
                let address = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()) }.to_string_lossy();
                let (host, port) = address.rsplit_once(':').ok_or("OSError: invalid socket address")?;
                Value::Tuple(vec![Value::text(host.into()), Value::text(port.into())])
            }),
            #[cfg(app_get)]
            (
                "GET".into(),
                form::form_values(
                    unsafe { std::ffi::CStr::from_ptr(app_query(req)) }.to_bytes(),
                    media
                        .charset()
                        .map(|(_, enc)| enc)
                        .unwrap_or_else(form::default_encoding),
                ),
            ),
            #[cfg(app_body)]
            (
                "body".into(),
                match &body {
                    Value::Bytes(data)
                        if env!("DJANGO_APP_BODY_LIMIT")
                            .parse::<i64>()
                            .is_ok_and(|n| data.len() as i64 > n) =>
                    {
                        Value::None
                    }
                    _ => body,
                },
            ),
            #[cfg(app_files)]
            ("FILES".into(), match &post { Value::None | Value::Bool(false) => post.clone(), _ => files.finish() }),
            #[cfg(app_post)]
            ("POST".into(), post),
            #[cfg(app_content_type)]
            ("content_type".into(), Value::text(media.name.clone())),
            #[cfg(app_encoding)]
            (
                "encoding".into(),
                media
                    .charset()
                    .map_or(Value::None, |(s, _)| Value::text(s.into())),
            ),
            #[cfg(app_content_params)]
            (
                "content_params".into(),
                Value::dictionary(
                    media
                        .param_order
                        .iter()
                        .map(|key| (key.clone(), Value::text(media.params[key].clone())))
                        .collect(),
                ),
            ),
            #[cfg(app_accept)]
            ("accept".into(), form::choices(headers.get("accept").map(String::as_str))),
            #[cfg(app_headers)]
            ("headers".into(), Value::dictionary(headers.into_iter().map(|(k,v)| (k,Value::text(v))).collect())),
        ]));
        let result = self.handler.clone().user_call(&self.state, args)?;
        let Value::Tuple(fields) = result else {
            return Err("TypeError: invalid response".into());
        };
        let [Value::Int(status), Value::Bytes(reason), Value::Tuple(headers), payload, policy @ ..] =
            fields.as_slice()
        else {
            return Err("TypeError: invalid HTTP response fields".into());
        };
        let layers = match policy {
            [] => i32::MAX,
            [Value::Int(n)] => n.parse::<i32>().map_err(|_| "ValueError: invalid middleware depth")?,
            _ => return Err("TypeError: invalid response policy".into()),
        };
        let body: &[u8] = match payload {
            Value::Bytes(data) => data,
            #[cfg(app_local_assets)]
            Value::Str(name) => {
                use std::os::fd::AsRawFd;
                let root = self.static_dir.as_ref().ok_or("ValueError: local static folder missing")?;
                let name = CString::new(name.as_bytes()).map_err(|_| "ValueError: invalid static filename")?;
                unsafe { app_local_asset(req, root.as_raw_fd(), name.as_ptr(), layers) };
                return Ok(());
            }
            #[cfg(app_assets)]
            Value::Int(index) => {
                static ASSETS: &[&[u8]] = include!(env!("DJANGO_APP_ASSETS"));
                index.parse::<usize>().ok().and_then(|i| ASSETS.get(i)).copied().ok_or("ValueError: invalid asset index")?
            }
            _ => return Err("TypeError: invalid response body".into()),
        };
        let status = status
            .parse::<i32>()
            .ok()
            .filter(|s| (100..=599).contains(s))
            .ok_or("ValueError: invalid status")?;
        let reason =
            CString::new(reason.as_slice()).map_err(|_| "ValueError: invalid HTTP reason")?;
        for field in headers {
            let Value::Tuple(pair) = field else {
                return Err("TypeError: invalid HTTP header".into());
            };
            let [Value::Bytes(key), Value::Bytes(value)] = pair.as_slice() else {
                return Err("TypeError: invalid HTTP header".into());
            };
            let key =
                CString::new(key.as_slice()).map_err(|_| "ValueError: invalid HTTP header")?;
            let value =
                CString::new(value.as_slice()).map_err(|_| "ValueError: invalid HTTP header")?;
            if unsafe { app_add_header(req, key.as_ptr(), value.as_ptr()) } != 0 {
                return Err("ValueError: invalid HTTP header".into());
            }
        }
        unsafe { app_reply(req, status, reason.as_ptr(), body.as_ptr(), body.len(), layers) }
        Ok(())
    }
}
extern "C" fn http_request(
    context: *const c_void,
    req: *mut c_void,
    method: *const c_char,
    path: *const u8,
    length: usize,
) {
    let app = unsafe { &*context.cast::<HttpApplication>() };
    let method = unsafe { std::ffi::CStr::from_ptr(method) }
        .to_str()
        .unwrap_or("");
    let Ok(path) = std::str::from_utf8(unsafe { std::slice::from_raw_parts(path, length) }) else {
        unsafe { app_reply(req, 400, std::ptr::null(), std::ptr::null(), 0, i32::MAX) };
        return;
    };
    if let Err(error) = app.respond(req, method, path) {
        eprintln!("Application error: {error}");
        unsafe { app_internal_error(req) };
    }
}
#[cfg(app_syncdb)]
extern "C" {
    fn app_syncdb() -> std::ffi::c_int;
}

pub(super) fn serve() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("migrate") {
        if args.as_slice() != ["migrate", "--run-syncdb"] {
            eprintln!("usage: application migrate --run-syncdb");
            std::process::exit(2);
        }
        #[cfg(app_syncdb)]
        std::process::exit(unsafe { app_syncdb() });
        #[cfg(not(app_syncdb))]
        {
            eprintln!("Native syncdb requires a supported database, apps without migration files, and stock migration handling.");
            std::process::exit(1);
        }
    }
    let state = State::new();
    if let Err(error) = run(&state) {
        std::process::exit(error.exit_status(&state))
    }
    if args.as_slice() == ["--check-routes"] {
        state.run_exit_funcs();
        return;
    }
    let address = match args.as_slice() {
        [] => "127.0.0.1:8000",
        [address] => address,
        _ => {
            eprintln!("usage: application [IP:PORT]");
            std::process::exit(2)
        }
    };
    let address: std::net::SocketAddr = address.parse().unwrap_or_else(|_| {
        eprintln!("invalid listen address");
        std::process::exit(2)
    });
    let Some(handler) = state.get(HTTP_HANDLER) else {
        eprintln!("HTTP handler is uninitialized");
        std::process::exit(1);
    };
    #[cfg(app_local_assets)]
    let static_dir = std::env::var_os("DJANGO_STATIC_DIR").map(|path| {
        let dir = std::path::Path::new(&path);
        if dir.is_dir() {
            if let Ok(file) = std::fs::File::open(dir) {
                return file;
            }
        }
        eprintln!("DJANGO_STATIC_DIR must be a readable directory: {}", dir.display());
        std::process::exit(2);
    });
    let app = HttpApplication {
        state, handler,
        #[cfg(app_local_assets)]
        static_dir,
    };
    let host = CString::new(address.ip().to_string()).unwrap();
    let code = unsafe {
        app_listen(
            host.as_ptr(),
            address.port(),
            (&app as *const HttpApplication).cast(),
            http_request,
        )
    };
    app.state.run_exit_funcs();
    if code != 0 {
        std::process::exit(1)
    }
}
