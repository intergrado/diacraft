//! Which windows have a tile, and which place each of them takes.

use super::super::ViewId;

/// The places and the window at each: `None` is a free place. `before` is what they were in the last frame, `order` every open window in the order in which they take places at first, and
/// `newest` every open window from the one in front to the one longest behind.
///
/// At most `most` windows have a place: those that were in front last. A window keeps its place while it has one. The place of one that closes stays free, and the next that comes takes it.
/// Where not all places fit, the free ones go first.
pub(super) fn seated(before: &[Option<ViewId>], order: &[ViewId], newest: &[ViewId], most: usize) -> Vec<Option<ViewId>> {
    let chosen = newest.get(..most.min(newest.len())).unwrap_or(newest);
    let mut come = order.iter().copied().filter(|id| chosen.contains(id) && !before.contains(&Some(*id)));
    let mut places: Vec<Option<ViewId>> = before.iter().map(|held| held.filter(|id| chosen.contains(id)).or_else(|| come.next())).collect();
    places.extend(come.map(Some));
    while places.len() > most {
        let Some(free) = places.iter().rposition(Option::is_none) else { break };
        places.remove(free);
    }
    places
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/tiles/seats/tests.rs"]
mod tests;
