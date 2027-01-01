//! What a typed text is as a value of a field's kind: the value a cell holds, and the dates, durations and currencies a person types.

use diacraft_calc::{Value as Calc, decode, encode, field_text, iso_to_serial, parse_decimal, read_quantity, serial_to_iso};
use diacraft_units::{Measure, Quantity, Unit, parse_unit};

use super::entered::without_thousands;
use super::{Kind, q};
use crate::money;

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
    let (hour, minute, second) = if time.is_empty() { (0, 0, 0) } else { clock_of(time)? };
    Some(format!("{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}"))
}

/// A time of day as a person types it: `14:30`, `23:30:15` and `2:30 pm`.
fn clock_of(time: &str) -> Option<(u32, u32, u32)> {
    let number = |s: &str| (!s.is_empty() && s.len() <= 2 && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<u32>().ok()).flatten();
    let lower = time.to_ascii_lowercase();
    let (clock, meridiem) = match lower.strip_suffix("pm") {
        Some(c) => (c.trim(), Some(true)),
        None => match lower.strip_suffix("am") {
            Some(c) => (c.trim(), Some(false)),
            None => (lower.trim(), None),
        },
    };
    let mut parts = clock.split(':');
    let mut hour = number(parts.next()?)?;
    let minute = number(parts.next()?)?;
    let second = match parts.next() {
        Some(s) => number(s)?,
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
    Some((hour, minute, second))
}

/// Whether `format` shows a time and no date: through it the same time on two days gives one text, and two times of one day give two.
fn shows_time_alone(format: &str) -> bool {
    let shown = |serial: f64| field_text(&Calc::date(serial), format, None);
    let (morning, a_later_day, a_later_time) = (shown(2.25), shown(400.25), shown(2.0 + 51_877.0 / 86_400.0));
    !format.is_empty() && morning.is_some() && morning == a_later_day && morning != a_later_time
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

/// The refusal of `text` as an amount of money.
pub(super) fn not_an_amount(text: &str) -> String {
    format!(crate::said!("{text} is not a currency amount ($1,234.50, 12.5, 12.50 EUR)"), text = q(text))
}

/// An amount and a currency: a currency's sign before the amount or behind it, marks of thousands ([`without_thousands`]) and a three-letter code at the end are
/// read. A code that is typed says the currency, else the sign does ([`money::of_sign`], which asks `asked` in turn for a sign that several currencies share);
/// a sign whose currency cannot be told reads as no amount.
fn currency_of(text: &str, asked: &[Option<&'static diacraft_formula::Currency>]) -> Option<(f64, Option<&'static diacraft_formula::Currency>)> {
    let mut t = text.trim();
    let mut currency = None;
    if t.chars().count() > 3 {
        let tail: String = t.chars().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect();
        if tail.chars().all(|c| c.is_ascii_alphabetic()) {
            currency = Some(diacraft_formula::currency_by_code(&tail.to_ascii_uppercase())?);
            t = t.get(..t.len() - tail.len())?.trim_end();
        }
    }
    let (t, sign) = money::signed(t);
    if let (None, Some(sign)) = (currency, sign) {
        currency = Some(money::of_sign(sign, asked)?);
    }
    Some((parse_decimal(&without_thousands(t)?)?, currency))
}

/// What `text` is as a value of `kind`, as the cell holds it; `now` is the cell as it is (its unit and its value, for a number that takes the unit the cell has and a currency that
/// keeps its code), `items` the list's, and `system` the currency a sign that several share may ask the system for (none for a linked value). The refusal is
/// in words.
pub(super) fn coerce(
    kind: Kind,
    text: &str,
    unit_now: Option<&str>,
    value_now: &str,
    items: &[String],
    system: Option<&'static diacraft_formula::Currency>,
) -> Result<Stored, String> {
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
            let refused = || not_an_amount(text);
            let kept = match decode(value_now, Some("CY"), None) {
                Calc::Currency { currency, .. } => currency,
                _ => None,
            };
            // A sign that several currencies share is first the row's own, then the system's.
            let (amount, code) = currency_of(text, &[kept, system]).ok_or_else(refused)?;
            Stored::encoded(&Calc::Currency { amount, currency: code.or(kept) }, refused)
        }
    }
}

/// [`coerce`] for a field shown through `format`. A date field that shows a time and no date also takes a time alone, for the day the field holds, or for 30 December 1899 when it holds none.
pub(super) fn coerce_in(kind: Kind, format: &str, text: &str, unit_now: Option<&str>, value_now: &str, items: &[String]) -> Result<Stored, String> {
    if kind == Kind::Date
        && shows_time_alone(format)
        && let Some((hour, minute, second)) = clock_of(text.trim())
    {
        let day = match decode(value_now, Some("DATE"), None) {
            Calc::Number(q) if q.unit == Unit::Date => serial_to_iso(q.stored).and_then(|iso| iso.split_once('T').map(|(day, _)| day.to_owned())),
            _ => None,
        };
        let day = day.as_deref().unwrap_or("1899-12-30");
        return coerce(kind, &format!("{day} {hour:02}:{minute:02}:{second:02}"), unit_now, value_now, items, money::own());
    }
    let mut stored = coerce(kind, text, unit_now, value_now, items, money::own())?;
    // An amount typed into a row takes the system's currency where neither it nor the row says one. A value that is linked from data, or
    // read again as another type, is not typed: [`coerce`] alone reads it.
    if kind == Kind::Currency
        && let Some(coded) = money::coded(&stored.v, unit_now, value_now)
    {
        stored.v = coded;
    }
    Ok(stored)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata/typed/tests.rs"]
mod tests;
