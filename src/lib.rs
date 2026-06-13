//! Core helpers for turning raw uptime seconds into a compact, readable
//! duration string. Everything here is pure std and easy to unit test.

use std::fmt;
use std::io::{self, BufRead};

/// Errors that can happen while reading a seconds value from text.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The input was empty or only whitespace.
    Empty,
    /// The input contained something that is not a digit.
    NotANumber(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "no seconds value provided"),
            ParseError::NotANumber(value) => write!(f, "not a whole number: {value}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Split a number of seconds into days, hours, minutes and leftover seconds.
pub fn split_duration(total_seconds: u64) -> (u64, u64, u64, u64) {
    let days = total_seconds / 86_400;
    let rest = total_seconds % 86_400;
    let hours = rest / 3_600;
    let rest = rest % 3_600;
    let minutes = rest / 60;
    let seconds = rest % 60;
    (days, hours, minutes, seconds)
}

/// Render seconds as `Xd Yh Zm`, dropping zero units at the front.
///
/// Values below one minute are shown as plain seconds so a short uptime
/// does not collapse into a bare `0m`.
pub fn format_duration(total_seconds: u64) -> String {
    let (days, hours, minutes, seconds) = split_duration(total_seconds);
    if days == 0 && hours == 0 && minutes == 0 {
        return format!("{seconds}s");
    }

    let mut parts: Vec<String> = Vec::new();
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if days > 0 || hours > 0 {
        parts.push(format!("{hours}h"));
    }
    parts.push(format!("{minutes}m"));
    parts.join(" ")
}

/// Parse a whole number of seconds from a trimmed string.
pub fn parse_seconds(input: &str) -> Result<u64, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    trimmed
        .parse::<u64>()
        .map_err(|_| ParseError::NotANumber(trimmed.to_string()))
}

/// Read the first column of a `/proc/uptime` style line.
///
/// The kernel writes something like `93784.12 4567.89`; only the first
/// field matters here and the fractional part is truncated.
pub fn read_uptime<R: BufRead>(mut reader: R) -> io::Result<u64> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let first = line.split_whitespace().next().unwrap_or("0");
    Ok(first.parse::<f64>().unwrap_or(0.0) as u64)
}
