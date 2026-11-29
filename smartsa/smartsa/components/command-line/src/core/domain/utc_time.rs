use std::time::SystemTime;

/// A moment in UTC, to the second: the run's start time of the stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct UtcTime {
    /// Seconds since 1970-01-01T00:00:00Z.
    pub unix_seconds: u64,
}

impl UtcTime {
    /// The moment `time` names; a time before 1970 is 1970-01-01.
    #[must_use]
    pub fn from_system_time(time: SystemTime) -> Self {
        Self {
            unix_seconds: time
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
        }
    }

    /// The moment as RFC 3339 in UTC: `2024-02-29T23:59:59Z`.
    #[must_use]
    pub fn rfc3339(self) -> String {
        let (year, month, day) = self.date();
        let seconds = self.unix_seconds % SECONDS_PER_DAY;
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    }

    /// The stats file of the moment's month: `2024-02.jsonl`.
    #[must_use]
    pub fn month_file(self) -> String {
        let (year, month, _) = self.date();
        format!("{year:04}-{month:02}.jsonl")
    }

    /// The civil date (year, month, day) of the moment, by Howard Hinnant's
    /// civil-from-days, for days on or after 1970-01-01.
    fn date(self) -> (u64, u64, u64) {
        let days = self.unix_seconds / SECONDS_PER_DAY + 719_468;
        let era = days / 146_097;
        let day_of_era = days % 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        let year = year_of_era + era * 400 + u64::from(month <= 2);
        (year, month, day)
    }
}

const SECONDS_PER_DAY: u64 = 86_400;

#[cfg(test)]
#[path = "utc_time_test.rs"]
mod utc_time_test;
