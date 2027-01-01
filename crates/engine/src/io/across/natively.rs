//! The objects a VSDX file holds once, as embeddings (the mirror of the `.odg` side).
//!
//! A drawing of an `.odg` (or of a `.diacraft` file made from one) that holds an object frame is written to a VSDX type from the model, and **the object goes in as a real embedding**: the file's
//! `oleObject` part, which the carrier of DiaCraft's data then leaves out of what rides (`diacraft_vsdx::Written::natively`). The drawing keeps the part the embedding was written from (`Object 1`, the
//! `.odg`'s own file of the object), and the file's baseline holds the model's parts. A Save into the file is a splice, which judges what rides by comparing the drawing with the baseline: an *edit*
//! (a shape moved) rewrites DiaCraft's part from the drawing, and **the object's file, which the drawing holds and the file does not carry, would
//! ride along a second time** beside the embedding if the save did not leave it out.
//!
//! * [`without_parts`]: the drawing, and the baseline it is compared with, **as the file holds them**: without the parts of the objects that went natively. The save that wrote the file says which
//!   they were; `OpenFile` keeps the names, and every save into the file leaves them out of what the writer is given, as the model writer left them out of what rides. The drawing keeps the parts: a
//!   `.diacraft` file saved from it holds the object. **A part that a frame names which names no row of the file stays**: an undo brought that frame back, the file may have let its object go
//!   since, and the writer tells whether it holds it.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::package::{entry_names_of, is_object_frame};
use diacraft_doc::{Document, Format, MAX_SHAPE_DEPTH, SharedVec};
use diacraft_opc::name::lenient_decode;

/// Whether `doc` holds a part of the other format with one of these names: the walk that tells a drawing which needs no copy.
fn holds_any(doc: &Document, names: &HashSet<&str>) -> bool {
    doc.parts.iter().any(|part| part.format != Format::Vsdx && names.contains(&*part.name))
}

/// Those of `names` that an object frame of `doc` says which names no row of a VSDX file.
fn said_by_frames(doc: &Document, names: &HashSet<&str>) -> HashSet<String> {
    let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk().to_depth(MAX_SHAPE_DEPTH)).map(|(shape, _)| shape);
    let frames = shapes.filter(|shape| shape.foreign.as_ref().is_some_and(|foreign| foreign.rel_id.is_none()) && is_object_frame(shape));
    let said = frames.flat_map(|frame| entry_names_of(frame).unwrap_or_default()).map(|said| said.strip_prefix("./").unwrap_or(said));
    said.flat_map(|name| [name.to_owned(), lenient_decode(name)]).filter(|name| names.contains(name.as_str())).collect()
}

/// `doc` without the parts of the other format that `names` call, which a VSDX file holds as embeddings (`OpenFile::natively`), but for those that a frame says which names no row
/// ([`said_by_frames`]). `doc` itself, uncopied, when nothing goes, or when `names` is empty (the file was read from the disk, or wrote no embedding). A copy shares every page and master with `doc`.
/// **Only parts of the other format**: a VSDX part of the same name is the file's own.
pub(crate) fn without_parts<'d>(doc: Cow<'d, Document>, names: &[Arc<str>]) -> Cow<'d, Document> {
    crate::tally::io::natively_looked_for();
    if names.is_empty() {
        return doc;
    }
    let mut named: HashSet<&str> = names.iter().map(|name| &**name).collect();
    if !holds_any(&doc, &named) {
        return doc;
    }
    let said = said_by_frames(&doc, &named);
    named.retain(|name| !said.contains(*name));
    if !said.is_empty() && !holds_any(&doc, &named) {
        return doc;
    }
    let mut copy = doc.into_owned();
    let kept: Vec<_> = copy.parts.iter().filter(|part| part.format == Format::Vsdx || !named.contains(&*part.name)).cloned().collect();
    copy.parts = SharedVec::from_vec(kept);
    Cow::Owned(copy)
}

/// What the file holds natively once a save into it is written: the names the file held before, and the ones this save wrote as embeddings, each once and in the order they were found.
pub(crate) fn union(before: &[Arc<str>], now: &[Arc<str>]) -> Arc<[Arc<str>]> {
    let mut seen: HashSet<&str> = HashSet::new();
    before.iter().chain(now).filter(|name| seen.insert(&***name)).cloned().collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/natively/tests.rs"]
mod tests;
