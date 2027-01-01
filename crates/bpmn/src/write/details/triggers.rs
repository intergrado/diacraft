//! Which trigger of an event a kept reference to a definition at the root says. The writer makes no definition of its own for that one: an event that waits for one thing does not wait for two
//! once it was saved.

use std::collections::HashMap;

use super::piece::Piece;
use super::plan::Plan;
use super::settle::Answer;
use crate::write::model::Key;
use crate::write::part::{Part, Place};

/// The name of a reference to a definition at the root.
const REFERENCE: &str = "eventDefinitionRef";

impl<'a> Plan<'_, 'a> {
    /// Gives each reference to a definition at the root the last trigger of the same kind that the event still has: the reader puts the triggers of the references after those of the event's own
    /// definitions. One whose definition has something kept is said by that. → the references that no trigger is left for, by their numbers. The drawing does not say what they do.
    pub(super) fn take_triggers(&mut self) -> Vec<usize> {
        let references = self.pieces.iter().enumerate().filter(|(_, piece)| piece.is_child(REFERENCE));
        let references: Vec<(usize, Option<&str>)> = references.map(|(number, piece)| (number, self.kind_behind(piece))).collect();
        if references.is_empty() {
            return Vec::new();
        }
        let mut free: HashMap<(Key, &str), Vec<Place>> = HashMap::new();
        for visit in self.asked.visits {
            if matches!(visit.at.1, Part::Definition(_)) && !self.asked.places.contains_key(&visit.at) {
                free.entry((visit.at.0, visit.local())).or_default().push(visit.at);
            }
        }
        let mut without = Vec::new();
        for (number, kind) in references {
            // One that leads nowhere is left out for that, and one that leads out of the file says nothing of a trigger.
            let Some(kind) = kind else { continue };
            let Some(piece) = self.pieces.get_mut(number) else { continue };
            let event = self.asked.visits.get(piece.visit).map(|visit| visit.at.0);
            piece.trigger = event.and_then(|event| free.get_mut(&(event, kind))?.pop());
            if piece.trigger.is_none() {
                without.push(number);
            }
        }
        without
    }

    /// The name of the root element that the reference `piece` leads to. `None` for one that leads out of the file, or nowhere.
    fn kind_behind(&self, piece: &Piece<'_, 'a>) -> Option<&'a str> {
        piece.detail.walk.words.first()?;
        let Answer::To(target) = self.words.get(piece.words)? else { return None };
        let number = target.inner?;
        let root = self.pieces.get(self.inner.get(number)?.piece).filter(|piece| piece.root().is_some())?;
        root.detail.walk.inner.get(number.checked_sub(root.inner)?).map(|inner| inner.el.local())
    }

    /// The definitions of the events that the writer does not write, for a reference that is in the file says each.
    pub(in crate::write) fn said_triggers(&self) -> impl Iterator<Item = Place> + '_ {
        self.pieces.iter().filter(|piece| !piece.is_out).filter_map(|piece| piece.trigger)
    }
}
