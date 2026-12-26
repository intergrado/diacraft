//! The writer of BPMN 2.0 files: plain values become the text of a file.
//!
//! A [`model::File`] says what the file holds, with keys for references. [`Ids`] gives everything in it an id, and [`write`] makes the text. The writer knows nothing of DiaCraft's document
//! and judges nothing but what a file cannot hold.

pub mod model;

mod activity;
mod artifact;
mod closed;
mod collaboration;
mod contents;
mod data;
mod details;
mod diagram;
mod event;
mod flow;
mod gateway;
mod ids;
mod limits;
mod number;
mod out;
mod own;
mod part;
mod process;
mod refusal;
mod room;
mod root;
mod says;
mod settings;
mod writer;

pub use details::Details;
pub use event::catches;
pub use ids::{Ids, first_holder};
pub use refusal::Refusal;
pub use settings::Kept;

pub(crate) use ids::{MOST_CHARS, is_id, made_for};
pub(crate) use root::is_namespace;

use diacraft_container::xml::El;

use crate::limits::KEEP_LIMITS;

use contents::Contents;
use room::Room;
use settings::{Asked, Holders, Visit, declarations_in, plan};
use writer::Writer;

/// A file as it goes to the disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub bytes: Vec<u8>,
    /// How many characters were left out because XML does not allow them.
    pub dropped: u64,
    /// What became of the settings of other programs.
    pub settings: Kept,
    /// What became of the technical details of the standard.
    pub details: Details,
}

/// Writes `file` with the ids that [`Ids::of`] gave it. `last` is the last child of the root: the relationship that holds the simulation.
///
/// # Errors
/// A refusal in words: a reference names nothing in the file, two elements have one id, or a limit is passed. A setting of another program or a technical detail that may not stand in the file
/// or does not fit is no reason for one: it is left out, and [`Kept`] or [`Details`] says whose it is.
pub fn write(file: &model::File, ids: &Ids, last: Option<&El>) -> Result<Written, Refusal> {
    let contents = Contents::of(file);
    let holders = Holders::of(file, &contents);
    if holders.is_empty() && file.roots.is_empty() {
        return write_with(file, ids, last, &Room::default());
    }
    // The file without them says which elements it has and in which order. They go back on those, and the first in that order have the room.
    let (without, visits) = written_by(file, ids, last, &Room::default(), Some(Vec::new()))?;
    let (declarations, bytes) = (last.map_or(0, declarations_in), without.bytes.len());
    let (room, settings, details) =
        plan(&Asked { file, contents: &contents, ids, holders: &holders, visits: &visits, declarations, bytes }, &KEEP_LIMITS);
    details::check(root::target(file), &room, ids, &visits)?;
    Ok(Written { settings, details, ..write_with(file, ids, last, &room)? })
}

/// [`write`], with what the file holds besides.
fn write_with(file: &model::File, ids: &Ids, last: Option<&El>, room: &Room) -> Result<Written, Refusal> {
    written_by(file, ids, last, room, None).map(|(written, _)| written)
}

/// Writes `file` with `room` beside it. → the file, and its elements in their order when `visits` is a list for them.
fn written_by(file: &model::File, ids: &Ids, last: Option<&El>, room: &Room, visits: Option<Vec<Visit>>) -> Result<(Written, Vec<Visit>), Refusal> {
    let has_several_pages = file.pages.len() > 1;
    let way_out = |refusal: Refusal| refusal.with_the_way_out(has_several_pages);
    // Nothing is made of a file past a limit. What is written calls itself for each sub-process in another, so the depth is held here too.
    limits::check(file, &limits::TABLE).map_err(way_out)?;
    let contents = Contents::of(file);
    closed::check(file, &contents, ids)?;
    let mut writer = Writer::new(file, ids, &contents, room);
    writer.out.visits = visits;
    writer.definitions(last);
    let visits = writer.out.visits.take().unwrap_or_default();
    Ok((writer.out.finish().map_err(way_out)?, visits))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/write/tests.rs"]
mod tests;
