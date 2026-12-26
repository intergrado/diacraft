//! A date with a time: read with any zone or with none, which is UTC, and written in UTC.

use jiff::SignedDuration;
use jiff::civil::DateTime;

use crate::number::trimmed;

/// The furthest a zone is from UTC, in minutes.
const FURTHEST_ZONE: i64 = 14 * 60;

/// The date and time `text` says, in UTC. `None` for a text that is none, for a year past 9999 and for a second with more than nine decimals.
pub fn read(text: &str) -> Option<DateTime> {
    let (date, time) = trimmed(text).split_once('T')?;
    let (rest, day) = date.rsplit_once('-')?;
    let (year, month) = rest.rsplit_once('-')?;
    let (sign, digits) = year.strip_prefix('-').map_or((1, year), |digits| (-1, digits));
    if digits.len() < 4 {
        return None;
    }
    let year = i16::try_from(field(digits)?.checked_mul(sign)?).ok()?;
    let (clock, zone) = zoned(time)?;
    let (clock, decimals) = clock.split_once('.').map_or((clock, None), |(clock, decimals)| (clock, Some(decimals)));
    let mut clock = clock.split(':');
    let (hour, minute, second) = (two(clock.next()?)?, two(clock.next()?)?, two(clock.next()?)?);
    if clock.next().is_some() {
        return None;
    }
    let nanoseconds = decimals.map_or(Some(0), nanoseconds)?;
    // The end of a day may be written as its hour 24.
    let (hour, later) =
        if (hour, minute, second, nanoseconds) == (24, 0, 0, 0) { (0, SignedDuration::from_hours(24)) } else { (hour, SignedDuration::ZERO) };
    let at = DateTime::new(year, two(month)?, two(day)?, hour, minute, second, nanoseconds).ok()?;
    at.checked_add(later).ok()?.checked_sub(SignedDuration::from_mins(zone)).ok()
}

/// `at`, which is in UTC, with a `Z`.
pub fn write(at: DateTime) -> String {
    let sign = if at.year() < 0 { "-" } else { "" };
    let decimals = format!("{:09}", at.subsec_nanosecond());
    let decimals = decimals.trim_end_matches('0');
    let point = if decimals.is_empty() { "" } else { "." };
    format!(
        "{sign}{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{point}{decimals}Z",
        at.year().unsigned_abs(),
        at.month(),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    )
}

/// The time of day without its zone, and how many minutes the zone is before UTC.
fn zoned(time: &str) -> Option<(&str, i64)> {
    if let Some(clock) = time.strip_suffix('Z') {
        return Some((clock, 0));
    }
    let Some(at) = time.rfind(['+', '-']) else { return Some((time, 0)) };
    let (clock, zone) = time.split_at_checked(at)?;
    let sign = if zone.starts_with('-') { -1 } else { 1 };
    let (hours, minutes) = zone.get(1..)?.split_once(':')?;
    let (hours, minutes) = (i64::from(two(hours)?), i64::from(two(minutes)?));
    let far = hours * 60 + minutes;
    (minutes < 60 && far <= FURTHEST_ZONE).then_some((clock, sign * far))
}

/// The decimals of a second in nanoseconds.
fn nanoseconds(decimals: &str) -> Option<i32> {
    let kept = decimals.trim_end_matches('0');
    if decimals.is_empty() || kept.len() > 9 {
        return None;
    }
    i32::try_from(field(&format!("{kept:0<9}"))?).ok()
}

/// A field of two digits.
fn two(text: &str) -> Option<i8> {
    if text.len() == 2 { i8::try_from(field(text)?).ok() } else { None }
}

/// The number a field of digits holds.
fn field(digits: &str) -> Option<i64> {
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) { None } else { digits.parse().ok() }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/date/tests.rs"]
mod tests;
