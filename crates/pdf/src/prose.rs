//! A report of text, tables and pictures laid out on sheets of paper.
//!
//! [`plan`] says where everything stands and [`sheets`] gives the sheets one by one, as plain values ([`Sheet`]), which draw nothing. [`write`] writes them as a PDF file: the letters
//! as text that can be selected and searched, each picture drawn from its page with a link over each shape that [`ShapeLinks`] names, the links, the bookmarks, a tag tree for a screen
//! reader and the report's title, and no date. The text is laid out by `diacraft_text` in the faces of the font database the caller gives. How a report looks is this project's own
//! (`style`).

mod band;
mod bookmarks;
mod breaks;
mod contents;
mod flow;
mod lay;
mod links;
mod paint;
mod pieces;
mod press;
mod prose_error;
mod prose_options;
mod shape_links;
mod sheet;
mod stand;
mod style;
mod table;
mod tags;
mod walk;
mod write;

pub use lay::{Place, Plan, plan, sheets};
pub use prose_error::ProseError;
pub use prose_options::{Paper, ProseOptions};
pub use shape_links::{ShapeLink, ShapeLinks};
pub use sheet::{Item, LinkTo, Part, Sheet, Tag};
pub use write::{Pictures, ProsePdf, ProseWrite, write};
