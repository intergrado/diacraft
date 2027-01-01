//! The frame of a dimension with two ends on a line. A straight one is as high as its first line after a drop, and its begin and its end stand at the feet of its extension lines.
//!
//! **One that measures along an axis of the page stays level, or plumb, whatever the heights of its two ends** (S-R14, S-R15): its frame does not turn. Its line, or
//! the height of the numbers of an ordinate, hangs on the begin, whichever end is the higher one, and two `User` rows of the reference application's say where the end is from there. When its end
//! passes its begin along the axis it is mirrored, so that what stands on one side of it stays there. One that measures along its own line turns with its ends.

mod axis;

use diacraft_doc::{CellAddr, RowKey, Shape};

use axis::Axis;

use super::build::{formula, number, put};
use crate::stencil::Units;
use crate::stencil::family_general::figure::{self, Facts};

/// How high a dimension with a line is after a drop on a metric page, in millimetres; on a US page as high as the spec records (`Facts::us_in`). An ordinate has no height on either.
const HIGH: f64 = 7.0;

/// The foot of the extension line of the end in the frame of a level dimension: how far the end is from the height of the begin, more than 0 on the side of the lines.
const END_FOOT: &str = "User.LocEndY";

/// How each of them stands between its ends, by its id within its stencil: **the one list of those that stay level**.
const FRAMES: [(&str, LineFrame); 12] = [
    ("aligned-even", LineFrame::Turns),
    ("aligned-out-even", LineFrame::Turns),
    ("horizontal", LineFrame::Level(Axis::X)),
    ("horizontal-baseline", LineFrame::Level(Axis::X)),
    ("horizontal-outside", LineFrame::Level(Axis::X)),
    ("ordinate-horizontal", LineFrame::Level(Axis::X)),
    ("ordinate-multi-horizontal", LineFrame::Level(Axis::X)),
    ("ordinate-multi-vertical", LineFrame::Level(Axis::Y)),
    ("ordinate-vertical", LineFrame::Level(Axis::Y)),
    ("vertical", LineFrame::Level(Axis::Y)),
    ("vertical-baseline", LineFrame::Level(Axis::Y)),
    ("vertical-outside", LineFrame::Level(Axis::Y)),
];

/// The way such a dimension runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LineFrame {
    /// Along the line of its ends, and it turns with them.
    Turns,
    /// Along the axis, wherever its ends stand across it.
    Level(Axis),
}

impl LineFrame {
    /// The frame of the dimension `short` (its id within its stencil), `None` for one that has another.
    pub(super) fn of(short: &str) -> Option<LineFrame> {
        FRAMES.iter().find(|(known, _)| *known == short).map(|(_, frame)| *frame)
    }

    /// The place of the end across the line in the frame, as a formula: the foot of its extension line. That of the begin is 0.
    pub(super) fn foot_of_the_end(self) -> &'static str {
        if self == LineFrame::Turns { "0" } else { END_FOOT }
    }

    /// Gives `shape` the frame, its begin on its left side and its end on its right one.
    pub(super) fn apply(self, facts: &Facts, units: Units, shape: &mut Shape) {
        let has_height = facts.us_in.is_none_or(|(_, high, _)| high != 0.0);
        figure::frame_along(facts, units, if has_height { HIGH } else { 0.0 }, shape);
        if let LineFrame::Level(axis) = self {
            let [along, across] = axis.letters();
            let mut set = |name: &str, text: &str, unit: &str| put(shape, &CellAddr::direct(name), formula(text).with_unit(unit));
            set(&format!("Pin{across}"), &format!("GUARD(Begin{across})"), "IN");
            set("Width", &format!("GUARD(ABS(End{along}-Begin{along}))"), "IN");
            set("FlipX", &format!("GUARD(End{along}<Begin{along})"), "BOOL");
            // The catalogue holds the two rows with their numbers after a drop.
            for (row, text) in [("LocEndX", "Width"), ("LocEndY", axis.across_from_the_begin())] {
                put(shape, &CellAddr::in_row("User", None, RowKey::name(row), "Value"), formula(text).with_unit("IN"));
            }
            put(shape, &CellAddr::direct("Angle"), formula(if axis == Axis::Y { "GUARD(90 deg)" } else { "GUARD(0 deg)" }));
        }
        put(shape, &CellAddr::direct("LocPinY"), number(0.0).with_unit("IN"));
    }
}
