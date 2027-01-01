//! A path that stretches at a point, so that round corners stay round: which ways a shape stretches, by its two attributes or by its type, and what that makes of
//! the box of its path. On a way that stretches, the box is as many times as long as the view box as that side of the frame is longer than the other one. The two sides of the box are rows of the
//! shape's `User` section, so that a resize keeps a corner round.

use diacraft_doc::{Sheet, Stamp, stamp_rows_named};

use super::geometry::ViewBox;
use crate::read::values::cells;

/// What the names of the two rows start with, for the writer and the engine.
pub(crate) const ROWS: &str = "ODFView";

/// The row of the width of the box, and of its height.
pub(crate) const WIDTH_ROW: &str = "ODFViewWidth";
pub(crate) const HEIGHT_ROW: &str = "ODFViewHeight";

/// The two rows as a formula names them.
pub(crate) const WIDTH_REF: &str = "User.ODFViewWidth";
pub(crate) const HEIGHT_REF: &str = "User.ODFViewHeight";

/// The number that switches the stretch off, and `xstretch` and `ystretch` of a shape that states no number and has no type of its own that stretches.
const OFF: f64 = -2_147_483_648.0;

/// `xstretch` and `ystretch` for a type that stretches with no attribute.
const OF_THE_TYPE: f64 = 10_800.0;

/// The types that stretch both ways with no attribute (item 5).
const BOTH_WAYS: [&str; 21] = [
    "round-rectangle",
    "octagon",
    "cross",
    "cube",
    "quad-bevel",
    "vertical-scroll",
    "horizontal-scroll",
    "flowchart-alternate-process",
    "mso-spt21",
    "mso-spt189",
    "mso-spt190",
    "mso-spt191",
    "mso-spt192",
    "mso-spt193",
    "mso-spt194",
    "mso-spt195",
    "mso-spt196",
    "mso-spt197",
    "mso-spt198",
    "mso-spt199",
    "mso-spt200",
];

/// The types that stretch across alone.
const ACROSS: [&str; 2] = ["bracket-pair", "brace-pair"];

/// What a shape's attributes and type say of the stretch of its path.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stretch {
    /// `xstretch` and `ystretch` in an equation.
    pub number: (f64, f64),
    /// How many times as wide, and as high, as the view box the box of the path is, on a way that stretches (1 where that side of the frame is not the longer one), and `None` on a way that
    /// does not stretch.
    pub factor: (Option<f64>, Option<f64>),
}

impl Stretch {
    /// The stretch of a shape with the attributes `draw:path-stretchpoint-x` and `-y`, the type `ty` and a frame of `w` by `h`.
    pub(crate) fn of(x: Option<&str>, y: Option<&str>, ty: Option<&str>, (w, h): (f64, f64)) -> Stretch {
        let (type_x, type_y) = ty.map_or((false, false), ways_of_type);
        let ((x_number, x_factor), (y_number, y_factor)) = (way(x, type_x, w, h), way(y, type_y, h, w));
        Stretch { number: (x_number, y_number), factor: (x_factor, y_factor) }
    }

    /// `right` in the view box `vb`: its far side across, as many times as the box is wider (item 3).
    pub(crate) fn right(&self, vb: &ViewBox) -> f64 {
        (vb.left + vb.width) * self.factor.0.unwrap_or(1.0)
    }

    /// `bottom`, as [`Stretch::right`].
    pub(crate) fn bottom(&self, vb: &ViewBox) -> f64 {
        (vb.top + vb.height) * self.factor.1.unwrap_or(1.0)
    }

    /// The text of `right` in a formula, and whether it is more than one term (a divisor puts such a text in brackets).
    pub(crate) fn right_text(&self, vb: &ViewBox) -> (String, bool) {
        side_text(self.factor.0, WIDTH_REF, vb.left, vb.width)
    }

    /// The text of `bottom` in a formula, as [`Stretch::right_text`].
    pub(crate) fn bottom_text(&self, vb: &ViewBox) -> (String, bool) {
        side_text(self.factor.1, HEIGHT_REF, vb.top, vb.height)
    }
}

/// Which ways a type stretches with no attribute, across and down. The spelling is the file's: another case is another type.
pub(crate) fn ways_of_type(ty: &str) -> (bool, bool) {
    let both = BOTH_WAYS.contains(&ty);
    (both || ACROSS.contains(&ty), both)
}

/// Whether a shape of this type is the frame's box whatever its path says.
pub(crate) fn is_box_type(ty: &str) -> bool {
    matches!(ty, "rectangle" | "ooxml-rect")
}

/// The stamps of the `User` rows that a held enhanced geometry is tied to: the equations', and of a path that stretches the sides of its box. A shape with no such side has the stamps it had.
pub(crate) fn row_stamps(sheet: &Sheet) -> impl Iterator<Item = Stamp> {
    let mut rows = sheet.sections.iter().filter(|s| s.name.as_str() == crate::sections::USER).flat_map(|s| s.rows.iter());
    let has_box = rows.any(|row| row.name.as_deref().is_some_and(|name| name.starts_with(ROWS)));
    let equations = stamp_rows_named(sheet, "User", "ODFEq");
    std::iter::once(equations).chain(has_box.then(|| stamp_rows_named(sheet, "User", ROWS)))
}

/// The far side `origin + extent` of the view box on a way, as a formula writes it: the number, or on a way that stretches the row of that side of the box times `(origin + extent) / extent`.
fn side_text(factor: Option<f64>, row: &str, origin: f64, extent: f64) -> (String, bool) {
    let number = |v: f64| cells::number(v).text().to_owned();
    match factor {
        None => (number(origin + extent), false),
        Some(_) if origin == 0.0 => (row.to_owned(), false),
        Some(_) => (format!("{row}*{}/{}", number(origin + extent), number(extent)), true),
    }
}

/// One way of a shape's stretch: the number of its equations, and how many times as long as the view box the box of the path is. `long` is the side of the frame along the way and `short`
/// the other side.
fn way(stated: Option<&str>, of_the_type: bool, long: f64, short: f64) -> (f64, Option<f64>) {
    let number = stated.and_then(whole_number).unwrap_or(if of_the_type { OF_THE_TYPE } else { OFF });
    if number == OFF {
        return (number, None);
    }
    let factor = if long > short && short > 0.0 { long / short } else { 1.0 };
    (number, Some(if factor.is_finite() { factor } else { 1.0 }))
}

/// The number an attribute states (item 4): a whole number that may have blanks before it, and nothing else; an empty value is 0.
fn whole_number(text: &str) -> Option<f64> {
    let text = text.trim_start_matches(|c: char| c.is_ascii_whitespace());
    if text.is_empty() {
        return Some(0.0);
    }
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(text.parse::<f64>().ok().filter(|n| n.is_finite()).unwrap_or(f64::MAX))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/elements/stretch/tests.rs"]
mod tests;
