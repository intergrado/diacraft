//! Local time: the computer's own time zone, and the offset from UTC that a zone holds at a moment.

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// A moment of a session's clock in the session's zone.
#[derive(Clone, Debug)]
pub struct Now {
    /// Seconds since 1970 (UTC).
    pub unix: i64,
    /// Seconds east of UTC that the zone holds at that moment, so that summer time is right.
    pub utc_offset: i32,
    /// The zone itself, which places other moments, such as a document's dates.
    pub zone: TimeZone,
}

/// The computer's time zone: the system's, or UTC when the system names none that jiff can read.
pub fn zone() -> TimeZone {
    crate::test_support::zone::stand_in().unwrap_or_else(computer_zone)
}

/// Seconds east of UTC that `zone` holds at `unix` seconds since 1970; 0 for a moment outside the calendar.
pub(crate) fn offset_at(zone: &TimeZone, unix: i64) -> i32 {
    Timestamp::from_second(unix).map_or(0, |at| zone.to_offset(at).seconds())
}

#[cfg(not(target_arch = "wasm32"))]
fn computer_zone() -> TimeZone {
    TimeZone::system()
}

/// The browser's offset from UTC now: the web build carries no zone database. UTC if the browser gives none.
#[cfg(target_arch = "wasm32")]
#[expect(clippy::cast_possible_truncation, reason = "a time-zone offset in seconds is within plus or minus 14 hours")]
fn computer_zone() -> TimeZone {
    // `getTimezoneOffset` is in minutes west of UTC.
    let minutes = js_sys::Date::new_0().get_timezone_offset();
    let east = -minutes * 60.0;
    if !(east.is_finite() && east.abs() <= 86_400.0) {
        return TimeZone::UTC;
    }
    // A finite value of at most a day of seconds.
    let seconds = east.round() as i32;
    jiff::tz::Offset::from_seconds(seconds).map_or(TimeZone::UTC, TimeZone::fixed)
}
