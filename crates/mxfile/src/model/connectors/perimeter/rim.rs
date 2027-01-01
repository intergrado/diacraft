//! The outline an end of a connector meets, in the box of its shape grown by the perimeter spacings (S-R63 point 4).

use super::{Outline, meet, on_line};
use crate::read::geom::Pt;

/// The outline an end meets. Places are in the shape's own box; the outline is the one of the box grown by `grow` px on the left and right, and on the top and bottom.
pub(in crate::model) struct Rim {
    outline: Outline,
    grow: (f64, f64),
    w: f64,
    h: f64,
    in_line: bool,
}

impl Rim {
    /// `outline`, built for a box of `size` px that is the shape's grown by `grow` px on each side (x, y); an end on it is `in_line` for a connector that routes so.
    pub(in crate::model) fn new(outline: Outline, (w, h): (f64, f64), grow: (f64, f64), in_line: bool) -> Rim {
        Rim { outline, grow, w, h, in_line }
    }

    /// The outline, in the grown box.
    pub(in crate::model) fn outline(&self) -> &Outline {
        &self.outline
    }

    fn grown(&self, p: Pt) -> Pt {
        Pt { x: p.x + self.grow.0, y: p.y + self.grow.1 }
    }

    fn shrunk(&self, p: Pt) -> Pt {
        Pt { x: p.x - self.grow.0, y: p.y - self.grow.1 }
    }

    /// The end of a floating end that aims at `aim`.
    pub(in crate::model) fn meet(&self, aim: Pt) -> Pt {
        self.shrunk(meet(&self.outline, self.w, self.h, self.grown(aim), self.in_line))
    }

    /// Where the line from `toward` to the middle crosses the outline.
    pub(in crate::model) fn crossing(&self, toward: Pt) -> Pt {
        self.shrunk(meet(&self.outline, self.w, self.h, self.grown(toward), false))
    }

    /// Where the level line `y = at` (or, not `level`, the upright line `x = at`) crosses the outline on the low side when `low`, else on the high side.
    pub(in crate::model) fn on_line(&self, level: bool, at: f64, low: bool) -> Option<f64> {
        // A level line is at a y and is met at an x; an upright one the other way round.
        let (across, along) = if level { (self.grow.1, self.grow.0) } else { (self.grow.0, self.grow.1) };
        on_line(&self.outline, self.w, self.h, level, at + across, low).map(|met| met - along)
    }

    /// Whether `p` is on the stem of the outline, as [`Outline::stem_holds`] has it.
    pub(in crate::model) fn stem_holds(&self, p: Pt) -> bool {
        self.outline.stem_holds(self.grown(p))
    }
}
