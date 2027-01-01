//! The checks of the formatting commands' parameters: whole numbers, percentages, patterns, paints, designs and units.

use diacraft_units::Unit;
use serde_json::{Map, Value};

use crate::cmd::optional_text;
use crate::cmd::params::{optional_number, optional_whole, unit_given};
use crate::error::{Result, bad, shown};
use crate::formatting::{Paint, TextLength, TextPaint, parse_paint};
use crate::lengths::written_unit;

/// A whole number from 0 to `most`, if `p` gives one.
pub(super) fn optional_up_to(p: &Value, key: &str, most: u32, cmd: &str) -> Result<Option<u8>> {
    let Some(n) = optional_whole(p, key, cmd)? else { return Ok(None) };
    match u8::try_from(n) {
        Ok(n) if u32::from(n) <= most => Ok(Some(n)),
        _ => Err(bad(cmd, format!("`{key}` must be a whole number from 0 to {most}"))),
    }
}

/// A percentage from 0 to 100, if `p` gives one.
pub(super) fn optional_percent(p: &Value, key: &str, cmd: &str) -> Result<Option<f64>> {
    match optional_number(p, key, cmd)? {
        Some(n) if (0.0..=100.0).contains(&n) => Ok(Some(n)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be from 0 to 100 percent"))),
        None => Ok(None),
    }
}

/// The fill pattern, a whole number from 1 to 24: the solid fill, and the hatches and stipples (the gradients 25 to 40 are `shape.gradient`'s).
pub(super) fn optional_pattern(p: &Value, cmd: &str) -> Result<Option<u8>> {
    let Some(n) = optional_whole(p, "fill_pattern", cmd)? else { return Ok(None) };
    match u8::try_from(n) {
        Ok(n) if (1..=24).contains(&n) => Ok(Some(n)),
        _ => Err(bad(cmd, "`fill_pattern` must be a whole number from 1 (solid) to 24; the gradients are set with shape.gradient")),
    }
}

/// The number of the word `p` gives for `key` in `words` (the place in the list), if it gives one.
pub(super) fn optional_word(p: &Value, key: &str, words: &[&str], list: &str, cmd: &str) -> Result<Option<u8>> {
    let Some(word) = optional_text(p, key, cmd)? else { return Ok(None) };
    words
        .iter()
        .position(|w| w.eq_ignore_ascii_case(word))
        .and_then(|at| u8::try_from(at).ok())
        .map(Some)
        .ok_or_else(|| bad(cmd, format!("`{key}` must be {list}; not `{}`", shown(word))))
}

/// A paint: `none`, a colour as `#RRGGBB`, a colour of the page's theme (`theme:accent2:40`), or `default`.
pub(super) fn optional_paint(p: &Value, key: &str, cmd: &str) -> Result<Option<Paint>> {
    match optional_text(p, key, cmd)? {
        Some(text) => parse_paint(text, key, true).map(Some).map_err(|problem| problem.into_engine(cmd)),
        None => Ok(None),
    }
}

/// The colour of text: `#RRGGBB`, a colour of the page's theme, or `default`.
pub(super) fn optional_text_paint(p: &Value, key: &str, cmd: &str) -> Result<Option<TextPaint>> {
    match optional_text(p, key, cmd)? {
        Some(text) => TextPaint::parse(text).map(Some).map_err(|problem| problem.into_engine(cmd)),
        None => Ok(None),
    }
}

/// The design the id `p` gives for `key`, if it gives one, as `find` knows it.
pub(super) fn optional_design<T>(p: &Value, key: &str, find: fn(&str) -> Option<T>, what: &str, cmd: &str) -> Result<Option<T>> {
    let Some(id) = optional_text(p, key, cmd)? else { return Ok(None) };
    find(id).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be the id of a {what} that shape.line_styles lists; not `{}`", shown(id))))
}

/// What `unit` of a formatting command holds: the codes of units of length by the keys of the lengths given in the same call.
pub(super) fn units_beside<'p>(p: &'p Value, cmd: &str) -> Result<Option<&'p Map<String, Value>>> {
    let units = match p.get("unit") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(units)) => units,
        Some(_) => return Err(bad(cmd, "`unit` must be an object of the codes of units of length by the keys of the lengths given, such as weight")),
    };
    let is_length = |key: &str| matches!(key, "weight" | "rounding") || TextLength::ALL.iter().any(|length| length.key() == key);
    match units.keys().find(|key| !is_length(key) || p.get(key.as_str()).is_none_or(Value::is_null)) {
        Some(key) => Err(bad(cmd, format!("`unit` names `{}`, which is no length that the call gives", shown(key)))),
        None => Ok(Some(units)),
    }
}

/// The unit that `unit` names for the length `key`, as its cell holds it where a cell with no unit shows in `usual`.
pub(super) fn unit_of(p: &Value, key: &str, usual: Unit, cmd: &str) -> Result<Option<Unit>> {
    let Some(units) = units_beside(p, cmd)? else { return Ok(None) };
    Ok(unit_given(units.get(key), cmd)?.map(|unit| written_unit(unit, usual)))
}

/// One of two numbers that say the same thing two ways (a percentage, or points), made into `percent` or `points`; both is refused.
pub(super) fn both_or_one<T>(p: &Value, (share, length): (&str, &str), percent: fn(f64) -> T, points: fn(f64) -> T, cmd: &str) -> Result<Option<T>> {
    match (optional_number(p, share, cmd)?, optional_number(p, length, cmd)?) {
        (Some(_), Some(_)) => Err(bad(cmd, format!("give `{share}` or `{length}`, not both"))),
        (Some(n), None) => Ok(Some(percent(n))),
        (None, Some(n)) => Ok(Some(points(n))),
        (None, None) => Ok(None),
    }
}
