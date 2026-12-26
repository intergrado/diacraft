//! The events of a process: where each stands in it, and what starts it or comes of it.

use super::front::{Front, reference};
use super::ids::{Home, Named};
use super::part::Part;
use crate::error::Error;
use crate::model::{Kind, Position, Trigger};
use crate::notes::class;
use crate::raw::Origin;

/// The words of `Trigger` and of `Result`. `Rule` is version 2.0's.
const TRIGGERS: [(&str, Trigger); 14] = [
    ("None", Trigger::None),
    ("Message", Trigger::Message),
    ("Timer", Trigger::Timer),
    ("Error", Trigger::Error),
    ("Escalation", Trigger::Escalation),
    ("Cancel", Trigger::Cancel),
    ("Compensation", Trigger::Compensation),
    ("Conditional", Trigger::Conditional),
    ("Rule", Trigger::Conditional),
    ("Link", Trigger::Link),
    ("Signal", Trigger::Signal),
    ("Terminate", Trigger::Terminate),
    ("Multiple", Trigger::Multiple),
    ("ParallelMultiple", Trigger::ParallelMultiple),
];

/// Whether an intermediate event throws.
const DIRECTIONS: [(&str, bool); 2] = [("CATCH", false), ("THROW", true)];

impl<'a> Front<'a> {
    /// Adds the step `part`, an `event`. → its place in the list, or `None` for an event of no kind, which is left out and counted.
    pub(super) fn event(&mut self, part: &Part<'a>, event: &Part<'a>, home: Home) -> Result<Option<usize>, Error> {
        let Some(what) = event.parts.iter().find(|part| matches!(part.name(), "StartEvent" | "IntermediateEvent" | "EndEvent")) else {
            self.raw.notes.add(class::ELEMENT_UNSUPPORTED, "Event");
            return Ok(None);
        };
        let word = if what.name() == "EndEvent" { "Result" } else { "Trigger" };
        let trigger = self.choose(what, word, &TRIGGERS).unwrap_or(Trigger::None);
        let interrupts = what.flag("Interrupting", true);
        // An event with a target is on that step's border, and only catches.
        let is_boundary = what.name() == "IntermediateEvent" && what.word("Target").is_some();
        let position = match what.name() {
            "StartEvent" if interrupts => Position::Start,
            "StartEvent" => Position::StartNonInterrupting,
            "EndEvent" => Position::End,
            _ if is_boundary && interrupts => Position::Intermediate,
            _ if is_boundary => Position::IntermediateNonInterrupting,
            _ if self.throws(what, trigger) => Position::IntermediateThrowing,
            _ => Position::Intermediate,
        };
        let origin = if is_boundary { Origin::Boundary } else { Origin::Step };
        let at = self.node(part, home, (Named::Step, origin), Kind::Event { position, trigger: Trigger::None })?;
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.refers = is_boundary.then(|| reference(what, "Target"));
            if trigger != Trigger::None {
                node.event.own.push(trigger);
            }
        }
        Ok(Some(at))
    }

    /// Whether the intermediate event `what`, on no border, throws: by its kind, or by its own word.
    fn throws(&mut self, what: &Part<'a>, trigger: Trigger) -> bool {
        let mut says = false;
        for result in what.parts.iter().filter(|part| matches!(part.name(), "TriggerResultMessage" | "TriggerResultLink" | "TriggerResultSignal")) {
            says |= self.choose(result, "CatchThrow", &DIRECTIONS).unwrap_or(false);
        }
        says || matches!(trigger, Trigger::None | Trigger::Escalation | Trigger::Compensation)
    }
}
