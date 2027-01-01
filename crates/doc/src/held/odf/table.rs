//! The mark of a group that stands for a table of an OpenDocument drawing (`docs/diacraft-format.md` 3.15).
//!
//! It is held values of [`HeldGroup::Table`](super::HeldGroup::Table): two on the group ([`TableMark`]), one on each member ([`MemberMark`]). No `User` row says it, so no ShapeSheet command reaches it.
//! The `.diacraft` file and DiaCraft's data in a `.vsdx` carry it as they carry every held value.

mod member_mark;
mod stamps;
mod table_mark;

pub use member_mark::{CellMark, MemberMark};
pub use stamps::{looks_stamp, word_looks_stamp, words_stamp};
pub use table_mark::TableMark;

/// The most columns, and the most rows, a mark is read with. A table past the cell limit is never marked, so a larger number is a file made by hand.
pub(crate) const MOST_TRACKS: usize = 10_000;
