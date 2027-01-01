//! The size a shape has when the file gives none: that of the master it becomes.

use super::board::Board;
use crate::model::Kind;
use crate::notes::class;
use crate::raw::Origin;

/// How wide and how high the master of an element of the kind `kind`, drawn closed, is dropped, in inches.
pub(super) fn usual(kind: &Kind) -> (f64, f64) {
    match kind {
        Kind::Activity { .. } | Kind::Gateway(_) | Kind::Store => (1.0, 0.75),
        Kind::Event { .. } => (0.3125, 0.3125),
        Kind::Data { .. } => (0.5, 0.65),
        Kind::Message => (0.75, 0.5),
        Kind::Annotation => (1.0, 0.3125),
        Kind::Group => (6.0, 4.0),
    }
}

/// Counts each shape on a page with places that the file gives a width or a height which is none.
pub(super) fn tell(board: &mut Board<'_, '_>) {
    for (at, spot) in board.nodes.iter().enumerate().filter(|(_, spot)| spot.is_misshapen) {
        let is_lost = board.raw.origin(at) == Some(Origin::Group) && spot.corner.is_none();
        if !is_lost
            && board.is_drawn(at)
            && board.is_on_placed_page(Some(spot))
            && let Some(node) = board.raw.nodes.get(at)
        {
            board.raw.notes.add(class::BOUNDS_INVALID, node.id);
        }
    }
}
