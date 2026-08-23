//! Parsing for human friendly timeout strings such as `5s`, `250ms` or `1m30s`.

use std::fmt;
use std::time::Duration;

/// Describes why a timeout string could not be turned into a [`Duration`].
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    input: String,
    reason: &'static str,
}

impl ParseError {
    fn new(input: &str, reason: &'static str) -> Self {
        Self {
            input: input.to_string(),
            reason,
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid timeout {:?}: {}", self.input, self.reason)
    }
}

impl std::error::Error for ParseError {}

/// Parse a compound timeout into a [`Duration`].
///
/// Units may be combined, so `1m30s` is ninety seconds. Supported units are
/// `ms`, `s`, `m` and `h`; every number needs a unit and the total must fit in
/// a `u64` millisecond count.
pub fn parse(input: &str) -> Result<Duration, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::new(input, "timeout is empty"));
    }
    let mut total: u64 = 0;
    let mut digits = String::new();
    let mut unit = String::new();
    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            if !unit.is_empty() {
                total = add(total, &digits, &unit, input)?;
                digits.clear();
                unit.clear();
            }
            digits.push(ch);
        } else if ch.is_ascii_alphabetic() {
            if digits.is_empty() {
                return Err(ParseError::new(input, "unit without a number"));
            }
            unit.push(ch);
        } else {
            return Err(ParseError::new(input, "unexpected character"));
        }
    }
    if digits.is_empty() || unit.is_empty() {
        return Err(ParseError::new(input, "number without a unit"));
    }
    total = add(total, &digits, &unit, input)?;
    Ok(Duration::from_millis(total))
}

fn add(total: u64, digits: &str, unit: &str, input: &str) -> Result<u64, ParseError> {
    let value: u64 = digits
        .parse()
        .map_err(|_| ParseError::new(input, "number is too large"))?;
    let scale = match unit {
        "ms" => 1,
        "s" => 1_000,
        "m" => 60_000,
        "h" => 3_600_000,
        _ => return Err(ParseError::new(input, "unsupported unit")),
    };
    let millis = value
        .checked_mul(scale)
        .ok_or_else(|| ParseError::new(input, "timeout is too large"))?;
    total
        .checked_add(millis)
        .ok_or_else(|| ParseError::new(input, "timeout is too large"))
}
