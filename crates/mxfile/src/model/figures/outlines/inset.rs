//! How far in from each side of a shape's box its label is laid out, as lengths.

use crate::model::figures::lengths::Len;
use crate::style::Direction;

/// How far in from each side of a shape's box its label is laid out, as lengths.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) struct Inset {
    pub(in crate::model) left: Len,
    pub(in crate::model) top: Len,
    pub(in crate::model) right: Len,
    pub(in crate::model) bottom: Len,
}

impl Inset {
    /// The sides turned by `direction` and mirrored by `flip`, as a [`Spot`](super::Spot) is: the lengths already name the sides of the box ([`Ctx::sides`](super::Ctx::sides)).
    pub(super) fn oriented(self, direction: Direction, flip: (bool, bool)) -> Inset {
        let Inset { left, top, right, bottom } = self;
        let (left, top, right, bottom) = match direction {
            Direction::East => (left, top, right, bottom),
            Direction::South => (bottom, left, top, right),
            Direction::West => (right, bottom, left, top),
            Direction::North => (top, right, bottom, left),
        };
        let (left, right) = if flip.0 { (right, left) } else { (left, right) };
        let (top, bottom) = if flip.1 { (bottom, top) } else { (top, bottom) };
        Inset { left, top, right, bottom }
    }

    /// The width and the height of what is left of the box, at least nothing.
    pub(in crate::model) fn size(&self) -> (Len, Len) {
        let left = |side: &Len, a: &Len, b: &Len| side.minus(a).minus(b).max(&Len::ZERO);
        (left(&Len::WIDTH, &self.left, &self.right), left(&Len::HEIGHT, &self.top, &self.bottom))
    }

    /// The middle of it in the model's own frame, `y` up from the bottom of the box.
    pub(in crate::model) fn middle(&self) -> (Len, Len) {
        let half = |side: &Len, from: &Len, to: &Len| side.plus(from).minus(to).times(0.5);
        (half(&Len::WIDTH, &self.left, &self.right), half(&Len::HEIGHT, &self.bottom, &self.top))
    }

    /// The left, the top, the right and the bottom in a box of `w` by `h` inches.
    pub(in crate::model) fn values(&self, w: f64, h: f64) -> [f64; 4] {
        [&self.left, &self.top, &self.right, &self.bottom].map(|side| side.value(w, h))
    }
}
