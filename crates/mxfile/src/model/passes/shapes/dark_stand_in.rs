//! How a stand-in with a dark fill is drawn (S-R13): with its line and without the fill, so that a thin black sign is no black box over the drawing.

use diacraft_doc::{Cell as DocCell, Sheet, TextPart};

use super::cx::Cx;
use super::kit;
use crate::model::ShapeOut;
use crate::style::{Colour, HAlign, Key, Style, VAlign};

/// The `User` row that says the reader took the fill away, and with `fill;line` that it gave the line too, for a save (M-KEEP).
const ROW: &str = "drawio_dark_stand_in";

/// Takes the fill away from the stand-in `out` when its fill is dark and no light word stands on it. The colour stays in `FillForegnd` for a save; a
/// stand-in with no line gets a solid one in that colour, so that something is seen.
pub(super) fn open_up(out: &mut ShapeOut, cx: &Cx<'_>) {
    let Some(fill) = cx.paints.fill.filter(|fill| is_dark(*fill)) else { return };
    if cx.paints.gradient.is_some_and(|to| !is_dark(to)) || has_light_words_inside(out, cx.style) {
        return;
    }
    let sheet = &mut out.sheet;
    sheet.cells.put("FillPattern", DocCell::number(0.0));
    if cx.paints.gradient.is_some() {
        sheet.cells.put("FillGradientEnabled", DocCell::number(0.0));
    }
    let mark = if cx.paints.stroke.is_some() {
        "fill"
    } else {
        draw_line(sheet, fill);
        "fill;line"
    };
    kit::user_row(sheet, ROW, mark);
}

/// A solid line in the colour of the fill, as transparent as the fill was; its width is the one the style gave the line it did not draw.
fn draw_line(sheet: &mut Sheet, fill: Colour) {
    sheet.cells.put("LinePattern", DocCell::number(1.0));
    sheet.cells.put("LineColor", DocCell::text_constant(&Colour { a: 255, ..fill }.to_hex()));
    if let Some(trans) = sheet.cells.get("FillForegndTrans").cloned() {
        sheet.cells.put("LineColorTrans", trans);
    }
}

/// Red, green and blue each at most 64.
fn is_dark(colour: Colour) -> bool {
    colour.r.max(colour.g).max(colour.b) <= 64
}

/// Whether any word that is shown inside the box is light, red, green and blue each at least 192: without the fill it would be white on white.
fn has_light_words_inside(out: &ShapeOut, style: &Style) -> bool {
    let inside = style.label_position() == HAlign::Center && style.vertical_label_position() == VAlign::Middle;
    if !inside || style.flag(Key::NoLabel) {
        return false;
    }
    let Some(text) = &out.text else { return false };
    let light = light_rows(&out.sheet);
    let mut row = 0;
    text.parts.iter().any(|part| match part {
        TextPart::Cp(ix) => {
            row = *ix;
            false
        }
        TextPart::Chars(words) | TextPart::Fld { text: words, .. } => light.contains(&row) && words.chars().any(|c| !c.is_whitespace()),
        _ => false,
    })
}

/// The rows of `Character` whose colour is light.
fn light_rows(sheet: &Sheet) -> Vec<u32> {
    let Some(section) = sheet.sections.iter().find(|s| s.name.as_str() == "Character") else { return Vec::new() };
    let is_light = |hex: &str| {
        let channel = |from: usize| hex.get(from..from + 2).and_then(|digits| u8::from_str_radix(digits, 16).ok());
        [1, 3, 5].into_iter().all(|from| channel(from).is_some_and(|value| value >= 192))
    };
    let colour_of = |row: &diacraft_doc::Row| row.cells.get("Color").and_then(|c| c.value.as_ref()).is_some_and(|v| is_light(v.text()));
    section.rows.iter().filter(|row| colour_of(row)).filter_map(|row| row.ix).collect()
}
