//! The help page of DiaCraft's programs: a table of [`Entry`] says what a page holds, and [`render`] lays it out and paints it.
//!
//! Each program has a table of its own (`diacraft-cli`'s `help/text.rs`, `diacraft`'s `args/usage.rs`). Every piece a person reads has a key and goes through a
//! [`Lookup`] that the caller gives, so this crate knows no catalog of translations. What a person types (the usage lines, the names of commands, options and
//! variables) is never looked up.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod describe;
mod entry;
mod join;
mod lookup;
mod palette;
mod spans;
mod wide;
mod wrap;
mod writer;

pub use describe::{describe, paragraphs, summary};
pub use entry::{Entry, Joint, blank, heading, lead, para, para_goes_on, row, synopsis, usage, variable};
pub use lookup::{Lookup, english};
pub use palette::Palette;
pub use writer::{Look, PIPED_WIDTH, render, width_for};
