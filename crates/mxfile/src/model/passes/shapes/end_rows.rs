//! The rows that keep, for a save, what a style says about where draw.io ends a connector and no cell of the model holds (M-KEEP; S-R63): a shape's `perimeter` and a connector's spacings.

use diacraft_doc::Sheet;

use super::super::kit;
use crate::model::figures::library::{PERIMETER_ROW, SPACING_ROW};
use crate::model::figures::outlines::Family;
use crate::style::{Direction, Key, Style};

/// The most characters of a `perimeter` word that is kept; draw.io's own are shorter.
const WORD_CHARS: usize = 40;

/// The keys of a connector's style that grow the boxes its ends meet (S-R63 point 4).
const SPACINGS: [Key; 3] = [Key::PerimeterSpacing, Key::SourcePerimeterSpacing, Key::TargetPerimeterSpacing];

/// Keeps the `perimeter` of a shape of `family`, turned by `direction`, when it is not the one that the outline it is written by has anyway.
pub(super) fn keep_perimeter(sheet: &mut Sheet, style: &Style, family: Family, direction: Direction) {
    // A `none` takes the key away, and a connector then ends in the middle of the shape: the word has to be said again.
    let word = style.text(Key::Perimeter).unwrap_or("none");
    if word.len() > WORD_CHARS || !word.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return;
    }
    let drawn = match family {
        Family::Ellipse => "ellipsePerimeter",
        Family::Rhombus => "rhombusPerimeter",
        // A turned triangle is written as a stencil, which has the box.
        Family::Triangle if direction == Direction::East => "trianglePerimeter",
        _ => "rectanglePerimeter",
    };
    if word != drawn {
        kit::user_row(sheet, PERIMETER_ROW, word);
    }
}

/// Keeps the spacings of a connector's `style`, `key=value` joined by `;`, for a save.
pub(super) fn keep_spacing(sheet: &mut Sheet, style: &Style) {
    let kept: Vec<String> = SPACINGS
        .into_iter()
        .filter_map(|key| style.num(key).filter(|px| px.is_finite() && *px != 0.0).map(|px| format!("{}={px}", key.name())))
        .collect();
    if !kept.is_empty() {
        kit::user_row(sheet, SPACING_ROW, &kept.join(";"));
    }
}
