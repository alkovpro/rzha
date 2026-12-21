// CPython 3.11 bytecode metadata used by dis; this computes stack sizes only.
fn stack_effect(state: &State, args: CallArgs) -> Result<Value, PyError> {
    let [opcode, rest @ ..] = args.pos.as_slice() else {
        return Err("TypeError: stack_effect requires an opcode".into());
    };
    if rest.len() > 1 || args.keywords.iter().any(|(k, _)| k != "jump") {
        return Err("TypeError: invalid arguments to stack_effect".into());
    }
    let as_long = |v: &Value| -> Result<i64, PyError> {
        let converted;
        let digits = if let Some(n) = v.number() {
            n
        } else {
            converted = v.integer_method("__index__", state)?.ok_or_else(|| {
                format!(
                    "TypeError: '{}' object cannot be interpreted as an integer",
                    v.type_name()
                )
            })?;
            converted.number().unwrap()
        };
        Ok(digits
            .parse()
            .map_err(|_| "OverflowError: Python int too large to convert to C long")?)
    };
    let code = i32::try_from(as_long(opcode)?)
        .map_err(|_| "OverflowError: Python int too large to convert to C int")?;
    let operand =
        match rest.first() {
            None | Some(Value::None) if code >= HAVE_ARGUMENT => {
                return Err(
                    "ValueError: stack_effect: opcode requires oparg but oparg was not specified"
                        .into(),
                )
            }
            None | Some(Value::None) => 0,
            Some(_) if code < HAVE_ARGUMENT => return Err(
                "ValueError: stack_effect: opcode does not permit oparg but oparg was specified"
                    .into(),
            ),
            Some(value) => as_long(value)? as i32,
        };
    let branch = match args.keywords.first().map(|(_, v)| v) {
        None | Some(Value::None) => 0,
        Some(Value::Bool(false)) => 1,
        Some(Value::Bool(true)) => 2,
        _ => return Err("ValueError: stack_effect: jump must be False, True or None".into()),
    };
    let idx = STACK_EFFECTS
        .binary_search_by_key(&code, |v| v.0)
        .map_err(|_| "ValueError: invalid opcode or oparg")?;
    let (_, name, effects) = STACK_EFFECTS[idx];
    let result = match name {
        "UNPACK_SEQUENCE" => operand.wrapping_sub(1),
        "UNPACK_EX" => (operand & 255) + (operand >> 8),
        "BUILD_TUPLE" | "BUILD_LIST" | "BUILD_SET" | "BUILD_STRING" => 1i32.wrapping_sub(operand),
        "BUILD_MAP" => 1i32.wrapping_sub(operand.wrapping_mul(2)),
        "LOAD_GLOBAL" => 1 + (operand & 1),
        "RAISE_VARARGS" | "BUILD_CONST_KEY_MAP" | "PRECALL" => operand.wrapping_neg(),
        "MAKE_FUNCTION" => -((operand & 15).count_ones() as i32),
        "BUILD_SLICE" => {
            if operand == 3 {
                -2
            } else {
                -1
            }
        }
        "CALL_FUNCTION_EX" => -2 - (operand & 1),
        "FORMAT_VALUE" => -((operand >> 2) & 1),
        _ => effects[branch],
    };
    if result == i32::MAX {
        return Err("ValueError: invalid opcode or oparg".into());
    }
    Ok(Value::Int(result.to_string()))
}
