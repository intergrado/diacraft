//! The formats of ranges of letters as a command takes them.

use diacraft_engine::draw::RangeFormat;
use diacraft_engine::formatting::{Case, Position, TextPaint};
use serde_json::{Value, json};

/// The `formats` parameter of `shape.set_text` and `text.box` for `formats`: an entry for each, its range and the letter keys of `text.format` it sets.
pub(super) fn entries(formats: &[RangeFormat]) -> Value {
    Value::Array(formats.iter().map(entry).collect())
}

fn entry(range: &RangeFormat) -> Value {
    let format = &range.format;
    let keys = [
        ("start", json!(range.start)),
        ("end", json!(range.end)),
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
    ];
    Value::Object(keys.into_iter().filter(|(_, value)| !value.is_null()).map(|(key, value)| (key.to_owned(), value)).collect())
}

/// The word a command takes for a colour of letters.
fn colour_word(colour: TextPaint) -> String {
    match colour {
        TextPaint::Colour(rgb) => rgb.hex(),
        TextPaint::Theme(pick) => pick.word(),
        TextPaint::Default => "default".to_owned(),
    }
}
