//! The computer's time zone as a test stands in for it, as shipped: none.

use jiff::tz::TimeZone;

/// The zone a test put in place of the computer's: none in the program.
pub(crate) fn stand_in() -> Option<TimeZone> {
    None
}
