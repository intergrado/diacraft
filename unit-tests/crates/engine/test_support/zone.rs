//! The computer's time zone as a test stands in for it, on the test's own thread.

use std::cell::RefCell;

use jiff::tz::TimeZone;

thread_local! {
    static STAND_IN: RefCell<Option<TimeZone>> = const { RefCell::new(None) };
}

/// Puts `zone` in place of the computer's time zone for this thread (`None` takes it away), as a browser names another offset than the machine's.
pub fn set_computer_zone(zone: Option<TimeZone>) {
    STAND_IN.with(|held| *held.borrow_mut() = zone);
}

/// The zone [`set_computer_zone`] put in place.
pub(crate) fn stand_in() -> Option<TimeZone> {
    STAND_IN.with(|held| held.borrow().clone())
}
