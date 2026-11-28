use std::time::Duration;

use super::{call_time, summary_time};

#[test]
fn summary_time_shows_seconds_under_a_minute() {
    assert_eq!(summary_time(Duration::from_millis(48_900)), "48s");
}

#[test]
fn summary_time_shows_minutes_and_two_digit_seconds() {
    assert_eq!(summary_time(Duration::from_secs(125)), "2m05s");
}

#[test]
fn call_time_shows_tenths_under_a_minute() {
    assert_eq!(call_time(Duration::from_millis(1_250)), "1.2s");
}

#[test]
fn call_time_shows_minutes_from_a_minute() {
    assert_eq!(call_time(Duration::from_secs(61)), "1m01s");
}
