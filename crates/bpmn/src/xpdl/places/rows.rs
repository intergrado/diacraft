//! The rows under the drawing, of what has no place on a page where others have one.

use std::collections::HashSet;

use super::board::{Board, under};
use super::borders::host;
use crate::geometry::Extent;
use crate::model::Point;
use crate::notes::xpdl_class;
use crate::raw::Origin;

/// How many shapes stand in a row.
const IN_ROW: usize = 10;

/// The row that is being filled.
#[derive(Clone, Copy, Debug)]
struct Row {
    /// The left edge of all rows.
    left: f64,
    /// Where the next shape goes.
    next: Point,
    /// How high the highest shape in it is.
    height: f64,
    count: usize,
    gap: f64,
}

impl Row {
    /// The first row under all that `extent` holds.
    fn new(extent: &Extent, gap: f64) -> Row {
        let next = under(extent, gap);
        Row { left: next.0, next, height: 0.0, count: 0, gap }
    }

    /// The corner of the next shape, which is as large as `size`.
    fn take(&mut self, (width, height): (f64, f64)) -> Point {
        if self.count >= IN_ROW {
            self.next = (self.left, self.next.1 + self.height + self.gap);
            (self.height, self.count) = (0.0, 0);
        }
        let corner = self.next;
        self.next.0 += width + self.gap;
        self.height = self.height.max(height);
        self.count = self.count.saturating_add(1);
        corner
    }
}

/// Puts what has no place in rows under all that is on its page, and counts it. A boundary event stands on its activity instead, wherever that is to be, and a group is not drawn.
pub(super) fn stand(board: &mut Board<'_, '_>) {
    let mut extents = board.extents(&HashSet::new());
    for (page, edge) in &board.edges {
        if let Some(extent) = extents.get_mut(*page) {
            edge.points.iter().for_each(|point| extent.take(*point));
        }
    }
    let gap = board.gap();
    let mut rows: Vec<Row> = extents.iter().map(|extent| Row::new(extent, gap)).collect();
    for at in 0..board.nodes.len() {
        let is_lost = board.nodes.get(at).is_some_and(|spot| spot.corner.is_none() && board.is_on_placed_page(Some(spot)));
        if !is_lost || !board.is_drawn(at) || board.raw.origin(at) == Some(Origin::Group) || host(board, at).is_some() {
            continue;
        }
        let Some((spot, node)) = board.nodes.get_mut(at).zip(board.raw.nodes.get(at)) else { continue };
        let Some(row) = spot.page.and_then(|page| rows.get_mut(page)) else { continue };
        spot.corner = Some(row.take(spot.size));
        board.raw.notes.add(xpdl_class::PLACE_MADE, node.id);
    }
}
