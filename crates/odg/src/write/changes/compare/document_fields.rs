//! What a save compares of the document besides its pages: the fields it has no place for, which a refusal names, and the title and the properties, which it writes.
//!
//! A package keeps the masters, the themes, the colour table and the document's cells in DiaCraft's document file (`ext::docfile`). A flat drawing has no place for them, so a change of one of them is
//! refused in words and never dropped. The title and the properties go into `meta.xml` or a flat drawing's `office:meta`, and what a flat drawing keeps of the
//! document file (`ext::flat_document`), the print header and footer among it, is the caller's to compare.

use std::sync::Arc;

use diacraft_doc::{DocProps, Document, Sheet};

use crate::read::kept::keep::{DOC_LANG_ID, language_cell};
use crate::write::elements::own;
use crate::write::{model, splice};

/// The document's fields besides its pages that a save does not write. **In a package, what DiaCraft's document file carries is not among them** (masters, themes,
/// the document's sheet, the colour table and DiaCraft's own data: `ext::docfile`); in a flat drawing (`flat`), which has no such file, the first four are
/// (a change of them is refused in words and never dropped), and DiaCraft's own data is the flat extension's, which the caller compares. The title and the properties are in neither:
/// [`metadata_differs`] says whether the save writes them. The font table is in neither: a drawing read from an `.odg` has an empty one
/// (the file's own faces are declarations the styles name, not a table), and the engine adds a name to it when a run is given a font; the font a run names is
/// written as a `style:font-face` declaration beside the text style that names it, so a name in the table changes nothing that is written, and
/// a save that refused it refused what it could write.
pub(super) fn document_same(
    doc: &Document,
    base: &Document,
    flat: bool,
    file: &[crate::ext::docfile::NativeStyle],
    steps: &mut u64,
    model_path: bool,
) -> bool {
    doc.version == base.version
        // In a package a style sheet added last is carried (`newstyles.rs`); in a flat drawing, which has no document file for what it holds, the styles are
        // compared whole.
        && (if flat { splice::styles::newstyles::styles_same(doc, base) } else { splice::styles::newstyles::plan(doc, base, file, steps, model_path).is_ok() })
        // DiaCraft's document file carries the Snap & Glue words, the boxes of Protect Document and the print header and footer, which its own writer compares. A flat drawing keeps the
        // boxes and the header and footer (`ext::flat_document`) and has no place for the words.
        && doc.same_but_carried_settings(base)
        && (!flat || doc.snap_words() == base.snap_words())
        // A flat drawing has no document file (a package entry): what that file carries has no place in it, and a change of it is refused. DiaCraft's own data
        // (`diacraft`) is no part of this either way: the document file carries it in a package, and a flat drawing's extension is the save's to write.
        && (!flat || (doc.masters == base.masters && doc.themes == base.themes && doc.colors == base.colors && flat_cells_same(doc, base, steps)))
}

/// **What a refusal of a change of the document's own fields says it is**: the first of the document's own fields that [`document_same`] compares and that differs. For a package that is its
/// version, then the elements of its root (a change of the style sheets says its own words); for a flat drawing, also what a package's document file would carry ([`flat_difference`]).
/// Every sentence keeps the words "the document's own fields", which callers and tests look for, and is no longer than it must be: the banner cuts a long cause to keep the way out after it.
/// A difference that is none of these keeps the sentence for all of them.
pub(super) fn document_difference(doc: &Document, base: &Document, flat: bool) -> &'static str {
    if doc.version != base.version {
        "a change of the document's own fields (its version)"
    } else if let Some(words) = flat.then(|| flat_difference(doc, base)).flatten() {
        words
    } else if !doc.same_but_carried_settings(base) {
        "a change of the document's own fields (the elements of its root)"
    } else {
        "a change of the document's own fields, styles or masters"
    }
}

/// Whether the save writes the title and the properties: whether the drawing says others than the file, as far as the file holds them.
pub(super) fn metadata_differs(doc: &Document, base: &Document, flat: bool) -> bool {
    if doc.title != base.title {
        return true;
    }
    if Arc::ptr_eq(&doc.props, &base.props) {
        return false;
    }
    // A flat drawing has no document file for a field `office:meta` has no place for, so such a field is no difference the save could write.
    if flat { !props_same(&model::meta::held_props(&doc.props), &model::meta::held_props(&base.props)) } else { !props_same(&doc.props, &base.props) }
}

/// The words of the first difference that a package's document file would carry and a flat drawing has no place for. A master comes first (a stencil shape brings its master and its styles),
/// then a theme (a theme brings a style sheet).
fn flat_difference(doc: &Document, base: &Document) -> Option<&'static str> {
    if doc.masters != base.masters {
        Some("a change of the document's own fields (its masters)")
    } else if doc.themes != base.themes {
        Some("a change of the document's own fields (a theme)")
    } else if doc.colors != base.colors {
        Some("a change of the document's own fields (the color table)")
    } else if !flat_cells_same(doc, base, &mut 0) {
        Some("a change of the document's own fields (the drawing's own cells)")
    } else if !doc.same_but_carried_settings(base) {
        Some("a change of the document's own fields (the elements of its root)")
    } else if doc.snap_words() != base.snap_words() {
        Some("a change of the document's own fields (the Snap & Glue settings)")
    } else if !splice::styles::newstyles::styles_same(doc, base) {
        Some("a change of the document's own fields (a style sheet)")
    } else {
        None
    }
}

/// Whether the document's cells are the file's to a flat save, which writes none of them. The language of the drawing is the one cell that `office:meta` gives back: it is the same when
/// `dc:language`, as the save writes it, reads as the cell the drawing holds.
fn flat_cells_same(doc: &Document, base: &Document, steps: &mut u64) -> bool {
    if own::sheet_same(&doc.sheet, &base.sheet, steps) {
        return true;
    }
    let mut read = Sheet::default();
    if let Some((name, cell)) = language_cell(&doc.props) {
        read.cells.insert(name, cell);
    }
    own::sheet_same_but(&doc.sheet, &base.sheet, &[DOC_LANG_ID], steps) && own::one_cell_same(&doc.sheet, &read, DOC_LANG_ID)
}

/// **Whether the document's properties are those of the file, as far as an `.odg` holds them**: every field but the version of the program that wrote the file
/// (`app_version`, a VSDX file's `AppVersion`), which is the producer's, as the generator is. No `.odg` holds another program's version: the model writer leaves it out and the reader
/// of an `.odg` gives none, so a drawing of a VSDX file saved as an `.odg` keeps the version its VSDX file said while the file the save wrote reads with none, and comparing it refused the next
/// save of that drawing, with no edit. No save writes it and no edit sets it, so leaving it out of the comparison loses nothing a save
/// could have kept. **`modified` is left out for the same reason**: the time of the last save is the save's to write (`WriteOptions::modified`) and no edit sets it, and a drawing
/// that records the time of its last save must save again though the file's own reading does not give it back. **Every other field is compared**: the destructuring names them all, so that a field added to [`diacraft_doc::DocProps`] is compared until it is ruled out by name.
fn props_same(doc: &DocProps, base: &DocProps) -> bool {
    let DocProps {
        subject,
        creator,
        last_modified_by,
        keywords,
        description,
        category,
        company,
        manager,
        hyperlink_base,
        app_version: _,
        created,
        modified: _,
        last_printed,
        language,
        custom,
    } = doc;
    *subject == base.subject
        && *creator == base.creator
        && *last_modified_by == base.last_modified_by
        && *keywords == base.keywords
        && *description == base.description
        && *category == base.category
        && *company == base.company
        && *manager == base.manager
        && *hyperlink_base == base.hyperlink_base
        && *created == base.created
        && *last_printed == base.last_printed
        && *language == base.language
        && (custom == &base.custom || model::meta::written(custom).eq(model::meta::written(&base.custom)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/compare/document_fields/tests.rs"]
mod tests;
