//! Which form a version of a drawing has.

/// Which **form** a version of a drawing has: a save across formats can make the drawing what the file written reads as, and the versions before it, which Undo brings back, stay as they were read
/// from the file before. A splice compares a drawing with its file, so the two must have one form. The number tells the forms of one drawing apart, and says nothing else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Form(pub(in crate::session) u64);
