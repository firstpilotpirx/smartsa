use std::time::Duration;

/// A duration for the summary: `48s` under a minute, else `2m05s`.
#[must_use]
pub fn summary_time(duration: Duration) -> String {
    let secs = duration.as_secs();
    if secs < 60 {
        format!("{secs}s")
    } else {
        format!("{}m{:02}s", secs / 60, secs % 60)
    }
}

/// A duration of one call: `1.2s` under a minute, else `2m05s`.
#[must_use]
pub fn call_time(duration: Duration) -> String {
    if duration.as_secs() < 60 {
        let tenths = duration.as_millis() / 100;
        format!("{}.{}s", tenths / 10, tenths % 10)
    } else {
        summary_time(duration)
    }
}

#[cfg(test)]
#[path = "durations_test.rs"]
mod durations_test;
