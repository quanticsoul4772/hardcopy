//! Times: RFC 3339 UTC with milliseconds for storage, local time for display.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use std::time::SystemTime;

/// `t` as RFC 3339 UTC with milliseconds, for example `2026-11-11T00:43:50.037Z`.
///
/// # Errors
/// Fails only when `t` is outside the range jiff can represent.
pub fn rfc3339_utc(t: SystemTime) -> Result<String, jiff::Error> {
    let ts = Timestamp::try_from(t)?;
    Ok(format!(
        "{}.{:03}Z",
        ts.strftime("%Y-%m-%dT%H:%M:%S"),
        ts.subsec_millisecond()
    ))
}

/// The current time as RFC 3339 UTC with milliseconds.
///
/// # Errors
/// Fails only when the system clock is outside the range jiff can represent.
pub fn now() -> Result<String, jiff::Error> {
    rfc3339_utc(SystemTime::now())
}

/// A stored RFC 3339 time shown as `YYYY-MM-DD HH:MM:SS` in `tz`.
#[must_use]
pub fn display_in(stored: &str, tz: &TimeZone) -> Option<String> {
    let ts: Timestamp = stored.parse().ok()?;
    Some(
        ts.to_zoned(tz.clone())
            .strftime("%Y-%m-%d %H:%M:%S")
            .to_string(),
    )
}

/// A stored RFC 3339 time shown in the system's local time zone.
#[must_use]
pub fn display_local(stored: &str) -> Option<String> {
    display_in(stored, &TimeZone::system())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn formats_utc_rfc3339_with_milliseconds() {
        let t = UNIX_EPOCH + Duration::from_millis(1_794_357_830_037);
        assert_eq!(rfc3339_utc(t).expect("format"), "2026-11-11T00:43:50.037Z");
    }

    #[test]
    fn local_display_follows_daylight_saving() {
        let tz = jiff::tz::TimeZone::get("America/New_York").expect("time zone");
        assert_eq!(
            display_in("2026-03-08T06:30:00.000Z", &tz).as_deref(),
            Some("2026-03-08 01:30:00")
        );
        assert_eq!(
            display_in("2026-03-08T07:30:00.000Z", &tz).as_deref(),
            Some("2026-03-08 03:30:00")
        );
    }

    #[test]
    fn local_display_rejects_garbage() {
        let tz = jiff::tz::TimeZone::UTC;
        assert_eq!(display_in("not a time", &tz), None);
    }
}
