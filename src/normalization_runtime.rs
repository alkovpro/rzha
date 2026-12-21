// Canonical ordering and composition per UAX #15. The sparse mappings are
// generated from the selected target at build time. Hangul uses its regular
// syllable layout (19 initial consonants, 21 vowels, 28 final positions).
fn combining_class(c: char) -> u8 {
    CCC.binary_search_by_key(&(c as u32), |p| p.0)
        .ok()
        .map_or(0, |i| CCC[i].1)
}

fn decompose_scalar(c: char, compat: bool, output: &mut Vec<char>) {
    let cp = c as u32;
    if (0xac00..0xac00 + 11172).contains(&cp) {
        let index = cp - 0xac00;
        output.push(char::from_u32(0x1100 + index / 588).unwrap());
        output.push(char::from_u32(0x1161 + index % 588 / 28).unwrap());
        if index % 28 != 0 {
            output.push(char::from_u32(0x11a7 + index % 28).unwrap());
        }
        return;
    }
    let lookup = |table: &[(u32, &'static str)]| {
        table
            .binary_search_by_key(&cp, |p| p.0)
            .ok()
            .map(|i| table[i].1)
    };
    if let Some(mapped) = compat
        .then(|| lookup(COMPAT_DECOMP))
        .flatten()
        .or_else(|| lookup(CANON_DECOMP))
    {
        output.extend(mapped.chars());
    } else {
        output.push(c);
    }
}

fn compose_pair(left: char, right: char) -> Option<char> {
    let (a, b) = (left as u32, right as u32);
    let cp = if (0x1100..0x1113).contains(&a) && (0x1161..0x1176).contains(&b) {
        0xac00 + ((a - 0x1100) * 21 + b - 0x1161) * 28
    } else if (0xac00..0xac00 + 11172).contains(&a)
        && (a - 0xac00) % 28 == 0
        && (0x11a8..0x11c3).contains(&b)
    {
        a + b - 0x11a7
    } else {
        let i = COMPOSE.binary_search_by_key(&(a, b), |p| p.0).ok()?;
        COMPOSE[i].1
    };
    char::from_u32(cp)
}

fn unicode_normalize(args: CallArgs) -> Result<Value, PyError> {
    let args = args.bind(&["form", "unistr"], 2, 2, vec![None, None], false, false)?;
    let form = string_value(&args[0])?;
    let input = string_value(&args[1])?;
    if input.is_empty() {
        return Ok(args[1].clone());
    }
    let (compat, compose) = match form {
        "NFD" => (false, false),
        "NFKD" => (true, false),
        "NFC" => (false, true),
        "NFKC" => (true, true),
        _ => return Err("ValueError: invalid normalization form".into()),
    };
    if input.is_ascii() {
        return Ok(args[1].clone());
    }
    let mut chars = Vec::new();
    for c in input.chars() {
        decompose_scalar(c, compat, &mut chars);
    }
    for marks in chars.split_mut(|c| combining_class(*c) == 0) {
        marks.sort_by_key(|c| combining_class(*c));
    }
    if !compose {
        return Ok(Value::text(chars.into_iter().collect()));
    }
    let mut result = Vec::with_capacity(chars.len());
    let mut starter: Option<usize> = None;
    let mut previous = 0;
    for c in chars {
        let class = combining_class(c);
        if previous == 0 || previous < class {
            if let Some((i, joined)) =
                starter.and_then(|i| compose_pair(result[i], c).map(|j| (i, j)))
            {
                result[i] = joined;
                continue;
            }
        }
        if class == 0 {
            starter = Some(result.len());
        }
        result.push(c);
        previous = class;
    }
    Ok(Value::text(result.into_iter().collect()))
}
