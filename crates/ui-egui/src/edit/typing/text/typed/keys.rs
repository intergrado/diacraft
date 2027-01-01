//! The formats of ranges of letters as a command takes them.

use diacraft_engine::draw::RangeFormat;
use diacraft_engine::formatting::{Align, BulletSize, Case, Direction, LineSpacing, Position, TextFormat, TextPaint};
use serde_json::{Value, json};

/// The `formats` parameter of `shape.set_text` and `text.box` for `formats`: an entry for each range that sets a letter key, its range and those keys of
/// `text.format`; `None` where none does.
pub(super) fn entries(formats: &[RangeFormat]) -> Option<Value> {
    listed(formats, letter_keys)
}

/// The `paragraph_formats` parameter for `formats`: an entry for each range that sets a paragraph key; `None` where none does.
pub(super) fn paragraph_entries(formats: &[RangeFormat]) -> Option<Value> {
    listed(formats, paragraph_keys)
}

/// The entries of the ranges of `formats` for which `keys` gives any.
fn listed(formats: &[RangeFormat], keys: fn(&TextFormat) -> Vec<(&'static str, Value)>) -> Option<Value> {
    let entries: Vec<Value> = formats
        .iter()
        .filter_map(|range| {
            let held: Vec<(&str, Value)> = keys(&range.format).into_iter().filter(|(_, value)| !value.is_null()).collect();
            (!held.is_empty()).then(|| {
                let ends = [("start", json!(range.start)), ("end", json!(range.end))];
                Value::Object(ends.into_iter().chain(held).map(|(key, value)| (key.to_owned(), value)).collect())
            })
        })
        .collect();
    (!entries.is_empty()).then_some(Value::Array(entries))
}

fn letter_keys(format: &TextFormat) -> Vec<(&'static str, Value)> {
    vec![
        ("font", json!(format.font)),
        ("size", json!(format.size)),
        ("bold", json!(format.bold)),
        ("italic", json!(format.italic)),
        ("underline", json!(format.underline)),
        ("double_underline", json!(format.double_underline)),
        ("strike", json!(format.strike)),
        ("double_strike", json!(format.double_strike)),
        ("color", json!(format.color.map(colour_word))),
        ("case", json!(format.case.map(Case::word))),
        ("position", json!(format.position.map(Position::word))),
        ("transparency", json!(format.transparency)),
        ("scale", json!(format.scale)),
        ("spacing", json!(format.spacing)),
    ]
}

fn paragraph_keys(format: &TextFormat) -> Vec<(&'static str, Value)> {
    let (line_spacing, line_height) = match format.line {
        Some(LineSpacing::Percent(percent)) => (Some(percent), None),
        Some(LineSpacing::Points(points)) => (None, Some(points)),
        None => (None, None),
    };
    let (bullet_size, bullet_points) = match format.bullet_size {
        Some(BulletSize::Percent(percent)) => (Some(percent), None),
        Some(BulletSize::Points(points)) => (None, Some(points)),
        None => (None, None),
    };
    let tabs = format
        .tabs
        .as_ref()
        .map(|stops| stops.iter().map(|stop| json!({"position": stop.position, "alignment": stop.align.word()})).collect::<Vec<_>>());
    vec![
        ("align", json!(format.align.map(Align::word))),
        ("direction", json!(format.direction.map(Direction::word))),
        ("ind_left", json!(format.ind_left)),
        ("ind_right", json!(format.ind_right)),
        ("ind_first", json!(format.ind_first)),
        ("space_before", json!(format.space_before)),
        ("space_after", json!(format.space_after)),
        ("line_spacing", json!(line_spacing)),
        ("line_height", json!(line_height)),
        ("bullet", json!(format.bullet)),
        ("bullet_chars", json!(format.bullet_chars)),
        ("bullet_size", json!(bullet_size)),
        ("bullet_points", json!(bullet_points)),
        ("text_position", json!(format.text_position)),
        ("tabs", json!(tabs)),
    ]
}

/// The word a command takes for a colour of letters.
fn colour_word(colour: TextPaint) -> String {
    match colour {
        TextPaint::Colour(rgb) => rgb.hex(),
        TextPaint::Theme(pick) => pick.word(),
        TextPaint::Default => "default".to_owned(),
    }
}
