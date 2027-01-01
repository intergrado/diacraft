//! The places of the second handles of the doors, where an opening half open leaves its leaf, or as high as the leaf is wide. They go with the width of the
//! opening and the thickness of the wall, which a share of the box does not.

use super::finish::{FACTOR, digits};
use crate::stencil::Units;

/// The thickness of a door's leaf and the height of a door, in inches of the drawing.
fn lengths(units: Units) -> (f64, f64) {
    if units == Units::Us { (2.0, 80.0) } else { (50.0 / 25.4, 2100.0 / 25.4) }
}

/// The formulas of `X` and `Y` of the handle `row` of the door `id`; `None` for any other handle, which goes by the shares of its row.
pub(super) fn places(id: &str, row: &str, units: Units) -> Option<(String, String)> {
    let door = id.strip_prefix("walls-shell-structure.").or_else(|| id.strip_prefix("walls-doors-windows."))?;
    if row != "Row_2" {
        return None;
    }
    let (leaf, height) = lengths(units);
    let fixed = |inches: f64| format!("{}*{FACTOR}", digits(inches));
    let (x, y) = match door {
        "door" | "double-hung" => ("Width".to_owned(), "Width".to_owned()),
        "double" | "opposing" | "uneven" | "double-door" => ("Width".to_owned(), "Width*0.5".to_owned()),
        "revolving" => ("Width*0.75".to_owned(), "Height*0.5+Width*0.25".to_owned()),
        "by-pass" | "sliding-glass" => (format!("Width*0.75+{}", fixed(leaf * 0.5)), format!("Height*0.5+{}", fixed(leaf))),
        "bi-fold" => (format!("Width*0.5+{}", fixed(leaf)), "Height".to_owned()),
        "double-bi-fold" => (format!("Width*0.25+{}", fixed(leaf)), "Height".to_owned()),
        "overhead-door" => ("Width".to_owned(), format!("Height+{}", fixed(height * 0.5))),
        "pocket" => ("Width*0.5".to_owned(), "Height*0.5".to_owned()),
        "double-pocket" => ("Width*0.25".to_owned(), "Height*0.5".to_owned()),
        _ => return None,
    };
    Some((x, y))
}
