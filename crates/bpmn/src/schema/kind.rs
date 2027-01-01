//! What a reference of the standard may lead to, by the names of the elements.

use super::layers::{ACTIVITIES, DEFINITIONS};

/// What a reference leads to. The schema's types say only that a reference is one, and the standard's text says of what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Activity,
    /// An element of any name.
    Any,
    CategoryValue,
    Collaboration,
    CorrelationKey,
    CorrelationProperty,
    /// Whatever holds data: an object, a store, a property, an input or an output.
    Data,
    EndPoint,
    Error,
    Escalation,
    EventDefinition,
    InputSet,
    Interface,
    Item,
    LinkDefinition,
    Message,
    MessageFlow,
    /// An operation, which stands in an interface.
    Operation,
    OutputSet,
    Participant,
    Process,
    Resource,
    ResourceParameter,
    Signal,
}

impl Kind {
    /// The names of the elements that such a reference may lead to. None for [`Kind::Any`], which asks for no name.
    pub fn names(self) -> &'static [&'static str] {
        match self {
            Kind::Activity => ACTIVITIES,
            Kind::Any => &[],
            Kind::CategoryValue => &["categoryValue"],
            Kind::Collaboration => &["choreography", "collaboration", "globalChoreographyTask", "globalConversation"],
            Kind::CorrelationKey => &["correlationKey"],
            Kind::CorrelationProperty => &["correlationProperty"],
            Kind::Data => &[
                "dataInput",
                "dataObject",
                "dataObjectReference",
                "dataOutput",
                "dataStore",
                "dataStoreReference",
                "inputDataItem",
                "outputDataItem",
                "property",
            ],
            Kind::EndPoint => &["endPoint"],
            Kind::Error => &["error"],
            Kind::Escalation => &["escalation"],
            Kind::EventDefinition => DEFINITIONS,
            Kind::InputSet => &["inputSet"],
            Kind::Interface => &["interface"],
            Kind::Item => &["itemDefinition"],
            Kind::LinkDefinition => &["linkEventDefinition"],
            Kind::Message => &["message"],
            Kind::MessageFlow => &["messageFlow"],
            Kind::Operation => &["operation"],
            Kind::OutputSet => &["outputSet"],
            Kind::Participant => &["participant"],
            Kind::Process => &["process"],
            Kind::Resource => &["resource"],
            Kind::ResourceParameter => &["resourceParameter"],
            Kind::Signal => &["signal"],
        }
    }

    /// Whether such a reference leads to a root element that is kept by itself.
    pub(crate) fn is_of_root(self) -> bool {
        matches!(
            self,
            Kind::CorrelationProperty
                | Kind::EndPoint
                | Kind::Error
                | Kind::Escalation
                | Kind::EventDefinition
                | Kind::Interface
                | Kind::Item
                | Kind::LinkDefinition
                | Kind::Message
                | Kind::Operation
                | Kind::Signal
        )
    }

    /// Whether such a reference may lead to an element called `local`.
    pub fn is_of(self, local: &str) -> bool {
        self == Kind::Any || self.names().contains(&local)
    }
}
