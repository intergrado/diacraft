//! The keys by which draw.io ends a connector, which a file gave and no cell of the model holds, written again (M-KEEP backwards; S-R63).

use diacraft_doc::SheetRef;
use diacraft_mxfile::library::{PERIMETER_ROW, SPACING_ROW};
use diacraft_mxfile::write::number;

use super::user_text;
use crate::draw::read::Reader;

/// The most characters of a `perimeter` word that is written: the row is text that anyone may have typed.
const WORD_CHARS: usize = 40;

/// The keys of a connector's style that a save takes from its kept spacings.
const SPACINGS: [&str; 3] = ["perimeterSpacing", "sourcePerimeterSpacing", "targetPerimeterSpacing"];

/// Adds the shape's kept `perimeter` to its `style`, unless the style says one, or names an outline that has that one anyway.
pub(super) fn perimeter(reader: &Reader<'_>, sheet: &SheetRef, style: &mut Vec<(&'static str, String)>) {
    let word = user_text(reader, sheet, PERIMETER_ROW);
    let Some(word) = word.filter(|word| word.len() <= WORD_CHARS && word.bytes().all(|b| b.is_ascii_alphanumeric())) else { return };
    if style.iter().any(|(key, _)| *key == "perimeter") {
        return;
    }
    let named = style.iter().find_map(|(key, value)| match (*key, value.is_empty()) {
        ("ellipse", true) => Some("ellipsePerimeter"),
        ("rhombus", true) => Some("rhombusPerimeter"),
        ("triangle", true) => Some("trianglePerimeter"),
        _ => None,
    });
    if word != named.unwrap_or("rectanglePerimeter") {
        style.push(("perimeter", word));
    }
}

/// Adds the spacings that a connector's row keeps to its `style`.
pub(in crate::draw::copy::diagram_copy) fn spacings(reader: &Reader<'_>, sheet: &SheetRef, style: &mut Vec<(&'static str, String)>) {
    let Some(kept) = user_text(reader, sheet, SPACING_ROW) else { return };
    for (name, value) in kept.split(';').filter_map(|pair| pair.split_once('=')) {
        let known = SPACINGS.into_iter().find(|key| *key == name);
        let px = value.parse::<f64>().ok().filter(|px| px.is_finite());
        if let Some((key, px)) = known.zip(px)
            && !style.iter().any(|(own, _)| *own == key)
        {
            style.push((key, number(px)));
        }
    }
}
