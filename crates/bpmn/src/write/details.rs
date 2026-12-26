//! The technical details of the standard on their way back into a file.
//!
//! **An entry of a drawing is as hostile as a file.** Each detail is measured and tested before it is copied, and what may not stand in the file is left out and told by its holder. No value and
//! no text of a detail is in what is told, nor in an error.

mod beside;
mod build;
mod check;
mod claims;
mod detail;
mod ends;
mod fitting;
mod fittings;
mod inner;
mod own;
mod piece;
mod plan;
mod references;
mod roots;
mod rows;
mod settle;
mod triggers;

pub(super) use build::Built;
pub(super) use check::check;
pub(super) use claims::{Claim, Claims};
pub(super) use fittings::Fittings;
pub(super) use inner::is_of_model;
pub(super) use plan::{Asked, Plan};
pub(super) use roots::ones;
pub(super) use rows::said_by;

use super::model::Key;

/// What became of the technical details in a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Details {
    /// How many details the file has: attributes and children, and each root element as one.
    pub written: u64,
    /// The holders of a detail that is not in the file, each once, in the order of [`Kept::left_out`](super::Kept::left_out): it has no place there, may not stand there, names what is not
    /// there, or did not fit.
    pub left_out: Vec<Key>,
}
