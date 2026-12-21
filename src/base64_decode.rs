fn base64_decode(input: &[u8], strict: bool, excess: bool) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut digits = 0;
    let mut pads = 0;
    let mut padding_started = false;
    let mut carrier = 0u8;
    for (i, &c) in input.iter().enumerate() {
        let pos = digits % 4;
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                if strict && i == 0 {
                    return Err("Leading padding not allowed".into());
                }
                if strict && excess && pos == 0 {
                    return Err("Excess padding not allowed".into());
                }
                padding_started = true;
                if pos >= 2 {
                    pads += 1;
                    if pos + pads >= 4 {
                        if strict && i + 1 != input.len() {
                            return Err("Excess data after padding".into());
                        }
                        return Ok(out);
                    }
                }
                continue;
            }
            _ if strict => return Err("Only base64 data is allowed".into()),
            _ => continue,
        };
        if strict && padding_started {
            return Err("Discontinuous padding not allowed".into());
        }
        pads = 0;
        match pos {
            0 => carrier = value << 2,
            1 => {
                out.push(carrier | value >> 4);
                carrier = value << 4;
            }
            2 => {
                out.push(carrier | value >> 2);
                carrier = value << 6;
            }
            _ => out.push(carrier | value),
        }
        digits += 1;
    }
    match digits%4{
        0=>Ok(out),
        1=>Err(format!("Invalid base64-encoded string: number of data characters ({digits}) cannot be 1 more than a multiple of 4")),
        _=>Err("Incorrect padding".into())
    }
}
