//! The name of a rule or a vector as a test needs it in a string, letter by letter ([`id!`](crate::id)).
//!
//! The export of the public tree takes the ids of our own notes out of every text, for no reader has the notes. A rule of a check that the program ships has a name of the same form, and a test that
//! looks it up needs the whole of it: written in two halves it is no id to the export.

/// The name of the rule `$number` of the set `$set`: `id!("AB", "01")` is the two with a hyphen between them, a constant text.
#[macro_export]
macro_rules! id {
    ($set:literal, $number:literal) => {
        concat!($set, "-", $number)
    };
}
