//! Transitions, message flows, associations and data associations.

use super::front::{Front, Told};
use super::ids::{Home, Named};
use super::part::Part;
use crate::error::Error;
use crate::model::{Condition, Direction};
use crate::notes::{case, class, xpdl_class};
use crate::raw::Sort;

/// The words of the `Type` of a condition.
const KINDS: [(&str, Kind); 4] =
    [("CONDITION", Kind::Conditional), ("OTHERWISE", Kind::Otherwise), ("EXCEPTION", Kind::Exception), ("DEFAULTEXCEPTION", Kind::Exception)];

/// The words of `AssociationDirection`.
const DIRECTIONS: [(&str, Points); 4] = [("None", Points::Nowhere), ("To", Points::ToTarget), ("From", Points::ToSource), ("Both", Points::BothWays)];

/// Whether a message flow shows an envelope.
const ENVELOPES: [(&str, bool); 2] = [("INITIATING", true), ("NON_INITIATING", true)];

/// What the `Type` of a condition says of a transition.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Conditional,
    Otherwise,
    Exception,
}

/// Which way an association points.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Points {
    Nowhere,
    ToTarget,
    ToSource,
    BothWays,
}

impl<'a> Front<'a> {
    pub(super) fn transition(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        let (mut condition, mut is_exception) = (Condition::None, false);
        if let Some(said) = part.part("Condition") {
            let has_text = said.says_something();
            match self.choose(said, "Type", &KINDS) {
                Some(Kind::Otherwise) => condition = Condition::Default,
                Some(Kind::Exception) => is_exception = true,
                // Out of a gateway it is none, which is known once the flow has its ends.
                Some(Kind::Conditional) | None if has_text => condition = Condition::Expression,
                Some(Kind::Conditional) | None => {}
            }
            if has_text {
                self.raw.notes.add(class::EXPRESSION_NOT_KEPT, &case(part.word("Id").unwrap_or_default(), "Condition"));
            }
        }
        let at = self.flow(part, home, (Named::Transition, Sort::Sequence(condition)), ["From", "To"])?;
        if is_exception {
            self.waiting.told.push((Told::Flow(at), xpdl_class::FLOW_KIND_PLAIN));
        }
        Ok(())
    }

    pub(super) fn message_flow(&mut self, part: &Part<'a>) -> Result<(), Error> {
        let has_envelope = self.choose(part, "MarkerVisible", &ENVELOPES).unwrap_or(false);
        let at = self.flow(part, Home::default(), (Named::MessageFlow, Sort::Message), ["Source", "Target"])?;
        if has_envelope {
            self.waiting.told.push((Told::Flow(at), class::MESSAGE_DECORATOR_DROPPED));
        }
        Ok(())
    }

    /// Adds an association. One that points to its source is made to point to its target, with the two exchanged and its path too.
    pub(super) fn association(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        let points = self.choose(part, "AssociationDirection", &DIRECTIONS).unwrap_or(Points::Nowhere);
        let direction = match points {
            Points::Nowhere => Direction::None,
            Points::ToTarget | Points::ToSource => Direction::One,
            Points::BothWays => Direction::Both,
        };
        let ends = if points == Points::ToSource { ["Target", "Source"] } else { ["Source", "Target"] };
        let at = self.flow(part, home, (Named::Association, Sort::Association(direction)), ends)?;
        if points == Points::ToSource
            && let Some(flow) = self.given.flows.get_mut(at)
        {
            flow.entries.iter_mut().for_each(|entry| entry.points.reverse());
        }
        Ok(())
    }

    pub(super) fn data_association(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        self.flow(part, home, (Named::DataAssociation, Sort::Data), ["From", "To"])?;
        Ok(())
    }
}
