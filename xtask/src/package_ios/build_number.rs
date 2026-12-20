//! The build number (`CURRENT_PROJECT_VERSION`, `CFBundleVersion`) of a
//! signed build: the UTC time as `YYYY.MMDD.HHMM`, so every upload to App
//! Store Connect is higher than the last, whichever workflow made it.
//! Written as whole numbers without leading zeros (`2026.1220.405` at
//! 04:05), as Apple reads each part as one.

use std::time::{SystemTime, UNIX_EPOCH};

/// The build number for now.
pub(crate) fn now() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    at(seconds)
}

/// The build number for a time in seconds since 1970 (UTC).
fn at(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let minutes = (seconds % 86_400) / 60;
    let (year, month, day) = civil(days);
    format!(
        "{year}.{}.{}",
        month * 100 + day,
        (minutes / 60) * 100 + minutes % 60
    )
}

/// Year, month and day of a day counted from 1970-01-01, by Howard Hinnant's
/// `civil_from_days` (the Gregorian calendar in 400-year eras).
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests;
