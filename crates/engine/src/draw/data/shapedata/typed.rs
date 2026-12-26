//! What a typed text is as a value of a field's kind: the value a cell holds, and the dates, durations and currencies a person types.

use diacraft_calc::{Value as Calc, decode, encode, iso_to_serial, parse_decimal, read_quantity};
use diacraft_units::{Measure, Quantity, Unit, parse_unit};

use super::{Kind, q};

/// A value as a cell holds it: `V`, and `U` when the kind has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Stored {
    pub(super) v: String,
    pub(super) u: Option<String>,
}

impl Stored {
    pub(super) fn of(v: impl Into<String>, u: Option<&str>) -> Stored {
        Stored { v: v.into(), u: u.map(str::to_owned) }
    }

    /// A field with no value: an empty text, a string's with `STR`, and a date's the plain 0 with no unit.
    pub(super) fn clear(kind: Kind) -> Stored {
        match kind {
            Kind::Date => Stored::of("0", None),
            Kind::String | Kind::FixedList | Kind::VariableList => Stored::of("", Some("STR")),
            Kind::Number | Kind::Boolean | Kind::Duration | Kind::Currency => Stored::of("", None),
        }
    }

    fn encoded(value: &Calc, refused: impl FnOnce() -> String) -> Result<Stored, String> {
        encode(value).map(|e| Stored { v: e.v, u: e.u }).ok_or_else(refused)
    }
}

/// A date and a time as `YYYY-MM-DDThh:mm:ss`, the forms a person types: `2026-03-04`, `2026-03-04 14:30` and `3/4/2026 2:30 pm`. The calendar decides whether it is a day.
pub(crate) fn date_text(text: &str) -> Option<String> {
    let t = text.trim();
    let (date, time) = match t.split_once(['T', ' ']) {
        Some((d, rest)) => (d, rest.trim()),
        None => (t, ""),
    };
    let number = |s: &str, digits: usize| -> Option<u32> {
        (!s.is_empty() && s.len() <= digits && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
    };
    let (y, m, d) = if date.contains('-') {
        let mut parts = date.split('-');
        let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || y.len() != 4 {
            return None;
        }
        (number(y, 4)?, number(m, 2)?, number(d, 2)?)
    } else if date.contains('/') {
        let mut parts = date.split('/');
        let (m, d, y) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || y.len() != 4 {
            return None;
        }
        (number(y, 4)?, number(m, 2)?, number(d, 2)?)
    } else {
        return None;
    };
    let (mut hour, mut minute, mut second) = (0u32, 0u32, 0u32);
    if !time.is_empty() {
        let lower = time.to_ascii_lowercase();
        let (clock, meridiem) = match lower.strip_suffix("pm") {
            Some(c) => (c.trim(), Some(true)),
            None => match lower.strip_suffix("am") {
                Some(c) => (c.trim(), Some(false)),
                None => (lower.trim(), None),
            },
        };
        let mut parts = clock.split(':');
        hour = number(parts.next()?, 2)?;
        minute = number(parts.next()?, 2)?;
        second = match parts.next() {
            Some(s) => number(s, 2)?,
            None => 0,
        };
        if parts.next().is_some() || minute > 59 || second > 59 {
            return None;
        }
        match meridiem {
            Some(pm) => {
                if !(1..=12).contains(&hour) {
                    return None;
                }
                hour = hour % 12 + if pm { 12 } else { 0 };
            }
            None if hour > 23 => return None,
            None => {}
        }
    }
    Some(format!("{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}"))
}

/// A duration: a number and a unit word (days with none).
pub(super) fn duration_of(text: &str) -> Option<Quantity> {
    let t = text.trim();
    let split = t.find(|c: char| c.is_alphabetic()).unwrap_or(t.len());
    let (number, word) = t.split_at(split);
    let n = parse_decimal(number.trim())?;
    let unit = match word.trim().trim_end_matches('.').to_ascii_lowercase().as_str() {
        "" | "d" | "day" | "days" | "ed" => Unit::ElapsedDay,
        "h" | "hr" | "hrs" | "hour" | "hours" | "eh" => Unit::ElapsedHour,
        "m" | "min" | "mins" | "minute" | "minutes" | "em" => Unit::ElapsedMinute,
        "s" | "sec" | "secs" | "second" | "seconds" | "es" => Unit::ElapsedSecond,
        "w" | "wk" | "wks" | "week" | "weeks" | "ew" => Unit::ElapsedWeek,
        _ => return None,
    };
    Some(Quantity::from_value(n, unit))
}

/// An amount and a currency: a leading symbol, thousands commas and a trailing three-letter code are read.
fn currency_of(text: &str) -> Option<(f64, Option<&'static diacraft_formula::Currency>)> {
    let mut t = text.trim();
    let mut currency = None;
    if t.chars().count() > 3 {
        let tail: String = t.chars().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect();
        if tail.chars().all(|c| c.is_ascii_alphabetic()) {
            currency = Some(diacraft_formula::currency_by_code(&tail.to_ascii_uppercase())?);
            t = t.get(..t.len() - tail.len())?.trim_end();
        }
    }
    let t = t.trim_start_matches(['$', '\u{20ac}', '\u{a3}', '\u{a5}']).trim();
    let cleaned: String = t.chars().filter(|c| *c != ',').collect();
    Some((parse_decimal(&cleaned)?, currency))
}

/// What `text` is as a value of `kind`, as the cell holds it; `now` is the cell as it is (its unit and its value, for a number that takes the unit the cell has and a currency that
/// keeps its code), and `items` the list's. The refusal is in words.
pub(super) fn coerce(kind: Kind, text: &str, unit_now: Option<&str>, value_now: &str, items: &[String]) -> Result<Stored, String> {
    if text.trim().is_empty() && !matches!(kind, Kind::String | Kind::FixedList | Kind::VariableList) || text.is_empty() {
        return Ok(Stored::clear(kind));
    }
    match kind {
        Kind::String | Kind::VariableList => Ok(Stored::of(text, Some("STR"))),
        Kind::FixedList => {
            if items.iter().any(|i| i == text) {
                Ok(Stored::of(text, Some("STR")))
            } else if items.is_empty() {
                Err(format!("{} is not an item of this list: the list has no items", q(text)))
            } else {
                Err(format!("{} is not one of the items of this list: {}", q(text), items.join(", ")))
            }
        }
        Kind::Number => {
            let refused = || format!(crate::said!("{text} is not a number (a number, or a number with a unit: 12.5, 3 in, 1/8 in)"), text = q(text));
            let mut quantity =
                read_quantity(text).filter(|_| !matches!(text.trim().to_ascii_lowercase().as_str(), "true" | "false")).ok_or_else(refused)?;
            if quantity.unit == Unit::Unitless
                && let Some(unit) = unit_now.and_then(parse_unit).filter(|u| !matches!(u.measure(), Measure::None | Measure::Date))
            {
                quantity = Quantity::from_value(quantity.stored, unit);
            }
            Stored::encoded(&Calc::Number(quantity), refused)
        }
        Kind::Boolean => match text.trim().to_ascii_lowercase().as_str() {
            "true" | "yes" | "on" | "1" => Ok(Stored::of("1", Some("BOOL"))),
            "false" | "no" | "off" | "0" => Ok(Stored::of("0", Some("BOOL"))),
            _ => Err(format!("{} is not true or false (true, false, yes, no, on, off, 1 or 0)", q(text))),
        },
        Kind::Date => {
            let refused =
                || format!(crate::said!("{text} is not a date (2026-03-04, 3/4/2026, and a time may follow: 3/4/2026 2:30 pm)"), text = q(text));
            let serial = date_text(text).and_then(|iso| iso_to_serial(&iso)).ok_or_else(refused)?;
            Stored::encoded(&Calc::date(serial), refused)
        }
        Kind::Duration => {
            let refused =
                || format!(crate::said!("{text} is not a duration (a number and a unit: 1.5, 36 hours, 2 d, 30 min, 1 week)"), text = q(text));
            let quantity = duration_of(text).ok_or_else(refused)?;
            Stored::encoded(&Calc::Number(quantity), refused)
        }
        Kind::Currency => {
            let refused = || format!(crate::said!("{text} is not a currency amount ($1,234.50, 12.5, 12.50 EUR)"), text = q(text));
            let (amount, code) = currency_of(text).ok_or_else(refused)?;
            let kept = match decode(value_now, Some("CY"), None) {
                Calc::Currency { currency, .. } => currency,
                _ => None,
            };
            Stored::encoded(&Calc::Currency { amount, currency: code.or(kept) }, refused)
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata/typed/tests.rs"]
mod tests;
