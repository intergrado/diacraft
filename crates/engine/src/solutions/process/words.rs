//! The words the kind rows of a BPMN shape hold, both ways: what the import writes in a row is what a reader of a page takes from it.

use diacraft_bpmn::model::{Condition, Direction, Gateway, LinkKind, Position, Repeats, Task, Trigger};

use super::graph::Boundary;

/// `BpmnExclusiveType` of an exclusive gateway that decides on data: the row's first item.
pub(crate) const BY_DATA: &str = "Data";
/// `BpmnExclusiveType` of an exclusive gateway that waits for an event.
pub(crate) const BY_EVENT: &str = "Event";

/// An item of a Shape Data row that offers a list of words.
pub(crate) trait Word: Copy + 'static {
    /// The row's first item: what a row says that is not there, is empty or holds a word that is no item.
    const FIRST: Self;
    /// Every item that has a word of its own, the first one first.
    const ITEMS: &'static [Self];
    /// The words the row offers beside those of [`Word::ITEMS`], each with the item it says.
    const SYNONYMS: &'static [(&'static str, Self)] = &[];

    /// The word the row holds for the item.
    fn word(self) -> &'static str;

    /// The item `text` names, without regard to letter case and to the blanks round it; `None` for a text that names none.
    fn read(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut said = Self::ITEMS.iter().map(|item| (item.word(), *item)).chain(Self::SYNONYMS.iter().copied());
        said.find(|(word, _)| word.eq_ignore_ascii_case(text)).map(|(_, item)| item)
    }
}

/// `BpmnTaskType`. A plain task has none of the marks.
impl Word for Task {
    const FIRST: Task = Task::Plain;
    const ITEMS: &'static [Task] = &[
        Task::Plain,
        Task::Service,
        Task::Receive,
        Task::Send,
        Task::User,
        Task::Script,
        Task::Manual,
        Task::InstantiatingReceive,
        Task::BusinessRule,
    ];
    /// The notation's name for a task of no type.
    const SYNONYMS: &'static [(&'static str, Task)] = &[("Abstract", Task::Plain)];

    fn word(self) -> &'static str {
        match self {
            Task::Plain => "None",
            Task::Service => "Service",
            Task::Send => "Send",
            Task::Receive => "Receive",
            Task::InstantiatingReceive => "Instantiating Receive",
            Task::User => "User",
            Task::Manual => "Manual",
            Task::Script => "Script",
            Task::BusinessRule => "Business Rule",
        }
    }
}

/// `BpmnLoopType`.
impl Word for Repeats {
    const FIRST: Repeats = Repeats::No;
    const ITEMS: &'static [Repeats] = &[Repeats::No, Repeats::Standard, Repeats::Parallel, Repeats::Sequential];

    fn word(self) -> &'static str {
        match self {
            Repeats::No => "None",
            Repeats::Standard => "Standard",
            Repeats::Parallel => "Parallel MultiInstance",
            Repeats::Sequential => "Sequential MultiInstance",
        }
    }
}

/// `BpmnEventType`.
impl Word for Position {
    const FIRST: Position = Position::Start;
    const ITEMS: &'static [Position] = &[
        Position::Start,
        Position::StartNonInterrupting,
        Position::Intermediate,
        Position::IntermediateNonInterrupting,
        Position::IntermediateThrowing,
        Position::End,
    ];

    fn word(self) -> &'static str {
        match self {
            Position::Start => "Start",
            Position::StartNonInterrupting => "Start (Non-Interrupting)",
            Position::Intermediate => "Intermediate",
            Position::IntermediateNonInterrupting => "Intermediate (Non-Interrupting)",
            Position::IntermediateThrowing => "Intermediate (Throwing)",
            Position::End => "End",
        }
    }
}

/// `BpmnTriggerOrResult`.
impl Word for Trigger {
    const FIRST: Trigger = Trigger::None;
    const ITEMS: &'static [Trigger] = &[
        Trigger::None,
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
        Trigger::Multiple,
        Trigger::ParallelMultiple,
    ];

    fn word(self) -> &'static str {
        match self {
            Trigger::None => "None",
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
            Trigger::Multiple => "Multiple",
            Trigger::ParallelMultiple => "Parallel Multiple",
        }
    }
}

/// `BpmnBoundaryType`.
impl Word for Boundary {
    const FIRST: Boundary = Boundary::Default;
    const ITEMS: &'static [Boundary] = &[Boundary::Default, Boundary::Call, Boundary::Event, Boundary::Transaction];

    fn word(self) -> &'static str {
        match self {
            Boundary::Default => "Default",
            Boundary::Call => "Call",
            Boundary::Event => "Event",
            Boundary::Transaction => "Transaction",
        }
    }
}

/// `BpmnGatewayType`. A gateway that waits for an event is an exclusive one there, told apart by `BpmnExclusiveType` ([`BY_EVENT`]), so the
/// word alone reads as the exclusive gateway that decides on data.
impl Word for Gateway {
    const FIRST: Gateway = Gateway::Exclusive;
    const ITEMS: &'static [Gateway] =
        &[Gateway::Exclusive, Gateway::ExclusiveEventStart, Gateway::Inclusive, Gateway::Parallel, Gateway::ParallelEventStart, Gateway::Complex];

    fn word(self) -> &'static str {
        match self {
            Gateway::Exclusive | Gateway::EventBased => "Exclusive",
            Gateway::Inclusive => "Inclusive",
            Gateway::Parallel => "Parallel",
            Gateway::Complex => "Complex",
            Gateway::ExclusiveEventStart => "Exclusive Event (Instantiate)",
            Gateway::ParallelEventStart => "Parallel Event (Instantiate)",
        }
    }
}

/// `BpmnConnectingObjectType`. The word is that of the three kinds alone: `BpmnConditionType` and `BpmnDirection` hold the rest, and a data association is an
/// association there.
impl Word for LinkKind {
    const FIRST: LinkKind = LinkKind::Sequence(Condition::None);
    const ITEMS: &'static [LinkKind] = &[LinkKind::Sequence(Condition::None), LinkKind::Message, LinkKind::Association(Direction::None)];

    fn word(self) -> &'static str {
        match self {
            LinkKind::Sequence(_) => "Sequence Flow",
            LinkKind::Message => "Message Flow",
            LinkKind::Association(_) | LinkKind::Data => "Association",
        }
    }
}

/// `BpmnConditionType`.
impl Word for Condition {
    const FIRST: Condition = Condition::None;
    const ITEMS: &'static [Condition] = &[Condition::None, Condition::Expression, Condition::Default];

    fn word(self) -> &'static str {
        match self {
            Condition::None => "None",
            Condition::Default => "Default",
            Condition::Expression => "Expression",
        }
    }
}

/// `BpmnDirection`.
impl Word for Direction {
    const FIRST: Direction = Direction::None;
    const ITEMS: &'static [Direction] = &[Direction::None, Direction::One, Direction::Both];

    fn word(self) -> &'static str {
        match self {
            Direction::None => "None",
            Direction::One => "One",
            Direction::Both => "Both",
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/words/tests.rs"]
mod tests;
