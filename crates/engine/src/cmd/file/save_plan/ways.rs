//! **The way out for a drawing that one type of file refuses for its size**: the types that take it, named first in the refusal, where a window that cuts a long message still shows them.

use std::path::Path;

use diacraft_container::limits::{MAX_PART_BYTES, MAX_XML_NODES};
use diacraft_doc::{Document, Format, PartRole};
use diacraft_sheetxml::model::{OPEN_PART_BYTES, SaveCaps, SaveFigures, save_check_within, save_figures};

use super::SaveAsk;
use super::room::{Needs, makes_room};
use crate::cmd::file::Target;
use crate::error::{EngineError, NotMade};
use crate::file::{FileFormat, OpenFile};
use crate::odgfile::save::MEMORY_WAY_OUT;
use crate::session::saving::SaveInputs;

/// The items and the bytes a page of a VSDX file may have as it is read, and the items of one shape of it, which is read as one tree. The writer refuses a larger page or shape before it makes it.
pub(super) const PAGE_ITEMS: u64 = diacraft_vsdx::MAX_PART_ITEMS as u64;
pub(super) const PAGE_BYTES: u64 = MAX_PART_BYTES;
pub(super) const SHAPE_ITEMS: u64 = MAX_XML_NODES as u64;

/// The refusal `not` of a save of `s`, **with the types that take the drawing named first** when it is one of a size. Nothing is added when no type takes it.
pub(super) fn named_first(s: &SaveInputs, path: &Path, ask: SaveAsk, not: NotMade) -> EngineError {
    let of_a_size = !matches!(not, NotMade::Refused(_));
    let refusal = EngineError::from(not);
    let refused = if ask.by_extension { format_of(Target::of_path(path)) } else { s.source().and_then(OpenFile::format) };
    match (refusal, refused.filter(|_| of_a_size)) {
        // The types are named by whether they take this drawing, so what the save of an `.odg` says of any drawing is left out.
        (EngineError::Failed { cmd, msg }, Some(refused)) => {
            EngineError::Failed { cmd, msg: with_the_way_out(s, refused, msg.replace(MEMORY_WAY_OUT, "")) }
        }
        (other, _) => other,
    }
}

/// `words` after the types that take the drawing.
fn with_the_way_out(s: &SaveInputs, refused: FileFormat, words: String) -> String {
    // The endings alone go into the sentence, which is translated: nothing in it is a word of one language.
    let named = that_take(s, refused).join(" / ");
    if named.is_empty() {
        return words;
    }
    format!(crate::said!("the drawing is too large for this type of file, so save it as {named} (Save As): {words}"), named = &named, words = &words)
}

/// The types a drawing that is too large for a `refused` file is saved as: DiaCraft's own, which writes what is alike once, and a VSDX type.
fn that_take(s: &SaveInputs, refused: FileFormat) -> Vec<&'static str> {
    let doc = s.document();
    let figures = save_figures(doc);
    let (own, vsdx) = names(s, doc);
    let by_vsdx = refused != FileFormat::Vsdx && vsdx_takes(s, doc, &figures);
    // The check of DiaCraft's own type costs what a save does, so it is made only when no VSDX type is sure to take the drawing.
    let by_own = refused != FileFormat::Diacraft && own_takes(s, doc, &figures, !by_vsdx);
    [by_own.then_some(own), by_vsdx.then_some(vsdx)].into_iter().flatten().collect()
}

/// Whether a save as a VSDX type has the room, once it let go of what it may, its largest page is one the reader opens and the data of another format that the drawing carries fits in it.
fn vsdx_takes(s: &SaveInputs, doc: &Document, figures: &SaveFigures) -> bool {
    let within = |(items, bytes): (u64, u64)| items <= PAGE_ITEMS && bytes <= PAGE_BYTES;
    // The figures say more of a page than it has, so past them the page is made as the writer makes it.
    let says_so = figures.child_items <= SHAPE_ITEMS && within((figures.part_items, figures.part_bytes));
    let splice = s.source().and_then(OpenFile::format) == Some(FileFormat::Vsdx);
    // A file made whole from the drawing: whether the drawing is the one that was read.
    let whole = (!splice).then(|| s.content_unchanged() == Some(true));
    let fits = says_so || diacraft_vsdx::largest_part(doc, whole).is_some_and(within);
    fits && makes_room(s, Needs::to_write(doc, doc, s.source(), whole).least).is_some() && diacraft_vsdx::carried_data_fits(doc)
}

/// Whether a save as a `.diacraft` file has the room: by the drawing's figures, and, when they do not say so and `ask` does, by the save's own check.
fn own_takes(s: &SaveInputs, doc: &Document, figures: &SaveFigures, ask: bool) -> bool {
    let Ok(limits) = diacraft_native::Limits::for_save(s.held_memory().total()) else { return false };
    // The figures count every sheet whole, and the file writes what is alike once, a part at a time: no more room is asked for than a part of the most an open reads takes, made and packed.
    let needed = figures.package_bytes.min(2 * OPEN_PART_BYTES);
    let has_room = needed.saturating_add(figures.blob_bytes) <= limits.max_memory;
    has_room && (crate::session::saveable::fits_an_open(figures) || (ask && save_check_within(doc, &SaveCaps::open()).is_ok()))
}

/// The endings of DiaCraft's own file and of a VSDX file for the drawing's kind of document. A VSDX file keeps a macro project only in a type that allows macros.
fn names(s: &SaveInputs, doc: &Document) -> (&'static str, &'static str) {
    let macros = doc.parts.iter().any(|part| part.format == Format::Vsdx && part.role == PartRole::MacroProject);
    let template = matches!(s.source().and_then(OpenFile::extension), Some("vstx" | "vstm" | "otg" | "diacraft-template"));
    match (s.is_stencil(), template, macros) {
        (true, _, false) => (".diacraft-stencil", ".vssx"),
        (true, _, true) => (".diacraft-stencil", ".vssm"),
        (false, true, false) => (".diacraft-template", ".vstx"),
        (false, true, true) => (".diacraft-template", ".vstm"),
        (false, false, false) => (".diacraft", ".vsdx"),
        (false, false, true) => (".diacraft", ".vsdm"),
    }
}

/// The format of the file a name says to write.
pub(super) fn format_of(target: Target) -> Option<FileFormat> {
    match target {
        Target::Diacraft(_) => Some(FileFormat::Diacraft),
        Target::Vsdx(_) => Some(FileFormat::Vsdx),
        Target::Odg(_) => Some(FileFormat::Odg),
        Target::Drawio | Target::DrawioImage(_) => Some(FileFormat::Drawio),
        Target::Excalidraw => Some(FileFormat::Excalidraw),
        Target::Bpmn => Some(FileFormat::Bpmn),
        Target::Mermaid | Target::Other => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/file/save_plan/ways/tests.rs"]
mod tests;
