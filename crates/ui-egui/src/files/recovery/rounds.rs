//! Which recovery copy is written next, where several are due and one worker writes them all.

/// Whose turn has been: what the next choice needs of the ones before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Turn {
    /// The last write was of the drawing in front.
    front: bool,
    /// The place in the row of the drawing behind that was written last.
    behind: Option<usize>,
}

/// The place in the row of the drawing whose copy is written next, and the turn after it: `None` when none is due. `due` says for each drawing, in the order of the row,
/// whether its write is due, and `front` is the place of the one in front.
///
/// The one in front goes first, then the others in the order of the row. A drawing that is due again before the rest had their turn waits for one of them, so that each is written
/// however soon the others are due again.
pub(super) fn next(due: &[bool], front: Option<usize>, turn: Turn) -> Option<(usize, Turn)> {
    let is_due = |at: usize| due.get(at) == Some(&true);
    let after = turn.behind.map_or(0, |at| at.saturating_add(1)).min(due.len());
    let behind = (after..due.len()).chain(0..after).find(|at| is_due(*at) && Some(*at) != front);
    match (front.filter(|at| is_due(*at)), behind) {
        (Some(front), Some(_)) if !turn.front => Some((front, Turn { front: true, ..turn })),
        (_, Some(behind)) => Some((behind, Turn { front: false, behind: Some(behind) })),
        (front, None) => front.map(|at| (at, Turn { front: true, ..turn })),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/rounds/tests.rs"]
mod tests;
