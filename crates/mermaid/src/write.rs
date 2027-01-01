//! A page in plain values written as a flowchart's text.
//!
//! [`write()`] takes a [`Page`] and gives a text that [`read`](crate::read) opens as the same flowchart: it is read back and compared before it is handed over. Nothing here knows of a
//! drawing. The order of the items is the order of the drawing from back to front, and a subgraph stands before its members.

mod check;
mod dress;
mod escape;
mod forms;
mod guard;
mod ids;
mod meant;
mod text;

pub use ids::is_plain_id;

use crate::arrow::{Mark, Stroke};
use crate::error::Error;
use crate::header::Direction;
use crate::outline::{Outline, named};

use meant::Meant;

/// The names a node keeps that are written with their brackets and not with `@{ shape: ... }`.
const BRACKETED: [&str; 5] = ["odd", "lean-l", "trap-b", "dbl-circ", "rounded"];

/// A page as a flowchart shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub direction: Direction,
    /// The alt text title, empty for none.
    pub title: String,
    /// The alt text description, empty for none.
    pub description: String,
    /// The nodes and subgraphs, in the order of their shapes from back to front.
    pub items: Vec<Item>,
    /// The links, in the order of their connectors.
    pub links: Vec<Join>,
}

/// A node or a subgraph.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Letters, digits and `_`, as [`is_plain_id`] has it or `n` and a number, and no other item's.
    pub id: String,
    /// The text of a node, or the title of a subgraph, with an LF between two lines. Empty for none.
    pub label: String,
    /// The place of the subgraph that holds it in [`Page::items`], which is before its own.
    pub parent: Option<usize>,
    pub form: Form,
    pub style: Dress,
}

/// What an item is written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Subgraph,
    /// A node in the brackets of the outline, or with its short name where it has none.
    Outline(Outline),
    /// A node written `@{ shape: ... }` with this name, which is one that a flowchart's shapes have.
    Named(&'static str),
}

/// A link between two items.
#[derive(Clone, Debug, PartialEq)]
pub struct Join {
    /// The places of its ends in [`Page::items`].
    pub from: usize,
    pub to: usize,
    pub stroke: Stroke,
    /// The mark at `from`. A mark there with none at `to` is written the other way round.
    pub begin: Option<Mark>,
    pub end: Option<Mark>,
    /// As [`Item::label`]. An invisible link shows none.
    pub label: String,
    pub style: Dress,
}

/// The look a shape sets itself. An empty one writes no line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dress {
    pub fill: Option<Tint>,
    pub stroke: Option<Tint>,
    /// The width of the line, in points.
    pub stroke_width: Option<f64>,
    pub is_dashed: bool,
    /// The color of the text, red, green, blue and how opaque.
    pub color: Option<[u8; 4]>,
    pub is_bold: bool,
    pub is_italic: bool,
}

/// What an item is filled or lined with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    /// No fill, or no line.
    Nothing,
    /// Red, green, blue and how opaque.
    Color([u8; 4]),
}

/// How a node that keeps the short name `name` is written, and the outline the reader draws for it. `None` for a name the reader does not keep on a shape.
#[must_use]
pub fn kept_form(name: &str) -> Option<(Form, Outline)> {
    let asked = named(name);
    let short = asked.kept?;
    let form = if BRACKETED.contains(&short) { Form::Outline(asked.outline) } else { Form::Named(short) };
    Some((form, asked.outline))
}

/// Writes `page` as a flowchart, the lines of the text ended by LF.
///
/// # Errors
/// A refusal in words: the page is past a limit of the reader, holds what no flowchart has, or its text would not open again as it is meant.
pub fn write(page: &Page) -> Result<String, Error> {
    guard::check(page)?;
    let meant = Meant::of(page);
    let text = text::make(&meant)?;
    check::opens_again(&meant, &text)?;
    Ok(text)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/write/tests.rs"]
mod tests;
