//! The word keys of `text.format`, checked one group at a time.

use diacraft_units::Unit;
use serde_json::Value;

use super::validate::{both_or_one, units_beside};
use crate::Session;
use crate::cmd::optional_text;
use crate::cmd::params::unit_given;
use crate::draw::units_of_page;
use crate::error::{Result, bad, shown};
use crate::formatting::{Align, BulletSize, Case, Direction, Indent, LineSpacing, Position, TextLength, TextUnits, VAlign};
use crate::lengths::written_unit;

/// Reads the `align` key.
pub(super) fn align_of(p: &Value, cmd: &str) -> Result<Option<Align>> {
    match optional_text(p, "align", cmd)? {
        None => Ok(None),
        Some(word) => Ok(Some(
            Align::from_word(word)
                .ok_or_else(|| bad(cmd, format!("`align` must be left, center, right, justify or distributed; not `{}`", shown(word))))?,
        )),
    }
}

/// Reads the `valign` key.
pub(super) fn valign_of(p: &Value, cmd: &str) -> Result<Option<VAlign>> {
    match optional_text(p, "valign", cmd)? {
        None => Ok(None),
        Some(word) => {
            Ok(Some(VAlign::from_word(word).ok_or_else(|| bad(cmd, format!("`valign` must be top, middle or bottom; not `{}`", shown(word))))?))
        }
    }
}

/// Reads the `bullet` key.
pub(super) fn bullet_of(p: &Value, cmd: &str) -> Result<Option<u8>> {
    super::optional_up_to(p, "bullet", u32::from(crate::formatting::MAX_BULLET), cmd)
}

/// Reads the `indent` key.
pub(super) fn indent_of(p: &Value, cmd: &str) -> Result<Option<Indent>> {
    match optional_text(p, "indent", cmd)? {
        None => Ok(None),
        Some(word) => {
            Ok(Some(Indent::from_word(word).ok_or_else(|| bad(cmd, format!("`indent` must be increase or decrease; not `{}`", shown(word))))?))
        }
    }
}

/// Reads the `case` key.
pub(super) fn case_of(p: &Value, cmd: &str) -> Result<Option<Case>> {
    match optional_text(p, "case", cmd)? {
        None => Ok(None),
        Some(word) => Ok(Some(
            Case::from_word(word)
                .ok_or_else(|| bad(cmd, format!("`case` must be normal, all_caps, initial_caps or small_caps; not `{}`", shown(word))))?,
        )),
    }
}

/// Reads the `direction` key.
pub(super) fn direction_of(p: &Value, cmd: &str) -> Result<Option<Direction>> {
    match optional_text(p, "direction", cmd)? {
        None => Ok(None),
        Some(word) => Ok(Some(Direction::from_word(word).ok_or_else(|| bad(cmd, format!("`direction` must be ltr or rtl; not `{}`", shown(word))))?)),
    }
}

/// Reads the `position` key.
pub(super) fn position_of(p: &Value, cmd: &str) -> Result<Option<Position>> {
    match optional_text(p, "position", cmd)? {
        None => Ok(None),
        Some(word) => Ok(Some(
            Position::from_word(word)
                .ok_or_else(|| bad(cmd, format!("`position` must be normal, superscript or subscript; not `{}`", shown(word))))?,
        )),
    }
}

/// Reads the `language` key.
pub(super) fn language_of(p: &Value, cmd: &str) -> Result<Option<String>> {
    match optional_text(p, "language", cmd)? {
        None => Ok(None),
        Some(word) => Ok(Some(
            diacraft_doc::lang::parse(word.trim())
                .map_err(|problem| bad(cmd, format!("`language` must be a language tag such as en-US: {problem}; not `{}`", shown(word))))?
                .to_string(),
        )),
    }
}

/// Reads the line spacing and bullet size key pairs.
pub(super) fn spacing_of(p: &Value, cmd: &str) -> Result<(Option<LineSpacing>, Option<BulletSize>)> {
    let line = both_or_one(p, ("line_spacing", "line_height"), LineSpacing::Percent, LineSpacing::Points, cmd)?;
    let bullet_size = both_or_one(p, ("bullet_size", "bullet_points"), BulletSize::Percent, BulletSize::Points, cmd)?;
    Ok((line, bullet_size))
}

/// Reads the `unit` key of `text.format`: the units that lengths given in the same call are to show in, by the keys of those lengths, as their cells hold them on the page `page`.
pub(super) fn units_of(s: &Session, p: &Value, page: u32, cmd: &str) -> Result<TextUnits> {
    let Some(units) = units_beside(p, cmd)? else { return Ok(TextUnits::new()) };
    let on_paper = s.document().map_or(Unit::Inch, |doc| units_of_page(doc, page));
    let mut read = TextUnits::new();
    for length in TextLength::ALL {
        if let Some(unit) = unit_given(units.get(length.key()), cmd)? {
            read.insert(length, written_unit(unit, if length.is_in_points() { Unit::Point } else { on_paper }));
        }
    }
    Ok(read)
}
