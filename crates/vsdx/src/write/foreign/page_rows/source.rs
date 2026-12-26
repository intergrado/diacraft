//! Who has the part that a shape says its ids belong to.

/// Who has the part that a shape says its ids belong to ([`Leads::source`](super::Leads::source)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) enum Source {
    /// The file has it under that name: the ids of the shape are those of its rows.
    File,
    /// The drawing alone: the file has the part no more, or another page has its name there.
    Drawing,
}
