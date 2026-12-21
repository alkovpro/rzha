const DAY_US: i128 = 86_400_000_000;
impl Value {
    fn checked_delta(us: i128) -> Result<Self, String> {
        if !(-999999999..=999999999).contains(&us.div_euclid(DAY_US)) {
            return Err("OverflowError: timedelta out of range".into());
        }
        Ok(Self::Delta(us))
    }
    fn duration(parts: Vec<(&str, Self)>) -> Result<Self, String> {
        // Sum in decimal so large positive and negative components can cancel.
        let mut us = Self::Int("0".into());
        for (unit, value) in parts {
            let factor = match unit {
                "days" => DAY_US,
                "weeks" => 7 * DAY_US,
                "hours" => 3_600_000_000,
                "minutes" => 60_000_000,
                "seconds" => 1_000_000,
                "milliseconds" => 1_000,
                "microseconds" => 1,
                _ => unreachable!(),
            };
            if matches!(value, Self::Float(_)) {
                return Err("UnsupportedOperation: fractional duration input".into());
            }
            us = us.add(value.integer_op("*", &Self::Int(factor.to_string()))?)?;
        }
        Self::checked_delta(
            us.number()
                .unwrap()
                .parse()
                .map_err(|_| "OverflowError: timedelta out of range")?,
        )
    }
    fn duration_op(&self, op: &str, other: &Self) -> Result<Self, String> {
        if let (Self::Delta(a), Self::Delta(b)) = (self, other) {
            if !matches!(op, "%" | "//" | "divmod") {
                return Err("TypeError: invalid duration operator".into());
            }
            let (q, r) = integer_divmod(&a.to_string(), &b.to_string())?;
            let remainder = Self::checked_delta(r.parse().unwrap())?;
            return Ok(match op {
                "//" => Self::Int(q),
                "%" => remainder,
                _ => Self::Tuple(vec![Self::Int(q), remainder]),
            });
        }
        let (us, n) = match (self, other) {
            (Self::Delta(us), n) => (us, n),
            (n, Self::Delta(us)) if op == "*" => (us, n),
            _ => return Err("TypeError: invalid duration operation".into()),
        };
        if !matches!(op, "*" | "//") {
            return Err("TypeError: invalid duration operation".into());
        }
        if n.number().is_none() {
            return Err("UnsupportedOperation: duration operation requires integer operand".into());
        }
        let result = Self::Int(us.to_string()).integer_op(op, n)?;
        Self::checked_delta(
            result
                .number()
                .unwrap()
                .parse()
                .map_err(|_| "OverflowError: timedelta out of range")?,
        )
    }
}
fn display_delta(us: i128, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let days = us.div_euclid(DAY_US);
    let sub = us.rem_euclid(DAY_US);
    if days != 0 {
        write!(f, "{days} day{}, ", if days.abs() == 1 { "" } else { "s" })?;
    }
    write!(
        f,
        "{}:{:02}:{:02}",
        sub / 3_600_000_000,
        sub / 60_000_000 % 60,
        sub / 1_000_000 % 60
    )?;
    if sub % 1_000_000 != 0 {
        write!(f, ".{:06}", sub % 1_000_000)?;
    }
    Ok(())
}
