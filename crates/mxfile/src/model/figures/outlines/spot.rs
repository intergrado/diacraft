//! A point whose coordinates are lengths from the frame's top-left corner, y down.

use diacraft_doc::Cell;

use super::Box2;
use crate::error::DrawioError;
use crate::model::figures::lengths::Len;
use crate::model::passes::kit::Forms;
use crate::style::Direction;

/// A point whose coordinates are lengths from the frame's top-left corner, y down.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) struct Spot {
    x: Len,
    y: Len,
}

impl Spot {
    pub(super) fn new(x: &Len, y: &Len) -> Spot {
        Spot { x: x.clone(), y: y.clone() }
    }

    /// Where it is in a box of `w` by `h` inches.
    pub(in crate::model) fn at(&self, w: f64, h: f64) -> (f64, f64) {
        (self.x.value(w, h), self.y.value(w, h))
    }

    /// The point turned by `direction` and mirrored by `flip`, as [`orient`](super::orient) turns a share: the lengths already name the sides of the box ([`Ctx::sides`](super::Ctx::sides)).
    pub(super) fn oriented(&self, direction: Direction, flip: (bool, bool)) -> Spot {
        let (u, v) = (&self.x, &self.y);
        let (x, y) = match direction {
            Direction::East => (u.clone(), v.clone()),
            Direction::South => (Len::WIDTH.minus(v), u.clone()),
            Direction::West => (Len::WIDTH.minus(u), Len::HEIGHT.minus(v)),
            Direction::North => (v.clone(), Len::HEIGHT.minus(u)),
        };
        Spot { x: if flip.0 { Len::WIDTH.minus(&x) } else { x }, y: if flip.1 { Len::HEIGHT.minus(&y) } else { y } }
    }

    /// The cells of its coordinates in the box `b` as shares of its sides, in the model's own frame: `y` up from the bottom. A relative curve has its places so.
    pub(super) fn shares(&self, forms: &mut Forms<'_>, b: Box2) -> Result<(Cell, Cell), DrawioError> {
        Ok((self.x.share_cell(forms, true, b.w, b.h)?, Len::HEIGHT.minus(&self.y).share_cell(forms, false, b.w, b.h)?))
    }

    /// The cells of its coordinates in the box `b`, in the model's own frame: `y` up from the bottom.
    pub(super) fn cells(&self, forms: &mut Forms<'_>, b: Box2) -> Result<(Cell, Cell), DrawioError> {
        Ok((self.x.cell(forms, b.w, b.h)?, Len::HEIGHT.minus(&self.y).cell(forms, b.w, b.h)?))
    }
}
