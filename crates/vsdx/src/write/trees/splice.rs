//! A save into a page or master part that writes what changed and copies the bytes of the rest.
//!
//! A first walk over the part gives the places of its root, its two lists and each of their rows ([`PartSpans`]). Then the part is written: what stands beside the rows as it was, and the rows in the
//! order of the new model ([`ListSpans::splice`](list_spans::ListSpans::splice)), with the rules that the patch of a tree has (`patch.rs`). What is held beside the part and the text written is the
//! tree of one row, whatever the part holds.

mod list_spans;
mod part_spans;
mod splice_out;
mod tags;

use diacraft_doc::{Connect, Connects, Shape, ShapeList};

use super::build::{PartRoom, connects_el, one_tree, shapes_el, with_prefix};
use super::par::Rewrite;
use super::part_row::PartRow;
use crate::ns::{NS_REL, Scope};
use crate::write::{R, WriteError};
use part_spans::PartSpans;
use splice_out::SpliceOut;

/// The rows that a list had and the rows it has.
struct Rows<'r, T> {
    base: Vec<&'r T>,
    now: Vec<&'r T>,
    /// No row had is one of the rows the list has: each of them goes, and every row is written new ([`Rewrite::anew`]).
    anew: bool,
}

/// The part of `job`, whose bytes are `bytes`, with the shapes and the connects that differ written and every other byte copied. `None` for a part in UTF-16, whose text has no places in the bytes:
/// it is written whole ([`Rewrite::run`]).
pub(in crate::write) fn splice(job: &Rewrite<'_>, bytes: &[u8]) -> R<Option<Vec<u8>>> {
    let written = job.written_connects();
    let shapes: Rows<'_, Shape> =
        Rows { base: job.shapes.0.iter().map(|shape| &**shape).collect(), now: job.shapes.1.iter().map(|shape| &**shape).collect(), anew: job.anew };
    let connects: Rows<'_, Connect> = Rows { base: written.0.iter().collect(), now: written.1.iter().collect(), anew: false };
    let Some(spans) = PartSpans::read(&job.part, job.root, bytes, &shapes.base, &connects.base)? else { return Ok(None) };
    // The part holds what the file has of it, and what the shapes made new add is held to what is left of what a read takes of one part.
    let _room = PartRoom::enter_by_shape(spans.items, bytes.len() as u64);
    let (binds_r, _r) = job.bind_r(&spans.root.head);
    let binding = if binds_r { format!(" xmlns:r=\"{NS_REL}\"") } else { String::new() };
    let mut out = SpliceOut::begin(&job.part, bytes)?;
    let is_filled = (spans.shapes.is_none() && !shapes.now.is_empty()) || (spans.connects.is_none() && !connects.now.is_empty());
    out.copy(0..spans.root.start.start)?;
    out.open(&spans.root, &binding, is_filled)?;
    write_inside(&spans, &shapes, &connects, &mut out)?;
    out.close(&spans.root, is_filled)?;
    out.copy(spans.root.end.end..bytes.len())?;
    Ok(Some(out.finish()))
}

/// Writes what stands in the root: the lists where the part has them, everything else as it is, a `Shapes` that the part lacks first and a `Connects` that it lacks last.
fn write_inside(spans: &PartSpans, shapes: &Rows<'_, Shape>, connects: &Rows<'_, Connect>, out: &mut SpliceOut<'_>) -> R<()> {
    let scope = Scope::empty().enter(&spans.root.head);
    let prefix = spans.root.head.prefix();
    if spans.shapes.is_none() {
        if !shapes.base.is_empty() {
            return Err(WriteError::Mismatch("a part lacks the shapes the model was read from"));
        }
        if !shapes.now.is_empty() {
            let mut list = shapes_el(&ShapeList::default(), 0)?;
            with_prefix(&mut list, prefix);
            write_new_list(&list.name, prefix, &shapes.now, out)?;
        }
    }
    // The two stand in either order.
    let connects_first =
        matches!((&spans.shapes, &spans.connects), (Some(shapes), Some(connects)) if connects.tags.start.start < shapes.tags.start.start);
    let mut from = spans.root.start.end;
    for is_connects in [connects_first, !connects_first] {
        let Some(list) = (if is_connects { &spans.connects } else { &spans.shapes }) else { continue };
        out.copy(from..list.tags.start.start)?;
        if is_connects {
            list.splice(out, &scope, connects)?;
        } else {
            list.splice(out, &scope, shapes)?;
        }
        from = list.tags.end.end;
    }
    out.copy(from..spans.root.end.start)?;
    if spans.connects.is_none() {
        if !connects.base.is_empty() {
            return Err(WriteError::Mismatch("a part lacks the connects the model was read from"));
        }
        if !connects.now.is_empty() {
            let mut list = connects_el(&Connects::new());
            with_prefix(&mut list, prefix);
            write_new_list(&list.name, prefix, &connects.now, out)?;
        }
    }
    Ok(())
}

/// Writes a list called `name` that the part has none of: each row is made, written and let go of.
fn write_new_list<T: PartRow>(name: &str, prefix: &str, rows: &[&T], out: &mut SpliceOut<'_>) -> R<()> {
    out.start_tag(name)?;
    for row in rows {
        out.put(&one_tree(0, || row.made(prefix))?)?;
    }
    out.end_tag(name)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/trees/splice/tests.rs"]
mod tests;
