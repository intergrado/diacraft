//! The resources an activity needs before its work starts.

use crate::ids::ResourceId;

/// What an activity needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Needs {
    pub how: How,
    /// In the person's order: of alternatives, the first free one is taken.
    pub of: Vec<Need>,
}

/// Whether an activity needs everything in its list or one of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum How {
    /// All of them, taken at once.
    All,
    /// Any one of them.
    Any,
}

/// A number of units of one resource. A quantity of 0 says that the resource is not needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Need {
    pub resource: ResourceId,
    pub quantity: u32,
}
