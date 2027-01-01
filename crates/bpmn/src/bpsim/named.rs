//! What a name in simulation data stands for in the file.

/// A thing of the file that simulation data names, by its number there: the same thing has the same number on every page that shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// An activity, an event, a gateway or another shape, as [`Node::number`](crate::model::Node::number) has it. A page may not show it.
    Node(usize),
    /// A flow, as [`Link::number`](crate::model::Link::number) has it. A page may not show it.
    Flow(usize),
    /// A process, as [`Pool::number`](crate::model::Pool::number) and [`Page::process`](crate::model::Page::process) have it.
    Process(usize),
    /// A resource, by its place in [`Drawing::resources`](crate::Drawing::resources).
    Resource(usize),
    /// The role `number` of the file, which stands on the activity `node`, and the resource it refers to, when that is one of the file.
    Role { number: usize, node: usize, resource: Option<usize> },
}
