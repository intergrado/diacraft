//! What a group inside a group holds of the one round it: a refit of the inner one writes its frame as numbers, and they are shares of the outer one's size again.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{FRAME_TOLERANCE, Frame, formula_of, phases};
use crate::draw::Problem;
use crate::draw::nested::{Tie, retie, ties_to};
use crate::draw::read::Reader;

/// The cells of a group's own frame that are ties to the group round it, with that group's `ID` and place.
pub(super) struct Round {
    id: u32,
    at: ShapeRef,
    ties: Vec<Tie>,
}

impl Round {
    /// What the group at `at` holds of the group it is directly in: `None` when it is in no group, or holds no share of its size.
    pub(super) fn of(doc: &Document, at: &ShapeRef) -> Option<Round> {
        let (_, up) = at.path.split_last().filter(|(_, up)| !up.is_empty())?;
        let round = ShapeRef { owner: at.owner, path: up.to_vec() };
        let id = doc.shape(&round)?.id;
        let ties = ties_to(doc, id, std::slice::from_ref(at));
        (!ties.is_empty()).then_some(Round { id, at: round, ties })
    }

    /// Whether the cell `name` of the inner group is such a tie.
    pub(super) fn holds(&self, name: &str) -> bool {
        self.ties.iter().any(|tie| tie.is_cell(name))
    }

    /// Whether the edit gave the inner group, at `was_at` in `before` and at `at` in `doc`, another size by such a tie. It has the size its group gives it then, and a member that did not
    /// follow it (turned, or set to keep its size) is not to take that size away. A tie with another factor is no such size: the edit sized the inner group itself, by its handles, and wrote
    /// the share of what it came to, so that group fits its members as one on the page does.
    pub(super) fn gave_a_size(&self, before: &Document, was_at: &ShapeRef, doc: &Document, at: &ShapeRef) -> bool {
        let (old, new) = (SheetRef::Shape(was_at.clone()), SheetRef::Shape(at.clone()));
        let (before, after) = (Reader::new(before), Reader::new(doc));
        let (was, now) = (Frame::of(&before, &old).size, Frame::of(&after, &new).size);
        let same_tie = |name: &str| formula_of(&before, &old, name) == formula_of(&after, &new, name);
        let other = |name: &str, was: f64, now: f64| self.holds(name) && (was - now).abs() > FRAME_TOLERANCE && same_tie(name);
        other("Width", was.0, now.0) || other("Height", was.1, now.1)
    }

    /// Ties the cells of `written` that were ties again: each holds the number written to it, as a share of the size the outer group has in `doc`.
    pub(super) fn tie_again(&self, doc: &mut Document, written: &[(&'static str, f64)]) -> Result<(), Problem> {
        let ties: Vec<Tie> = self.ties.iter().filter(|tie| written.iter().any(|(name, _)| tie.is_cell(name))).cloned().collect();
        if ties.is_empty() {
            return Ok(());
        }
        let extent = phases::held_size(doc, &SheetRef::Shape(self.at.clone()));
        retie(doc, self.id, &ties, extent)?;
        Ok(())
    }
}
