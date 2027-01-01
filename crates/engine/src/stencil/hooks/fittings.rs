//! **Drain, waste and vent parts that join**, DiaCraft's own rule: a part dropped or moved to a free
//! end of another goes there, takes its size and follows it. A join is formulas in the part's own cells and a number in its `User.JoinEnd`; a pipe's end is glued as any line's is. So
//! a file holds what the window shows, and the join is in the undo step of the edit that made it.
//!
//! [`arrive`] says when a part joins, [`take`] and [`choose`] what it takes of the end it joins, and [`join`] writes it. [`cut`] cuts a part into the pipe it was dropped on,
//! and [`menu`] is the items that join a part without a pointer and let it go. [`follow`] runs after every edit: a part moved by itself lets go, and a join
//! whose ends look another way is written again. [`parts`] reads the parts of a page, by their cells and never by their master.

mod arrive;
mod changed;
mod choose;
mod copied;
mod cut;
mod facing;
mod follow;
mod frames;
mod join;
mod let_go;
mod lists;
mod menu;
mod parts;
mod take;
mod unlike;
mod words;

pub(super) use arrive::{dropped, moved};
pub(super) use copied::freed;
pub(super) use cut::cut_pipe;
pub(super) use follow::follow;
pub(crate) use menu::{JOIN_NEAREST, LET_GO, NEXT_END};
pub(super) use take::pipe_glued;
pub(super) use unlike::{sizes_of, unlike_ends};

/// A part that joined another, as an answer tells it. The ends are counted from 0.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fitted {
    /// The part that arrived.
    pub id: u32,
    pub end: u32,
    /// The part it joined.
    pub to: u32,
    pub to_end: u32,
    /// The text of its size at that end.
    pub size: String,
    /// Whether its sides are swapped.
    pub swapped: bool,
}

/// What became of the parts that a drop or a move brought.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Arrived {
    pub fitted: Vec<Fitted>,
    pub notes: Vec<String>,
}

/// A place or a direction on a page or in a shape, in drawing units.
type Point = (f64, f64);

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/hooks/fittings/tests.rs"]
mod tests;
