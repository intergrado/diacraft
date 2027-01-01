//! Where a shape stands on its page, as the cells that place it say.

use diacraft_engine::doc::{CellAddr, Resolver, SheetRef};
use diacraft_engine::draw::worked::Worked;

use crate::canvas::picture::Coverage;
use crate::edit::geom::P;

/// How far past a shape's box what it paints may reach and the shape still be looked for in the view, in inches: its line, its shadow, words beside it.
const ROOM: f64 = 1.0;

/// The cells that place a shape on its page, the lengths in inches.
pub(super) struct Frame {
    pub(super) pin: P,
    /// Width, height, the local pin, the turn and the two flips.
    pub(super) form: [f64; 7],
    /// Whether the shape is a line with two ends.
    pub(super) is_line: bool,
}

impl Frame {
    /// The frame of the shape at `sheet`, whose page was carried by `carried` inches after it was read.
    pub(super) fn of((res, worked): &(Resolver<'_>, Worked<'_>), sheet: &SheetRef, per_inch: f64, carried: P) -> Frame {
        let n = |name: &str| worked.number_at(res, sheet, &CellAddr::direct(name)).filter(|n| n.is_finite()).unwrap_or(0.0);
        let is_set =
            |name: &str| res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some());
        let inches = |name: &str| n(name) / per_inch;
        Frame {
            pin: (inches("PinX") + carried.0, inches("PinY") + carried.1),
            form: [inches("Width"), inches("Height"), inches("LocPinX"), inches("LocPinY"), n("Angle"), n("FlipX"), n("FlipY")],
            is_line: ["BeginX", "BeginY", "EndX", "EndY"].into_iter().all(is_set),
        }
    }

    /// Whether some of the shape may lie in `seen`: the circle round its pin that holds its box reaches it.
    pub(super) fn may_show(&self, seen: &Coverage) -> bool {
        let [width, height, loc_x, loc_y, ..] = self.form;
        let farthest = |side: f64, loc: f64| loc.abs().max((side - loc).abs());
        // Parts of a group may stand beyond its box, as far as half its longer side.
        let radius = farthest(width, loc_x).hypot(farthest(height, loc_y)) + width.abs().max(height.abs()) / 2.0 + ROOM;
        let (x, y) = self.pin;
        x + radius >= seen.x0 && x - radius <= seen.x1 && y + radius >= seen.y0 && y - radius <= seen.y1
    }
}
