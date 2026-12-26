//! What a drag of shapes on a page asks of the classifier lists, read once for the drag: the shapes that may join one (as the move applies it), and the moves the engine refuses whole.

use super::Pen;
use super::band::{band_below, band_depth};
use super::list_mover::ListMover;

/// What a drag of shapes on a page asks of the classifier lists, read once for the drag: the shapes that may join one (as the move applies it), and the moves the engine
/// refuses whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListDrag {
    pub movers: Vec<ListMover>,
    pub(super) pens: Vec<Pen>,
    pub(super) guarded: bool,
}

impl ListDrag {
    /// Whether the move by `delta` (paper inches) is one the engine refuses whole, so that no shape joins: a shape named has a pin a `GUARD` holds, or an item of a locked list would leave it. A member of
    /// a locked container goes where it is moved. `zoom` is the screen's points to a paper inch, which sets how deep the band below a list is.
    pub fn refused_at(&self, delta: (f64, f64), zoom: f64) -> bool {
        self.guarded
            || self.pens.iter().any(|pen| {
                let (dx, dy) = pen.lock.hold(delta).0;
                let to = (pen.middle.0 + dx, pen.middle.1 + dy);
                let depth = if pen.band { band_depth(1.0, zoom) } else { 0.0 };
                !pen.inside.contains(to) && band_below(&pen.inside, depth, to).is_none()
            })
    }
}
