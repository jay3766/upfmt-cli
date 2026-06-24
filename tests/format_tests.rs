use std::io::Cursor;

use upfmt::{format_duration, parse_seconds, read_uptime, split_duration, ParseError};

#[test]
fn splits_known_value() {
    assert_eq!(split_duration(93_784), (1, 2, 3, 4));
}

#[test]
fn formats_full_days() {
    assert_eq!(format_duration(93_784), "1d 2h 3m");
}

#[test]
fn formats_under_a_minute() {
    assert_eq!(format_duration(45), "45s");
}

#[test]
fn formats_hours_only() {
    assert_eq!(format_duration(3_600), "1h 0m");
}

#[test]
fn rejects_empty_input() {
    assert_eq!(parse_seconds("   "), Err(ParseError::Empty));
}

#[test]
fn rejects_words() {
    assert!(matches!(parse_seconds("soon"), Err(ParseError::NotANumber(_))));
}

#[test]
fn reads_first_column_of_proc_line() {
    let reader = Cursor::new("93784.12 4567.89\n");
    assert_eq!(read_uptime(reader).unwrap(), 93_784);
}

#[test]
fn trims_surrounding_whitespace() {
    assert_eq!(parse_seconds(" 42 "), Ok(42));
}
