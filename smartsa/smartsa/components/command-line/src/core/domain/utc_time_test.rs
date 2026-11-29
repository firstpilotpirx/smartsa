use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::UtcTime;

fn at(unix_seconds: u64) -> UtcTime {
    UtcTime { unix_seconds }
}

#[test]
fn the_epoch_is_the_first_of_january_1970() {
    assert_eq!(at(0).rfc3339(), "1970-01-01T00:00:00Z");
    assert_eq!(at(0).month_file(), "1970-01.jsonl");
}

#[test]
fn a_leap_day_keeps_its_date_and_month() {
    let leap_day_end = at(1_709_251_199);
    assert_eq!(leap_day_end.rfc3339(), "2024-02-29T23:59:59Z");
    assert_eq!(leap_day_end.month_file(), "2024-02.jsonl");
}

#[test]
fn the_second_after_a_leap_day_is_the_first_of_march() {
    assert_eq!(at(1_709_251_200).rfc3339(), "2024-03-01T00:00:00Z");
    assert_eq!(at(1_709_251_200).month_file(), "2024-03.jsonl");
}

#[test]
fn a_year_boundary_changes_the_month_file() {
    assert_eq!(at(946_684_799).rfc3339(), "1999-12-31T23:59:59Z");
    assert_eq!(at(946_684_799).month_file(), "1999-12.jsonl");
    assert_eq!(at(946_684_800).rfc3339(), "2000-01-01T00:00:00Z");
    assert_eq!(at(946_684_800).month_file(), "2000-01.jsonl");
}

#[test]
fn a_system_time_drops_the_part_of_a_second() {
    let time = UNIX_EPOCH + Duration::from_millis(1_709_251_199_750);
    assert_eq!(UtcTime::from_system_time(time), at(1_709_251_199));
}

#[test]
fn a_system_time_before_1970_is_the_epoch() {
    let time = UNIX_EPOCH - Duration::from_secs(10);
    assert_eq!(UtcTime::from_system_time(time), at(0));
    assert!(UtcTime::from_system_time(SystemTime::now()) > at(0));
}
