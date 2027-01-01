//! Positions in the lists of a model and a scenario, a type for each list, so that one never stands for another.

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident;)*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u32);

        impl Position for $name {
            fn at(self) -> usize {
                self.0 as usize
            }

            fn of(at: usize) -> Self {
                Self(u32::try_from(at).unwrap_or(u32::MAX))
            }
        }
    )*};
}

/// A place in a list.
pub(crate) trait Position: Copy {
    /// The place, counted from 0.
    fn at(self) -> usize;

    /// The id of the place `at`. Every list is far shorter than the largest id, which stands for all that is past it and names nothing.
    fn of(at: usize) -> Self;
}

ids! {
    /// A process: its place in [`Model::processes`](crate::Model::processes).
    ProcessId;
    /// An element: its place in [`Model::nodes`](crate::Model::nodes) and in [`Scenario::nodes`](crate::Scenario::nodes).
    NodeId;
    /// A sequence flow: its place in [`Model::flows`](crate::Model::flows) and in [`Scenario::flows`](crate::Scenario::flows).
    FlowId;
    /// A message flow: its place in [`Model::messages`](crate::Model::messages).
    MessageId;
    /// A resource: its place in [`Scenario::resources`](crate::Scenario::resources).
    ResourceId;
}
