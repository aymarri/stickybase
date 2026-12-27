//! The date and time on this computer.

use time::OffsetDateTime;

pub struct Now {
    /// Since 1970, for measuring how long ago something was.
    pub seconds: i64,
    /// Like 2026-12-27, in this computer's time zone.
    pub day: String,
    /// Like 140509.
    pub time: String,
}

pub fn now() -> Now {
    // Linux can't always tell the time zone, and is only used for testing.
    let at = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    Now {
        seconds: at.unix_timestamp(),
        day: format!(
            "{:04}-{:02}-{:02}",
            at.year(),
            u8::from(at.month()),
            at.day()
        ),
        time: format!("{:02}{:02}{:02}", at.hour(), at.minute(), at.second()),
    }
}
