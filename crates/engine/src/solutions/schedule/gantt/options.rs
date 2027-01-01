//! The chart's options (the frame's `User` rows) as a call or the dialog gives them.

use super::super::dates;
use super::Unit;
use jiff::civil::Date;

/// The chart's options (the frame's `User` rows) as a call or the dialog gives them.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub start: Date,
    pub end: Date,
    /// Monday to Sunday.
    pub working: [bool; 7],
    pub day_start: f64,
    pub day_end: f64,
    pub primary: Unit,
    pub secondary: Unit,
    /// The unit a duration is written in (days or weeks).
    pub duration: Unit,
}

impl Options {
    /// The defaults (the frame's M12): working days Monday to Friday, 8 to 16 hours, from `today` to two weeks on, in days and weeks.
    pub fn defaults(today: Date) -> Options {
        Options {
            start: today,
            end: dates::add_days(today, 14).unwrap_or(today),
            working: [true, true, true, true, true, false, false],
            day_start: 8.0,
            day_end: 16.0,
            primary: Unit::Days,
            secondary: Unit::Weeks,
            duration: Unit::Days,
        }
    }
}

/// The working days of `User.WorkingDays` (`0;1;1;1;1;1;0`, Sunday first): Monday to Sunday.
pub(super) fn working_days(text: &str) -> Option<[bool; 7]> {
    let flags: Vec<bool> = text.split(';').map(str::trim).filter(|t| !t.is_empty()).map(|t| t != "0").collect();
    let sunday_first: [bool; 7] = flags.get(..7)?.try_into().ok()?;
    let mut out = [false; 7];
    for (k, on) in sunday_first.iter().enumerate() {
        if let Some(slot) = out.get_mut((k + 6) % 7) {
            *slot = *on;
        }
    }
    Some(out)
}

/// `User.WorkingDays`'s text of the working days Monday to Sunday.
pub(super) fn working_text(working: &[bool; 7]) -> String {
    let mut out = Vec::with_capacity(7);
    for k in 0..7 {
        let on = working.get((k + 6) % 7).copied().unwrap_or(false);
        out.push(if on { "1" } else { "0" });
    }
    out.join(";")
}
