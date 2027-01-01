//! A save into a file: the forms that the file gives the drawing, the plan of its parts and the check of the bytes made.

use diacraft_doc::Document;
use diacraft_opc::Package;

use super::document::root_names_the_default_face;
use super::{Plan, R, first_target};
use crate::VsdxError;
use crate::limits::Limits;
use crate::ns::{VIS, rel_type};
use crate::read::Known;
use crate::report::{Kind, Variant};
use crate::write::check_room::beside_the_copy;
use crate::write::run_numbers::RunNumbers;
use crate::write::{OriginalBytes, WriteError, WriteOptions, Written, style_form};

/// What a save goes into, and how.
struct SaveInto<'a> {
    /// The drawing as the writer was given it, which the room of the check is counted from.
    given: &'a Document,
    /// The drawing that the file reads as.
    base: &'a Document,
    options: &'a WriteOptions,
    runs: &'a RunNumbers,
    /// The file is the skeleton of a drawing that was never saved.
    new_file: bool,
    threads: usize,
    limits: &'a Limits,
}

impl SaveInto<'_> {
    /// Saves `doc`: the drawing given, or the writer's copy of it.
    fn saved(&self, pkg: Package, doc: &Document) -> R<Written> {
        self.saved_when(pkg, doc, false)?.ok_or(WriteError::Mismatch("the save was not finished"))
    }

    /// [`SaveInto::saved`]; with `unedited`, `None` for a save that is an edit of the file, of which nothing is made.
    fn saved_when(&self, pkg: Package, given: &Document, unedited: bool) -> R<Option<Written>> {
        let SaveInto { base, options, runs, new_file, threads, .. } = *self;
        // **A text that nobody edited has the faces of its rows that the file states**, which the opening took out of the drawing (`filed_faces.rs`).
        let faced = (!new_file).then(|| crate::pages::filed_faces::faces_as_filed(given, base, || root_names_the_default_face(&pkg))).flatten();
        let drawing = faced.as_ref().unwrap_or(given);
        // (A drawing that was never saved and holds unknown elements of its document is the model writer's, `held::wanted`; the skeleton holds only the Snap & Glue words.)
        // **The page names are the ones the program that opens the file keeps** (`names.rs`): a page the file holds under its names stands, and a new or renamed one is given such names.
        let kept = crate::pages::names::keep_page_names(drawing, Some(base));
        let doc = kept.as_ref().map_or(drawing, |k| &k.doc);
        // **A language cell is written as the files hold one** (`plain_languages.rs`): a cell the file holds as it is stands, and one the edit wrote is the tag alone.
        let plain = crate::pages::plain_languages::plain_languages(doc, Some(base));
        let doc = plain.as_ref().map_or(doc, |p| p);
        // **The text of a `User` or `Field` row that DiaCraft made says `STR`** (`string_units.rs`): a cell the file holds with no unit stays so, whoever wrote it. A drawing never saved was given the unit by `write_new`.
        let strung = (!new_file).then(|| crate::read::string_units::string_units_in_file(doc, base)).flatten();
        let doc = strung.as_ref().map_or(doc, |fitted| &fitted.doc);
        let fitted = (!new_file).then(|| runs.fit_for_readers(doc, (base, &pkg), options.language.as_ref())).flatten(); // the numbers of the runs, the rows of letters its words use, the rest of a text block and the local pin of a grouped instance
        let (full, added_cells) =
            if new_file { Default::default() } else { crate::pages::as_the_file_holds(fitted.as_ref().unwrap_or(doc), base, &pkg, options.variant) };
        let doc = full.as_ref().or(fitted.as_ref()).unwrap_or(doc);
        let options = &beside_the_copy(options, self.given, doc)?;
        let mut plan = Plan::new(pkg, base, doc, options, new_file)?;
        plan.warnings.extend(kept.as_ref().filter(|k| !k.renamed.is_empty()).map(crate::pages::names::KeptNames::words));
        plan.threads = threads;
        plan.layout()?;
        plan.variant()?;
        plan.document_part()?;
        plan.themes()?; // those of a drawing that was never saved are added to the skeleton like any other (`themes.rs`)
        plan.comments()?;
        plan.validation()?;
        plan.masters()?;
        plan.parts_for_pages()?;
        plan.pages()?;
        plan.objects_gone()?;
        plan.data_sets()?;
        plan.diacraft()?;
        plan.shape_data_sets()?;
        plan.properties()?;
        plan.mend_windows()?;
        if unedited && plan.edited {
            return Ok(None);
        }
        let mut written = plan.finish(self.limits)?;
        // The forms above are what a save into a file wrote; a file made from a skeleton is a drawing written from the model alone, which asked for them itself.
        (written.as_written, written.added_cells) = ((!new_file && !std::ptr::eq(doc, given)).then(|| doc.clone()), added_cells);
        Ok(Some(written))
    }
}

pub(in crate::write) fn run(
    given: &Document,
    file: &OriginalBytes,
    options: &WriteOptions,
    runs: &RunNumbers,
    new_file: bool,
    threads: usize,
) -> R<Written> {
    let limits = Limits::default();
    // **The parts the model holds as bytes are the model's**: the file's entry of such a part, when it holds those bytes (its size and checksum), is not inflated into a copy, here or in the check
    // of the file made (`finish`), and the part the save writes is the model's bytes. The model holds every part it does not rebuild, so every embedded object would be held two or three times over.
    let known = Known::of(given);
    let opened = || known.package(file.bytes, &limits.opc).map_err(|e| WriteError::Original(VsdxError::Package(e)));
    let pkg = opened()?;
    let owned;
    let base: &Document = match file.baseline {
        Some(b) => b,
        None => {
            let mut read_back = crate::read::read_back(file.bytes, &limits, &known).map_err(WriteError::Original)?.doc;
            if new_file {
                // The skeleton's font table is the model's table and the faces its cells name (`skeleton.rs`). What it holds beyond the model's own is the writer's, not an edit of the
                // caller's: the baseline says the table is the caller's, so that the table is not rewritten to the caller's (shorter) one.
                read_back.fonts = given.fonts.clone();
            }
            owned = read_back;
            &owned
        }
    };
    let stencil = writes_a_stencil(&pkg, options);
    let into = SaveInto { given, base, options, runs, new_file, threads, limits: &limits };
    // **The styles have the numbers that belong to their names** (`style_form.rs`) in a file that DiaCraft made. A new file was given them by `write_new`.
    let styled = if new_file { None } else { style_form::for_a_file(given, base, stencil) };
    let Some(styled) = styled else { return into.saved(pkg, given) };
    // A save with no edit writes the file's own bytes, also of a file that has the styles as an older DiaCraft wrote them.
    let pkg = if style_form::is_out_of_form(base, stencil) {
        if let Some(written) = into.saved_when(pkg, given, true)? {
            return Ok(written);
        }
        opened()?
    } else {
        pkg
    };
    match into.saved(pkg, &styled) {
        Ok(mut written) => {
            // The caller's check of the file compares it with the drawing as it was written.
            written.as_written.get_or_insert(styled);
            Ok(written)
        }
        Err(WriteError::Unsupported(_) | WriteError::Mismatch(_)) => {
            let mut written = into.saved(opened()?, given)?;
            written.warnings.push(style_form::KEPT_STYLES.to_owned());
            Ok(written)
        }
        Err(refused) => Err(refused),
    }
}

/// Whether the file is written as a file of masters: as the caller asks, else as it is.
fn writes_a_stencil(pkg: &Package, options: &WriteOptions) -> bool {
    let document = || first_target(&pkg.rels("/").ok()?, &rel_type(VIS, "document"));
    let current = || document().and_then(|part| pkg.content_type(&part).and_then(Variant::from_content_type));
    options.variant.or_else(current).is_some_and(|variant| variant.kind == Kind::Stencil)
}
