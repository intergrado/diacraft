//! A collaboration: its participants, its message flows and its artifacts.

use super::model::{Collaboration, MessageFlow, Participant};
use super::part::Part;
use super::says::Says;
use super::writer::Writer;
use crate::model::Of;
use crate::several::{SEVERAL, is_several};

impl Writer<'_> {
    pub(super) fn collaboration(&mut self, collaboration: &Collaboration) {
        let common = &collaboration.common;
        let says = Says { page_rows: &collaboration.page_rows, ..Says::of(common) };
        self.model(
            "bpmn:collaboration",
            (common.key, Part::Itself),
            says,
            |writer| writer.out.said("name", &common.name),
            |writer| {
                for participant in &collaboration.participants {
                    writer.participant(participant);
                }
                for flow in &collaboration.flows {
                    writer.message_flow(flow);
                }
                for artifact in &collaboration.artifacts {
                    writer.artifact(artifact);
                }
            },
        );
    }

    fn participant(&mut self, participant: &Participant) {
        let (common, key) = (&participant.common, participant.common.key);
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            if let Some(process) = participant.process {
                writer.refer("processRef", (process, Part::Itself));
            }
        };
        self.model("bpmn:participant", (key, Part::Itself), Says::of(common), attributes, |writer| {
            if participant.is_many || keeps_one_at_most(participant) {
                let most = |writer: &mut Self| {
                    if participant.is_many {
                        writer.out.attribute("maximum", SEVERAL);
                    }
                };
                writer.model("bpmn:participantMultiplicity", (key, Part::Multiplicity), Says::default(), most, |_| {});
            }
        });
    }

    fn message_flow(&mut self, flow: &MessageFlow) {
        let common = &flow.common;
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            writer.refer("sourceRef", (flow.source, Part::Itself));
            writer.refer("targetRef", (flow.target, Part::Itself));
            if let Some(message) = flow.message {
                writer.refer("messageRef", (message, Part::Itself));
            }
        };
        self.model("bpmn:messageFlow", (common.key, Part::Itself), Says::of(common), attributes, |_| {});
    }
}

/// Whether what is kept of the `participantMultiplicity` of `participant` says a number, and a `maximum` of no more than 1 if any: the reader gives the mark by that one alone. A pool with no mark is
/// written with that. One that says more is of a pool whose mark was taken off.
fn keeps_one_at_most(participant: &Participant) -> bool {
    let kept = participant.common.settings.parts.iter().filter(|part| part.of == Of::Multiplicity).filter_map(|part| part.details.as_ref());
    let mut numbers = kept.flat_map(|details| &details.attrs).filter(|(name, _)| matches!(name.as_str(), "minimum" | "maximum")).peekable();
    numbers.peek().is_some() && !numbers.any(|(name, number)| name == "maximum" && is_several(number))
}
