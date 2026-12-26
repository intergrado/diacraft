//! An end of a connector whose glue id is written again.

/// An end of a connector of the file glued to one of the four standard points of a shape whose flips changed, or of a group whose side ids changed: its glue id is written again (the ids
/// beside exactly one flip, and the ids of a group's sides).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Renumber {
    /// The ordinal of the connector's element, and which end.
    pub ord: u32,
    pub start: bool,
    /// The ordinal of the element it is glued to, and the row of the point.
    pub target: u32,
    pub row: u32,
    /// The id the end is named by now, when the group it is glued to is numbered by the sides its rows are on and the file numbered it another way (or the other way round): written as it is.
    /// `None` for an end whose id follows from the flips of its shape.
    pub id: Option<u32>,
}
