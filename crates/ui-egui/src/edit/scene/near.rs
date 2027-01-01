//! Where a top-level shape of the page is, told by the numbers its place cells hold and before the shape is read.

pub(super) mod many;

use diacraft_engine::doc::{CellAddr, Resolver, Shape, ShapeType, SheetRef};
use diacraft_engine::draw::Pose;

use crate::edit::geom::{P, distance};

/// How far outside the box of a shape its label may stand and the shape still be looked for there, in inches: the name under a BPMN event is this near.
const LABEL_ROOM: f64 = 0.5;

/// Where a top-level shape of the page is: its pin, and the circle round it that holds the shape's box however it is turned and flipped, with room for a label beside it. **It costs six
/// cells, most of them the shape's own**, where a read of the shape costs dozens, so it is known for every shape of the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Near {
    /// The pin and the radius, in inches; `None` for a shape whose place has to be worked out (a formula and no saved value), which may be anywhere.
    circle: Option<(P, f64)>,
}

impl Near {
    /// Where `shape`, whose sheet is `sheet`, is.
    pub(super) fn of(res: &Resolver<'_>, shape: &Shape, sheet: &SheetRef, per_inch: f64) -> Near {
        let circle = || {
            let n = |name: &str| saved_number(res, shape, sheet, name);
            let (pin, size, loc) = ((n("PinX")?, n("PinY")?), (n("Width")?, n("Height")?), (n("LocPinX")?, n("LocPinY")?));
            let farthest = |side: f64, loc: f64| loc.abs().max((side - loc).abs());
            // A part of a group may stand beyond its frame, as far as half its longer side (`Item::may_reach`). One farther out is told by the reach of the group, which the read ahead works out
            // (`reach.rs`).
            let parts = if shape.kind == ShapeType::Group { size.0.abs().max(size.1.abs()) / 2.0 } else { 0.0 };
            let radius = (farthest(size.0, loc.0).hypot(farthest(size.1, loc.1)) + parts) / per_inch + LABEL_ROOM;
            let pin = (pin.0 / per_inch, pin.1 / per_inch);
            (pin.0.is_finite() && pin.1.is_finite() && radius.is_finite()).then_some((pin, radius))
        };
        Near { circle: circle() }
    }

    /// This circle of a member, whose pin is in the frame of its group, on the page: carried through the poses `groups` of the groups the shape is in, the innermost first. A turn and a flip
    /// leave its radius.
    pub(super) fn carried(self, groups: &[Pose], per_inch: f64) -> Near {
        let up = |(pin, radius): (P, f64)| {
            let at = groups.iter().fold((pin.0 * per_inch, pin.1 * per_inch), |at, group| group.up(at));
            let pin = (at.0 / per_inch, at.1 / per_inch);
            (pin.0.is_finite() && pin.1.is_finite()).then_some((pin, radius))
        };
        if groups.is_empty() { self } else { Near { circle: self.circle.and_then(up) } }
    }

    /// How far `p` is from the circle, in inches: 0 inside it, and for a shape that may be anywhere.
    pub(super) fn distance(&self, p: P) -> f64 {
        self.circle.map_or(0.0, |(pin, radius)| (distance(pin, p) - radius).max(0.0))
    }

    /// The box round the circle, lower left and upper right in inches: it holds the shape's box. `None` where the place has to be worked out.
    pub(super) fn outer(&self) -> Option<(P, P)> {
        self.circle.map(|((x, y), radius)| ((x - radius, y - radius), (x + radius, y + radius)))
    }

    /// The pin, in inches; `None` where it has to be worked out.
    pub(super) fn pin(&self) -> Option<P> {
        self.circle.map(|(pin, _)| pin)
    }
}

/// The number the cell `name` of `shape` holds as it is saved, and 0 where there is none, as the read of the shape has it. `None` for a cell that has to be worked out.
fn saved_number(res: &Resolver<'_>, shape: &Shape, sheet: &SheetRef, name: &str) -> Option<f64> {
    if let Some(own) = shape.sheet.cells.get(name).and_then(|cell| cell.value.as_ref()).filter(|value| !value.is_themed()) {
        return Some(own.number().unwrap_or(0.0));
    }
    let Some(found) = res.resolve(sheet, &CellAddr::direct(name)) else { return Some(0.0) };
    if found.needs_working_out() || found.reads_theme() {
        return None;
    }
    Some(found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or(0.0))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/scene/near/tests.rs"]
mod tests;
