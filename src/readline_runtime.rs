mod native_readline {
    use super::*;
    use std::ffi::{c_char, c_int, CStr, CString};

    #[link(name = "readline", kind = "static")]
    #[link(name = "tinfo", kind = "static")]
    extern "C" {
        fn rl_initialize() -> c_int;
        fn rl_parse_and_bind(line: *mut c_char) -> c_int;
        fn rl_insert_text(line: *const c_char) -> c_int;
        static rl_line_buffer: *const c_char;
        static mut rl_completer_word_break_characters: *const c_char;
    }

    // Readline retains the delimiter pointer beyond the call that sets it.
    thread_local! {
        static DELIMS: std::cell::RefCell<CString> = std::cell::RefCell::new(
            CString::new(" \t\n`~!@#$%^&*()-=+[{]}\\|;:'\",<>/?").unwrap()
        );
    }

    pub(super) fn call(slot: &str, state: &State, args: CallArgs) -> Result<Value, PyError> {
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| unsafe {
            rl_initialize();
            DELIMS.with(|s| rl_completer_word_break_characters = s.borrow().as_ptr());
        });
        let op = slot.trim_start_matches("@readline.");
        if !args.keywords.is_empty() {
            return Err(format!("TypeError: readline.{op}() takes no keyword arguments").into());
        }
        match (op, args.pos.as_slice()) {
            ("get_completer", []) => Ok(state.get("@readline:completer").unwrap_or(Value::None)),
            ("set_completer", [] | [Value::None]) => {
                state.insert("@readline:completer".into(), Value::None);
                Ok(Value::None)
            }
            ("set_completer", [func]) if func.callable() => {
                state.insert("@readline:completer".into(), func.clone());
                Ok(Value::None)
            }
            ("set_completer", [_]) => {
                Err("TypeError: set_completer(func): argument not callable".into())
            }
            ("get_line_buffer", []) => unsafe {
                let s = if rl_line_buffer.is_null() {
                    ""
                } else {
                    CStr::from_ptr(rl_line_buffer)
                        .to_str()
                        .map_err(|_| "UnicodeError: invalid readline buffer")?
                };
                Ok(Value::text(s.to_owned()))
            },
            ("get_completer_delims", []) => {
                DELIMS.with(|s| Ok(Value::text(s.borrow().to_str().unwrap().to_owned())))
            }
            ("insert_text" | "parse_and_bind" | "set_completer_delims", [Value::Str(s)]) => {
                let s = CString::new(s.as_bytes())
                    .map_err(|_| "ValueError: embedded null character")?;
                match op {
                    "parse_and_bind" => {
                        let mut data = s.into_bytes_with_nul();
                        unsafe {
                            rl_parse_and_bind(data.as_mut_ptr().cast());
                        }
                    }
                    "insert_text" => unsafe {
                        rl_insert_text(s.as_ptr());
                    },
                    _ => DELIMS.with(|d| {
                        *d.borrow_mut() = s;
                        unsafe {
                            rl_completer_word_break_characters = d.borrow().as_ptr();
                        }
                    }),
                };
                Ok(Value::None)
            }
            ("insert_text" | "parse_and_bind" | "set_completer_delims", [_]) => {
                Err("TypeError: bad argument type for built-in operation".into())
            }
            _ => Err(format!("TypeError: invalid arguments for readline.{op}").into()),
        }
    }
}
