//! What the drain parts say: of their sizes, of a cut that was not made and of an item of their menu that cannot be done.

/// The most characters of a part's name that a note holds.
const MAX_NAME: usize = 120;

/// A pipe whose end or layer is locked is not cut.
pub(super) const PIPE_LOCKED: &str = "The pipe is locked. It was not cut.";

/// Join to Nearest End found none within its reach.
pub(super) const NONE_NEAR: &str = "No free end is near this part.";

/// Join to Nearest End found only ends of parts that hang on this one.
// i18n: A part is a pipe fitting or another piece that is joined to others.
pub(super) const HELD_BY_THIS: &str = "This part already holds the other one.";

/// Join by Next End found no other own end that is free.
// i18n: A part is a pipe fitting or another piece that is joined to others.
pub(super) const NO_OTHER_END: &str = "No other end of this part is free.";

/// Join by Next End or Let Go on a part that is not joined.
// i18n: A part is a pipe fitting or another piece that is joined to others.
pub(super) const NOT_JOINED: &str = "This part is not joined.";

/// A locked part, or one on a locked layer, is not joined.
// i18n: A part is a pipe fitting or another piece that is joined to others.
pub(super) const PART_LOCKED: &str = "This part is locked and was not joined.";

/// The name of a part as a note says it.
fn called(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() { "This part".to_owned() } else { name.chars().take(MAX_NAME).collect() }
}

/// A part called `name` has no size `wanted`, that of the end it joined, and keeps `own`.
pub(super) fn lacks(name: &str, wanted: &str, own: &str) -> String {
    let name = called(name);
    format!(
        crate::said!("{name} has no {wanted} size. It joined at {own}: put a Reducer between the two."),
        name = &name,
        wanted = &wanted,
        own = &own
    )
}

/// A part called `name` without the size `wanted` of the pipe under it is not cut into it.
pub(super) fn no_size_to_cut(name: &str, wanted: &str) -> String {
    let name = called(name);
    format!(crate::said!("{name} has no {wanted} size. The pipe was not cut."), name = &name, wanted = &wanted)
}

/// Half of the run of the part `name` does not fit between the pointer's place and each end of the pipe.
pub(super) fn too_short(name: &str) -> String {
    let name = name.trim();
    let name: String = if name.is_empty() { "part".to_owned() } else { name.chars().take(MAX_NAME).collect() };
    format!(crate::said!("The pipe is too short for this {name}. It was not cut."), name = &name)
}

/// An end of the size `own` is joined to one of the size `other`.
pub(super) fn unlike(own: &str, other: &str) -> String {
    format!(crate::said!("This {own} end is joined to a {other} end."), own = &own, other = &other)
}
