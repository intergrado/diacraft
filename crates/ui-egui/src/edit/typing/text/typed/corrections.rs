//! The corrections of what was typed in the box, and the steps of Undo they make of its edit.
//!
//! A correction keeps the text before it and after it. It is in force for as long as the letters it made stand in the text as it made them, so that a change of one of them, or the box's own
//! Undo, leaves plain text with nothing to keep in step. The edit is then sent as it went: what was typed, the correction, what was typed after it.

use diacraft_engine::Fix;

use super::Typed;
use super::correction::Correction;
use super::letter::Letter;
use super::piece::Piece;
use super::state::State;
use super::step::Step;

/// The most corrections kept, as many as the changes the box's own Undo keeps. What an older one made is sent as if it had been typed.
const MOST_CORRECTIONS: usize = 100;

impl Typed {
    /// The text of the box.
    pub(in crate::edit::typing::text) fn text(&self) -> &str {
        &self.now
    }

    /// Puts the correction `fix` in the text, which the character before the letter `caret` asked for. → whether it did: a word whose correction was taken back is left as the person has it
    /// until it changes.
    pub(in crate::edit::typing::text) fn correct(&mut self, fix: &Fix, caret: usize) -> bool {
        let Some(correction) = Correction::of(self.state(), fix, caret, Letter::New(self.born)) else { return false };
        if self.corrections.iter().any(|known| known.is_again(&correction)) {
            return false;
        }
        self.born = self.born.saturating_add(fix.text.chars().count());
        self.put(&correction.after);
        if self.corrections.len() >= MOST_CORRECTIONS {
            self.corrections.pop_front();
        }
        self.corrections.push_back(correction);
        true
    }

    /// Takes back the correction the text has just had, where it only raised letters: the box's own Undo knows texts, and such a correction leaves the text as it was. → whether there was one.
    pub(in crate::edit::typing::text) fn lower(&mut self) -> bool {
        let now = self.state();
        let last = self.corrections.iter().rev().find(|correction| correction.only_raises() && correction.after == now);
        let Some(before) = last.map(|correction| correction.before.clone()) else { return false };
        self.put(&before);
        true
    }

    /// Makes the correction again that [`Typed::lower`] has just taken back. → whether there was one.
    pub(in crate::edit::typing::text) fn raise_again(&mut self) -> bool {
        let now = self.state();
        let last = self.corrections.iter().rev().find(|correction| correction.only_raises() && correction.before == now);
        let Some(after) = last.map(|correction| correction.after.clone()) else { return false };
        self.put(&after);
        true
    }

    /// The steps the edit is sent as: before each correction in force what was typed up to it, then the correction, and last what was typed after them. None where no correction is in force
    /// or the steps would not come to the text as the box has it: the edit is then the one step of [`Typed::changes`].
    pub(in crate::edit::typing::text) fn steps(&self) -> Vec<Step> {
        let now = self.state();
        let in_force = self.corrections.iter().filter(|correction| correction.stands_in(&now));
        let texts = in_force.flat_map(|correction| [(&correction.before, false), (&correction.after, true)]).chain([(&now, false)]);
        let mut at = State::opened_on(&self.original);
        let mut steps: Vec<Step> = Vec::new();
        for (text, corrects) in texts {
            let next = text.stored();
            let Some(changes) = at.to(&next) else { return Vec::new() };
            if !changes.is_empty() {
                steps.push(Step { changes: changes.with_box_formats(&self.box_formats), corrects });
            }
            at = next;
        }
        if steps.iter().any(|step| step.corrects) { steps } else { Vec::new() }
    }

    /// What the text `now` was made of, where it is the text after a correction or before one.
    pub(super) fn corrected(&self, now: &str) -> Option<Vec<Piece>> {
        let mut texts = self.corrections.iter().rev().flat_map(|correction| [&correction.after, &correction.before]);
        texts.find(|state| *state.text == *now).map(|state| state.pieces.clone())
    }

    /// The text of the box and what it is made of.
    fn state(&self) -> State {
        State { text: self.now.as_str().into(), pieces: self.pieces.clone() }
    }

    /// Makes `state` the text of the box, and keeps it for the box's own Undo.
    fn put(&mut self, state: &State) {
        self.last = None;
        (*state.text).clone_into(&mut self.now);
        self.pieces.clone_from(&state.pieces);
        (self.unseen, self.touched) = (true, true);
        self.refresh();
        self.settle(None);
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/typed/corrections/tests.rs"]
mod tests;
