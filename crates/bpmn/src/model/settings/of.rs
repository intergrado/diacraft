//! Which element of a BPMN file a part of an entry stands on, and its word in the drawing's data.

use crate::model::Trigger;

/// Every part but the definition of an event, which its place and its kind are told with.
const PLAIN: [Of; 16] = [
    Of::Element,
    Of::Multiplicity,
    Of::Diagram,
    Of::Plane,
    Of::Collaboration,
    Of::Process,
    Of::Lanes,
    Of::Loop,
    Of::Behind,
    Of::State,
    Of::Condition,
    Of::Output,
    Of::Input,
    Of::Shape,
    Of::Label,
    Of::Root,
];

/// The word of a part that is the definition of an event.
const DEFINITION: &str = "definition";

/// The kinds of definitions that an event may have.
const KINDS: [Trigger; 10] = [
    Trigger::Message,
    Trigger::Timer,
    Trigger::Error,
    Trigger::Escalation,
    Trigger::Cancel,
    Trigger::Compensation,
    Trigger::Conditional,
    Trigger::Link,
    Trigger::Signal,
    Trigger::Terminate,
];

/// The element that a part stands on, seen from its holder. The order is that of the parts in an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Of {
    /// What the holder shows: a step, a flow, a participant, a lane, a resource, or the root of the file.
    Element,
    /// The `participantMultiplicity` of a pool.
    Multiplicity,
    Diagram,
    Plane,
    Collaboration,
    /// The process of a page outside its pools, or that of a pool.
    Process,
    /// The first lane set of that process, or of a sub-process.
    Lanes,
    /// What says how an activity repeats.
    Loop,
    /// A definition in an event, by its place among them from 1.
    Definition {
        n: u32,
        kind: Trigger,
    },
    /// What a shape stands for: the data object or the data store of a reference, the global task of a call, the category value of a group.
    Behind,
    /// The state of a data element.
    State,
    /// The condition of a sequence flow.
    Condition,
    /// The two data associations of data on a flow: the one out of the flow's source, and the one into its target.
    Output,
    Input,
    /// The shape or the edge of the diagram, and its label.
    Shape,
    Label,
    /// The element itself, whole: a root element that no diagram shows, which has an entry of its own.
    Root,
}

impl Of {
    /// The word of the part in the drawing's data.
    pub fn word(self) -> &'static str {
        match self {
            Of::Element => "element",
            Of::Multiplicity => "multiplicity",
            Of::Diagram => "diagram",
            Of::Plane => "plane",
            Of::Collaboration => "collaboration",
            Of::Process => "process",
            Of::Lanes => "lanes",
            Of::Loop => "loop",
            Of::Definition { .. } => DEFINITION,
            Of::Behind => "behind",
            Of::State => "state",
            Of::Condition => "condition",
            Of::Output => "output",
            Of::Input => "input",
            Of::Shape => "shape",
            Of::Label => "label",
            Of::Root => "root",
        }
    }

    /// The word of the kind of a definition, which stands beside the part's own. `None` for any other part.
    pub fn kind_word(self) -> Option<&'static str> {
        if let Of::Definition { kind, .. } = self { kind_word(kind) } else { None }
    }

    /// The part that `word` names. A definition has its place `n`, a whole number from 1, and the word of its `kind`; any other part has neither, and what is said of them is not looked at.
    pub fn of_word(word: &str, n: Option<&str>, kind: Option<&str>) -> Option<Of> {
        if word != DEFINITION {
            return PLAIN.into_iter().find(|of| of.word() == word);
        }
        let n = n.filter(|n| n.bytes().all(|byte| byte.is_ascii_digit())).and_then(|n| n.parse::<u32>().ok()).filter(|n| *n > 0)?;
        let kind = KINDS.into_iter().find(|known| kind_word(*known) == kind)?;
        Some(Of::Definition { n, kind })
    }
}

/// The word of the kind of a definition, `None` for what is no kind of one definition.
fn kind_word(kind: Trigger) -> Option<&'static str> {
    Some(match kind {
        Trigger::Message => "Message",
        Trigger::Timer => "Timer",
        Trigger::Error => "Error",
        Trigger::Escalation => "Escalation",
        Trigger::Cancel => "Cancel",
        Trigger::Compensation => "Compensation",
        Trigger::Conditional => "Conditional",
        Trigger::Link => "Link",
        Trigger::Signal => "Signal",
        Trigger::Terminate => "Terminate",
        Trigger::None | Trigger::Multiple | Trigger::ParallelMultiple => return None,
    })
}
