//! A document of headings, text, lists, tables and pictures, and the web page written from it.
//!
//! The caller builds a [`Report`], block by block; a writer reads it. This crate knows nothing of a drawing and shows no word of its own: titles and
//! the heading of the contents come from the caller.
//!
//! * `report`: the document and its bounded list of blocks.
//! * `outline`: the numbers of the listed headings.
//! * `html`: the web page, and a fragment for a table cell.
//! * `markdown`: a text written in Markdown, read into blocks (the feature `markdown`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod html;
pub mod limits;
#[cfg(feature = "markdown")]
pub mod markdown;

mod anchor;
mod block;
mod error;
mod link;
mod outline;
mod picture;
mod report;
mod run;
mod table;
mod text_kind;

pub use anchor::Anchor;
pub use block::Block;
pub use error::Error;
pub use link::{Link, Target};
pub use outline::{Entry, Outline};
pub use picture::Picture;
pub use report::Report;
pub use run::{Run, Style};
pub use table::{Align, Cell, Column, Table};
pub use text_kind::TextKind;
