//! A duration as XML Schema writes it: `P1DT12H`.
//!
//! A day has 24 hours, a month 30 days and a year 365 days. What is read is exact, and what is written has days, hours, minutes and seconds alone.

use diacraft_sim::{Span, TimeUnit};

use crate::decimal::Decimal;
use crate::limits::MAX_DAYS;
use crate::number::{exact, trimmed};

const DAY: u64 = 86_400;

/// The ticks of the simulation in a millisecond.
const MICROSECONDS: u64 = TimeUnit::Millisecond.ticks();

/// The letters before `T` and after it, each with its length in seconds, in the order they have to stand in.
const DATE: [(u8, u64); 3] = [(b'Y', 365 * DAY), (b'M', 30 * DAY), (b'D', DAY)];
const TIME: [(u8, u64); 3] = [(b'H', 3_600), (b'M', 60), (b'S', 1)];

/// Most decimals of the seconds that are looked at. Together with the seconds of the longest time they stay within 38 digits.
const DECIMALS: usize = 25;

/// What the fields of a duration add up to.
#[derive(Default)]
struct Sum {
    seconds: u64,
    /// The decimals of the seconds, without the zeros at their end.
    decimals: String,
}

/// The time `text` says, in the largest of day, hour, min, s and ms in which it is a whole number. `None` for a text that is no duration, for a negative one and for one that
/// adds up past the longest time.
pub fn read(text: &str) -> Option<Span> {
    let text = trimmed(text);
    let (negative, rest) = text.strip_prefix('-').map_or((false, text), |rest| (true, rest));
    let (date, time) = match rest.strip_prefix('P')?.split_once('T') {
        Some((_, "")) => return None,
        Some((date, time)) => (date, time),
        None => (rest.strip_prefix('P')?, ""),
    };
    if date.is_empty() && time.is_empty() {
        return None;
    }
    let mut sum = Sum::default();
    add(date, &DATE, &mut sum)?;
    add(time, &TIME, &mut sum)?;
    let most = MAX_DAYS.saturating_mul(DAY);
    let nothing = sum.seconds == 0 && sum.decimals.is_empty();
    if sum.seconds > most || (sum.seconds == most && !sum.decimals.is_empty()) || (negative && !nothing) {
        return None;
    }
    Some(spanned(&sum))
}

/// `span` as a duration, `None` when it is no time.
pub fn write(span: Span) -> Option<String> {
    if span.fault().is_some() {
        return None;
    }
    let (whole, fraction) = Decimal::of(span.value)?.times(span.unit.ticks() / MICROSECONDS)?.parts();
    let seconds = u64::try_from(whole / 1_000).ok()?;
    let decimals = format!("{:03}{fraction}", whole % 1_000);
    let decimals = decimals.trim_end_matches('0');
    let (days, hours, minutes, rest) = (seconds / DAY, seconds / 3_600 % 24, seconds / 60 % 60, seconds % 60);
    let field = |count: u64, letter: char| if count > 0 { format!("{count}{letter}") } else { String::new() };
    let last = match (decimals, seconds) {
        ("", 0) => "0S".to_owned(),
        ("", _) => field(rest, 'S'),
        _ => format!("{rest}.{decimals}S"),
    };
    let time = [field(hours, 'H'), field(minutes, 'M'), last].concat();
    let mark = if time.is_empty() { "" } else { "T" };
    Some(format!("P{}{mark}{time}", field(days, 'D')))
}

/// Adds the fields of `text` to `sum`: each a number and one of `letters`, which come in their order and once each at most.
fn add(text: &str, letters: &[(u8, u64)], sum: &mut Sum) -> Option<()> {
    let mut rest = text;
    let mut letters = letters.iter();
    while !rest.is_empty() {
        let (count, after) = digits(rest)?;
        let (decimals, after) = match after.strip_prefix('.') {
            Some(after) => digits(after).map(|(decimals, after)| (Some(decimals), after))?,
            None => (None, after),
        };
        let letter = *after.as_bytes().first()?;
        let (_, length) = letters.by_ref().find(|(known, _)| *known == letter)?;
        if let Some(decimals) = decimals {
            if letter != b'S' {
                return None;
            }
            let kept = decimals.trim_end_matches('0');
            sum.decimals = kept.get(..DECIMALS).unwrap_or(kept).trim_end_matches('0').to_owned();
        }
        // A number of any length stops at the largest one, which is past the bound.
        let count = count.bytes().fold(0_u64, |count, digit| count.saturating_mul(10).saturating_add(u64::from(digit.wrapping_sub(b'0'))));
        sum.seconds = sum.seconds.saturating_add(count.saturating_mul(*length));
        rest = after.get(1..)?;
    }
    Some(())
}

/// The digits `text` starts with, one at least, and what follows them.
fn digits(text: &str) -> Option<(&str, &str)> {
    let count = text.bytes().take_while(u8::is_ascii_digit).count();
    if count == 0 { None } else { text.split_at_checked(count) }
}

/// The sum in the largest unit in which it is a whole number, in milliseconds with decimals when there is none.
fn spanned(sum: &Sum) -> Span {
    if sum.decimals.is_empty() {
        let (unit, length) = [(TimeUnit::Day, DAY), (TimeUnit::Hour, 3_600), (TimeUnit::Minute, 60)]
            .into_iter()
            .find(|(_, length)| sum.seconds.is_multiple_of(*length))
            .unwrap_or((TimeUnit::Second, 1));
        return Span { value: exact(sum.seconds / length), unit };
    }
    let places = u32::try_from(sum.decimals.len()).unwrap_or(0);
    let digits = format!("{}{}", sum.seconds, sum.decimals).parse().unwrap_or(0);
    let value = Decimal::new(digits, places).times(1_000).map_or(0.0, Decimal::number);
    Span { value, unit: TimeUnit::Millisecond }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/duration/tests.rs"]
mod tests;
