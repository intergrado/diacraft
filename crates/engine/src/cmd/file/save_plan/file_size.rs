//! **How large the VSDX file of a drawing is**, known before any of it is made: its text by the writer's own count, its pictures, the file it is made from, and the largest tree of its pages.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Format};
use diacraft_opc::name::fold;
use diacraft_sheetxml::model::{SaveFigures, save_figures, without_shapes};
use diacraft_vsdx::{ContentSize, STREAM_FROM_BYTES, content_sizes};

use super::ways::{PAGE_BYTES, PAGE_ITEMS, SHAPE_ITEMS};

/// What a tree costs for each XML item while a page is read, with the [`TREE_ITEM_TEXT`] bytes of text that an item of a drawing has at the most: about 140 bytes for every tree a drawing
/// is. A tree of long texts holds the rest of them besides.
const TREE_ITEM_BYTES: u64 = 150;
const TREE_ITEM_TEXT: u64 = 40;

/// The bytes from which a page is written, changed and read back one shape at a time. A page of fewer is one tree.
const BY_SHAPE_FROM: u64 = STREAM_FROM_BYTES as u64;

/// The parts that every file has and no figure of the drawing says (the list of types, the relationships, the properties, the theme), and what the archive and the relationships of a page or master
/// take, in bytes.
const EVERY_FILE: u64 = 256 << 10;
const EVERY_PART: u64 = 1 << 10;

/// How large the file of a save is, in bytes.
#[derive(Clone, Debug, Default)]
pub(super) struct FileSize {
    /// The file the drawing stands on, as the session holds it.
    pub stands_on: u64,
    /// That file inflated, but for the parts that the drawing holds too, when the new one is made from it by a splice.
    pub before: u64,
    /// The text of every part.
    pub text: u64,
    /// The pictures and the parts that are kept as they are, which the drawing holds.
    pub blobs: u64,
    /// Those of them that a package holds a copy of. The kept parts are the drawing's own bytes in it.
    pub pictures: u64,
    /// Each page and then each master; the largest that a file takes, alone, when one is larger.
    pub parts: Vec<ContentSize>,
    /// The tree of the document part.
    pub document_tree: u64,
}

impl FileSize {
    /// The file of `doc`, for a drawing that stands on the file in `stands_on`: it is made from that by a splice when `whole` is `None`, and else whole from the drawing, as
    /// [`content_sizes`] takes it.
    pub(super) fn of(doc: &Document, stands_on: Option<&[u8]>, whole: Option<bool>) -> FileSize {
        let figures = save_figures(doc);
        let parts = content_sizes(doc, whole).unwrap_or_else(|| vec![largest_taken(&figures)]);
        let heads = save_figures(&without_shapes(doc));
        let every = EVERY_FILE.saturating_add(EVERY_PART.saturating_mul(count(doc.pages.len().saturating_add(doc.masters.len()))));
        let text = parts.iter().fold(heads.package_bytes.saturating_add(every), |sum, part| sum.saturating_add(part.bytes));
        FileSize {
            stands_on: stands_on.map_or(0, |bytes| count(bytes.len())),
            before: stands_on.filter(|_| whole.is_none()).map_or(0, |bytes| inflated(doc, bytes)),
            text,
            blobs: figures.blob_bytes,
            pictures: figures.blob_bytes.saturating_sub(kept_parts(doc)),
            parts,
            document_tree: tree_bytes(heads.document_items, heads.part_bytes),
        }
    }

    /// The bytes of the file, when `chars` of its text are what the drawing says and the rest is markup. Markup is mostly a tenth of itself in a file, and what a drawing says about half.
    pub(super) fn packed(&self, chars: u64) -> u64 {
        let said = chars.min(self.text);
        self.blobs.saturating_add(said / 4 * 3).saturating_add((self.text - said) / 8)
    }

    /// Whether the page or master at `at` is written and read back one shape at a time.
    pub(super) fn by_shape(&self, at: usize) -> bool {
        self.part(at).is_some_and(|part| part.bytes >= BY_SHAPE_FROM)
    }

    /// The bytes of the largest tree of the page or master at `at`: that of its largest shape with its members, or of all of it.
    pub(super) fn tree(&self, at: usize) -> u64 {
        let Some(part) = self.part(at) else { return 0 };
        let row = tree_bytes(part.row_items, part.row_bytes);
        if self.by_shape(at) { row } else { row.max(tree_bytes(part.items, part.bytes)) }
    }

    fn part(&self, at: usize) -> Option<&ContentSize> {
        self.parts.get(at).or(self.parts.last())
    }
}

/// The page of a drawing whose figures are `figures`, one of whose pages is larger than a file of this type may have, as a save makes it: that is the writer's to refuse, in words of its own, before it
/// makes more of the page than that.
fn largest_taken(figures: &SaveFigures) -> ContentSize {
    ContentSize {
        items: figures.part_items.min(PAGE_ITEMS),
        bytes: figures.part_bytes.min(PAGE_BYTES),
        row_items: figures.child_items.min(SHAPE_ITEMS),
        row_bytes: figures.child_bytes.min(PAGE_BYTES),
    }
}

/// The bytes of a tree of so many XML items that is so many bytes of text.
fn tree_bytes(items: u64, text: u64) -> u64 {
    let long_texts = text.saturating_sub(items.saturating_mul(TREE_ITEM_TEXT));
    items.saturating_mul(TREE_ITEM_BYTES).saturating_add(long_texts)
}

/// The bytes of the parts that `doc` keeps as they are, each allocation once.
fn kept_parts(doc: &Document) -> u64 {
    let mut seen = HashSet::new();
    let new = doc.parts.iter().filter(|part| seen.insert(Arc::as_ptr(&part.bytes).cast::<u8>().addr()));
    new.fold(0, |sum: u64, part| sum.saturating_add(count(part.bytes.len())))
}

/// The bytes of the package in `file` as a save holds it: every entry inflated but those that hold a part of `doc`, which are its own bytes. From the central directory, and nothing is inflated; none
/// for a directory that does not read, which the writer refuses.
fn inflated(doc: &Document, file: &[u8]) -> u64 {
    let Ok(archive) = diacraft_container::zip::Archive::read(file, &diacraft_container::Limits::default()) else { return 0 };
    let kept: HashMap<String, u64> =
        doc.parts.iter().filter(|part| part.format == Format::Vsdx).map(|part| (fold(&part.name), count(part.bytes.len()))).collect();
    let copied = archive.entries().iter().filter(|entry| !entry.folder && kept.get(&fold(&entry.name)) != Some(&entry.size));
    copied.fold(0, |sum: u64, entry| sum.saturating_add(entry.size))
}

fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/file/save_plan/file_size/tests.rs"]
mod tests;
