//! What is settled once the whole text is read: every block is closed, every `create` and `destroy` has its message, and each activation is told whose it is.

use std::mem::take;

use super::{Drafted, Open, Opened, Parser, refuse};
use crate::error::Refusal;
use crate::notes::class;
use crate::sequence::{Sequence, Step};

impl Parser<'_> {
    pub(super) fn finish(mut self) -> Result<Sequence, Refusal> {
        self.check_closed()?;
        let drafted = take(&mut self.steps);
        // The place each drafted step has among the steps: an activation of an id that nothing names leaves none.
        let mut moved = Vec::with_capacity(drafted.len());
        let mut steps = Vec::with_capacity(drafted.len());
        for step in drafted {
            moved.push(steps.len());
            match step {
                Drafted::Step(step) => steps.push(step),
                Drafted::Bar { id, is_start } => match self.places.get(id) {
                    Some(place) => steps.push(if is_start { Step::Activate(*place) } else { Step::Deactivate(*place) }),
                    None if is_start => self.sequence.notes.add(class::ACTIVATION_IGNORED, id),
                    None => {}
                },
            }
        }
        for participant in &mut self.sequence.participants {
            participant.created_by = participant.created_by.and_then(|at| moved.get(at).copied());
            participant.destroyed_by = participant.destroyed_by.and_then(|at| moved.get(at).copied());
        }
        self.sequence.steps = steps;
        Ok(self.sequence)
    }

    fn check_closed(&self) -> Result<(), Refusal> {
        if let Some(Open { at, kind }) = self.open.last() {
            let is_box = matches!(kind, Opened::Box { .. });
            return refuse(*at, if is_box { "a box is not closed: end is expected" } else { "a block is not closed: end is expected" });
        }
        if let Some((_, at)) = self.created.first() {
            return refuse(*at, "the message for create is missing: the next message must go to the participant that it makes");
        }
        match self.destroyed.first() {
            Some((_, at)) => refuse(*at, "the message for destroy is missing: the next message must come from the participant or go to it"),
            None => Ok(()),
        }
    }
}
