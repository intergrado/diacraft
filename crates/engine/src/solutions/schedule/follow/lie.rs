//! How a timeline lies on the page: its two ends and the side of it that its own upper edge is on.

use diacraft_doc::{ShapeRef, SheetRef};

use super::stand::apart;
use crate::draw::Reader;
use crate::draw::route::P;

/// The shortest line, in drawing units, that has a direction.
const NO_LENGTH: f64 = 1e-6;

/// How a timeline lies on the page.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lie {
    begin: P,
    end: P,
    /// The direction from the begin to the end, of length one.
    along: P,
    /// The direction across the line to the side of the timeline's own upper edge, of length one.
    up: P,
}

impl Lie {
    /// How the timeline at `at` lies, through the groups it is in; `None` for a shape that is no line or has no length.
    pub(super) fn read(reader: &Reader<'_>, at: &ShapeRef) -> Option<Lie> {
        let sheet = SheetRef::Shape(at.clone());
        let point = |x: &str, y: &str| reader.parent_to_page(at, (reader.number(&sheet, x), reader.number(&sheet, y)));
        let (begin, end) = (point("BeginX", "BeginY"), point("EndX", "EndY"));
        Lie::between(begin, end, reader.vector_to_page(at, (0.0, 1.0)))
    }

    /// The line from `begin` to `end`, whose upper edge is on the side that `edge` points to.
    pub(super) fn between(begin: P, end: P, edge: P) -> Option<Lie> {
        let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
        let long = dx.hypot(dy);
        if !(long.is_finite() && long > NO_LENGTH) {
            return None;
        }
        let along = (dx / long, dy / long);
        let across = (-along.1, along.0);
        let up = if across.0 * edge.0 + across.1 * edge.1 < 0.0 { (-across.0, -across.1) } else { across };
        Some(Lie { begin, end, along, up })
    }

    pub(super) fn length(&self) -> f64 {
        (self.end.0 - self.begin.0).hypot(self.end.1 - self.begin.1)
    }

    /// Whether both lie in one place, the same side up.
    pub(super) fn is_same(&self, other: &Lie, near: f64) -> bool {
        !apart(self.begin, other.begin, near) && !apart(self.end, other.end, near) && !self.is_mirrored(other)
    }

    /// Whether what takes one line to the other is a mirror, and no turn alone.
    pub(super) fn is_mirrored(&self, other: &Lie) -> bool {
        let side = |lie: &Lie| lie.along.0 * lie.up.1 - lie.along.1 * lie.up.0;
        side(self) * side(other) < 0.0
    }

    /// Where `p` stands: its share of the way from the begin to the end, and how far it is from the line, above zero on the side of the upper edge.
    pub(super) fn place_of(&self, p: P) -> (f64, f64) {
        let v = (p.0 - self.begin.0, p.1 - self.begin.1);
        ((v.0 * self.along.0 + v.1 * self.along.1) / self.length(), v.0 * self.up.0 + v.1 * self.up.1)
    }

    /// The point at the share `share` of the way and at `far` from the line.
    pub(super) fn point(&self, share: f64, far: f64) -> P {
        let (dx, dy) = (self.end.0 - self.begin.0, self.end.1 - self.begin.1);
        (self.begin.0 + share * dx + far * self.up.0, self.begin.1 + share * dy + far * self.up.1)
    }

    /// The direction that is to this line as `v` is to `other`.
    pub(super) fn carried(&self, other: &Lie, v: P) -> P {
        let (a, b) = (v.0 * other.along.0 + v.1 * other.along.1, v.0 * other.up.0 + v.1 * other.up.1);
        (a * self.along.0 + b * self.up.0, a * self.along.1 + b * self.up.1)
    }
}
