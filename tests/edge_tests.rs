use upfmt::{format_duration, split_duration};

#[test]
fn zero_seconds_is_seconds() {
    assert_eq!(format_duration(0), "0s");
}

#[test]
fn exactly_one_day() {
    assert_eq!(split_duration(86_400), (1, 0, 0, 0));
    assert_eq!(format_duration(86_400), "1d 0h 0m");
}

#[test]
fn just_under_a_minute() {
    assert_eq!(format_duration(59), "59s");
}
