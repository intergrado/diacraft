//! What an event waits for or tells.

/// The trigger of an event. A signal and a link carry the name that joins the event that tells it to the events that wait for it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Trigger {
    /// A plain event.
    #[default]
    None,
    Message,
    Timer,
    Signal(String),
    Link(String),
    Error,
    /// An end event that ends its whole process or sub-process.
    Terminate,
    /// Any other trigger: a condition, an escalation, a cancel or a compensation. It happens by its time or its probability, as an event
    /// of any trigger does. After an event-based gateway it is a condition.
    Other,
}

impl Trigger {
    /// The name of its signal, if it is one.
    pub(crate) fn signal(&self) -> Option<&str> {
        if let Self::Signal(name) = self { Some(name) } else { None }
    }

    /// The name of its link, if it is one.
    pub(crate) fn link(&self) -> Option<&str> {
        if let Self::Link(name) = self { Some(name) } else { None }
    }
}
