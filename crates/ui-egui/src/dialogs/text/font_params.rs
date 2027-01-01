//! The `text.format` parameters of what was changed on the Font tab, and of the lists that share its OK.

use diacraft_engine::formatting::Rgb;
use serde_json::{Map, Value, json};

use super::boxes::Boxes;
use super::{Draft, Start, same};
use crate::panes::measure::read_number;

/// The Font tab's parameters of what was changed.
pub(super) fn font_params(d: &Draft, s: &Start, _boxes: Boxes<'_>, p: &mut Map<String, Value>) -> Result<(), String> {
    if let Some(font) = d.font.as_deref().map(str::trim).filter(|f| !f.is_empty()) {
        p.insert("font".to_owned(), json!(font));
    }
    if let Some(text) = &d.size {
        let points = read_number(text).ok_or_else(|| "A size is a number of points, from more than 0 to 1000.".to_owned())?;
        if !(points > 0.0 && points <= diacraft_engine::formatting::MAX_SIZE_POINTS) {
            return Err("A size is a number of points, from more than 0 to 1000.".to_owned());
        }
        if !same(points, s.size) {
            p.insert("size".to_owned(), json!(points));
        }
    }
    if let Some(colour) = &d.colour {
        let rgb =
            Rgb::parse(colour.trim()).ok_or_else(|| "A color is written #RRGGBB: three pairs of hexadecimal digits (like #3C78D8).".to_owned())?;
        if Some(rgb) != s.colour {
            p.insert("color".to_owned(), json!(rgb.hex()));
        }
    }
    for (key, value) in [("bold", d.bold), ("italic", d.italic)] {
        if let Some(on) = value {
            p.insert(key.to_owned(), json!(on));
        }
    }
    for (single, double, value, was) in [("underline", "double_underline", d.underline, s.underline), ("strike", "double_strike", d.strike, s.strike)]
    {
        if let Some(line) = value.filter(|line| Some(*line) != was) {
            line.write(single, double, p);
        }
    }
    for (key, value, was) in [("align", d.align, s.align), ("valign", d.valign, s.valign), ("case", d.case, s.case)] {
        if let Some(word) = value.filter(|w| Some(*w) != was) {
            p.insert(key.to_owned(), json!(word));
        }
    }
    if let Some(position) = d.position.filter(|v| Some(*v) != s.position) {
        p.insert("position".to_owned(), json!(position.word()));
    }
    if let Some(tag) = d.language.as_ref().filter(|v| Some(*v) != s.language.as_ref()) {
        p.insert("language".to_owned(), json!(tag));
    }
    Ok(())
}
