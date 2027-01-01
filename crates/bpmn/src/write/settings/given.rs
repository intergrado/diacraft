//! A part of what a holder has, with the element that it goes back on.

use crate::model::Part as Kept;
use crate::write::model::Key;
use crate::write::part::Place;

/// A part of what a holder has.
#[derive(Clone, Copy)]
pub(in crate::write) struct Given<'a> {
    pub(in crate::write) holder: Key,
    pub(in crate::write) part: &'a Kept,
    /// The element it goes back on. `None` when such a holder has none for it.
    pub(super) at: Option<Place>,
    /// What the drawing calls that element, when it has no name but the one that its details may have.
    pub(super) name: Option<&'a str>,
}

impl Given<'_> {
    /// What the element is called: by the details, or else by the drawing.
    pub(super) fn called(&self) -> Option<&str> {
        self.part.name().or(self.name).map(str::trim)
    }

    /// Whether it says the same of the element as `other`. With `has_one_name` a name that one of them alone has among its details is none that the other lacks.
    pub(super) fn says_the_same_as(&self, other: &Given<'_>, has_one_name: bool) -> bool {
        self.part.says_the_same_as(other.part) || has_one_name && self.part.says_the_same_unnamed(other.part)
    }
}
