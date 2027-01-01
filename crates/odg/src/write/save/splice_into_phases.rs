//! The phases of a save spliced into a file: preparing the work, opening the package, reading the baseline, planning the changes and copying an unedited file.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;

use super::beside::Beside;
use super::thin_read::OldFile;
use super::written::Saved;
use crate::Form;
use crate::ReadReport;
use crate::ext::units::members::Members;
use crate::index::{OriginalPackage, ReadCost, ShapeIndex};
use crate::limits::Limits;
use crate::package::Opened;
use crate::write::splice::package::media::Retype;
use crate::write::splice::package::parts::Source;
use crate::write::splice::shapes::named_outside::NamedOutside;
use crate::write::{
    WriteError, WriteOptions, WriteWork, Written,
    bookkeeping::{came_back, meta},
    changes::compare,
    check_index, dated, fingerprint_of, fingerprint_of_made, growth, splice,
};
use crate::write::{changes, elements, elements::layers::NewLayer};

/// What a save says of an index that is given to it with a file it was not made for.
pub(in crate::write) const WORDS_OTHER_BYTES: &str =
    "the index goes with other bytes than these: it holds the pages of the file that was read, or that the last save made";

/// What reading the original again gives: the model it reads, the report, its cost and the figures of the caller's model.
pub(in crate::write) struct Baseline {
    pub(in crate::write) doc: Arc<Document>,
    pub(in crate::write) report: Arc<ReadReport>,
    pub(in crate::write) cost: ReadCost,
    pub(in crate::write) figures: crate::figures::Figures,
}

/// Prepares the work of a save into the file `held` is the index of from its options, and checks the thumbnail it asks to write.
pub(in crate::write) fn prepare_save(doc: &Document, held: &ShapeIndex, options: &WriteOptions, work: &mut WriteWork) -> Result<(), WriteError> {
    let limits = &options.limits;
    work.items_of_made = None;
    work.member_positions = false;
    work.member_group_edits.clear();
    work.moved_pages.clear();
    work.glue_misread = false;
    work.largest_id = 0;
    work.stamped_groups.clear();
    work.hidden_words_moved = false;
    work.wrote_a_group = false;
    work.step_cap = limits.max_write_steps;
    work.byte_cap = limits.max_write_bytes;
    work.named_outside = Arc::new(NamedOutside::of(doc, work)?);
    work.group_comments_unnamed = 0;
    work.figures = Arc::clone(&options.group_figures);
    work.tables = Arc::clone(&options.tables);
    work.hidden_text = Arc::clone(&options.hidden_text);
    work.text_faces = Arc::clone(&options.text_faces);
    work.left_sections = Arc::clone(&options.left_sections);
    work.of_copies = Arc::clone(&options.of_copies);
    work.route_ends = Arc::clone(&options.route_ends);
    work.style_looks = Arc::clone(&options.style_looks);
    work.group_points = Default::default();
    (work.group_glue, work.group_points.given) =
        crate::ext::docfile::keyed_group_glue(doc, (&options.group_sides, &options.group_points), held, work)?;
    work.shown = Arc::clone(&options.shown_effects);
    work.shown_before = Arc::clone(&options.shown_effects_before);
    // A save into a file whose macro project of the other format the caller chose to leave out leaves it out of DiaCraft's document file (the file a model save made with
    // `drop_macros`, saved into again, is as that save made it).
    work.drop_macros = options.drop_macros;
    work.said_once = Default::default();
    if let Some(thumbnail) = &options.thumbnail {
        meta::check_thumbnail(thumbnail, limits)?;
    }
    Ok(())
}

/// The save of a flat drawing, or of a package as one flat document; `None` for a package saved as a package.
pub(in crate::write) fn flat_save(
    doc: &Document,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<Option<Box<Written>>, WriteError> {
    // A flat drawing has no package: its save is one document (`flat.rs`); so is the save of a package as a flat document.
    if Form::of(original.bytes) == Form::Flat || options.form == Some(Form::Flat) {
        return splice::package::flat::write(doc, original, options, work).map(Some);
    }
    Ok(None)
}

/// Opens the package, asks what a kind change writes and checks the index against the file before a byte of it is read again.
pub(in crate::write) fn open_package<'a>(
    doc: &Document,
    original: &OriginalPackage<'a>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<(Opened<'a>, Option<Retype>), WriteError> {
    let limits = &options.limits;
    // The package is opened first: its directory states the size of every part, which is what a save holds beside the models.
    let opened = crate::package::open(original.bytes, limits, &mut work.package).map_err(WriteError::Original)?;
    // What a save that asked for a kind writes of it, and a package that cannot state another kind is refused here, before a byte of the file is read again.
    let retype = splice::package::media::wanted(&opened, options.variant)?;
    // An index no read made, or one that is not the drawing's, is refused before a byte is read: the cost it carries is what the gate goes by.
    check_index(doc, original.index, limits)?;
    // An index goes with the bytes that were read, or that the last save made: the pages it holds are what these bytes say.
    if original.index.fingerprint().is_some_and(|f| *f != fingerprint_of(&opened)) {
        return Err(WriteError::Mismatch(WORDS_OTHER_BYTES));
    }
    Ok((opened, retype))
}

/// Takes the original, read again once for the save ([`OldFile`]), as the baseline, charges the model grown since its read and holds the save to its memory.
pub(in crate::write) fn read_baseline(
    doc: &Document,
    original: &OriginalPackage<'_>,
    opened: &Opened<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<Baseline, WriteError> {
    // The caller's model as it is now, against the model the read made: what it has grown by since is memory the save holds beside it
    // (2 GB of text put into cells after the read was not charged by a gate that went by the read's cost alone).
    let figures = crate::figures::of(doc);
    work.model_walk_steps = figures.steps;
    work.model_shapes = figures.shapes;
    let grown = growth(&figures, &original.index.read_cost().figures);
    work.grown_bytes = grown;
    let beside = Beside::of(original.bytes, opened, original.index, grown).weighing((doc, &figures), original.index.read_cost());
    let old = OldFile::of(doc, original, beside, &options.limits, work)?;
    // The package the model writer made holds the drawing's own style sheets, by their places.
    let numbered = if work.model_path { splice::styles::newstyles::numbered_as(&old.doc, doc) } else { None };
    Ok(Baseline { doc: numbered.map_or_else(|| Arc::clone(&old.doc), Arc::new), report: Arc::clone(&old.report), cost: old.cost, figures })
}

/// Compares the model with the baseline and plans the pages, the document file and the style sheets of the save.
pub(in crate::write) fn compare_and_plan(
    doc: &Document,
    opened: &mut Opened<'_>,
    original: &OriginalPackage<'_>,
    baseline: &Document,
    report: &ReadReport,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<changes::compare::Diff, WriteError> {
    let mut diff = compare::compare(doc, baseline, original.index, &report.index, limits, work)?;
    compare::tables::mark(&mut diff, doc, original.index, &work.tables);
    // The master pages and layouts of the pages, and those of the background pages.
    diff.pages_plan = splice::styles::pages::plan(&mut Source::Package(opened), &diff, doc, (original.index, &report.masters.0), limits, work)?;
    // DiaCraft's document file: what the model holds of the document that the file lacks, or lacks now.
    let old_file = match opened.archive.position(crate::ext::docfile::PATH) {
        Some(at) => Some(opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?),
        None => None,
    };
    // A layer the save declares, renames or takes out of the document's layer set is read on every page that reads that set: the document file is planned against the markup as
    // it will be. A page with a layer set of its own reads that set with the edits and flags the save writes in it.
    let own_flags: HashMap<usize, &[NewLayer]> =
        diff.pages.iter().filter(|p| !p.layer_flags.is_empty()).filter_map(|p| Some((p.held_at?, p.layer_flags.as_slice()))).collect();
    let declared;
    let native = if diff.new_layers.is_empty() && diff.layer_flags.is_empty() && own_flags.is_empty() && !diff.layer_edits.any() {
        &report.native
    } else {
        let own = |h| report.index.page(h).is_some_and(|p| p.own_layers());
        declared = elements::layers::native_with(&report.native, &diff.new_layers, &diff.layer_flags, &diff.layer_edits, own, &own_flags, work)?;
        &declared
    };
    // Which groups say their points is known before their entries are made.
    elements::shapes::connection_points::group_points::choose(doc, &diff.pages, work)?;
    // The style sheets the file lacks: each is an empty common style of `styles.xml` (`newstyles.rs`), and the document file carries its sheet.
    diff.styles = splice::styles::newstyles::plan(doc, baseline, &work.file_styles, &mut work.cells_compared, work.model_path)
        .map_err(WriteError::Unsupported)?;
    diff.followed = crate::write::bookkeeping::follow::plan(doc, baseline, opened, work)?;
    came_back::plan((doc, baseline), opened, &mut diff, (limits, work))?;
    // The masters that a reader reads twice for the outlines of the shapes this save writes the data of are part of what the document file costs it.
    let edited = diff.pages.iter().flat_map(|page| &page.shapes).filter_map(|change| change.tier2.as_ref());
    let edited = edited.filter(|edit| edit.of_master.is_some()).map(|edit| &edit.model);
    work.master_outlines.may_name(diff.pages.iter().flat_map(|page| &page.new).map(|new| &new.shape).chain(edited));
    let looked = std::mem::take(&mut work.master_outlines.steps);
    work.charge_steps(looked)?;
    // The document file is planned last: whether anything else is edited says which scale the settings will have.
    // The units of a group are said against those of its first member as the file has it, or will have it.
    let members = Arc::new(Members::of((doc, baseline), (&diff.structure, original.index, &report.index), &diff.pages, work)?);
    let elements = crate::ext::docfile::Elements { st: &diff.structure, held: original.index, fresh: &report.index, members: &members };
    let beside = (&elements, &diff.pages_plan.back.entries, diff.any());
    diff.docfile = crate::ext::docfile::plan(doc, baseline, native, beside, old_file.as_deref(), limits, work)?;
    Ok(diff)
}

/// Writes the names a shape's parent is written with, for the shapes whose links changed, for the new shapes that name a style sheet, those of a master page that the save writes among them, and for
/// the groups of the file whose face is written on one.
pub(in crate::write) fn name_parent_styles(doc: &Document, baseline: &Document, diff: &mut changes::compare::Diff, work: &mut WriteWork) {
    let named = |sheet: &diacraft_doc::Sheet| [sheet.links.line, sheet.links.fill, sheet.links.text].iter().any(|l| l.is_some_and(|id| id != 0));
    let relinked = |page: &changes::compare::PageDiff| page.shapes.iter().any(|s| s.style.as_ref().is_some_and(|e| e.parent.is_some()));
    // A face is written on the sheets of the figure that the caller resolved, or of the group itself.
    let faced = |page: &changes::compare::PageDiff| {
        let faces = page.faces.iter().filter_map(|edit| edit.now.as_ref());
        faces.map(|now| now.figure.as_ref().unwrap_or(&now.group)).any(|shape| named(&shape.sheet))
    };
    let mut masters = diff.pages_plan.back.masters.iter().filter_map(|master| master.contents.as_ref());
    let has_new_on_one = |page: &changes::compare::PageDiff| page.new.iter().any(|n| named(&n.shape.sheet));
    if diff.pages.iter().any(|page| relinked(page) || has_new_on_one(page) || faced(page)) || masters.any(has_new_on_one) {
        work.cells_compared = work.cells_compared.saturating_add(doc.styles.len() as u64);
        let names = splice::styles::newstyles::names_by_id(doc, baseline, &work.file_styles, &diff.styles.new);
        diff.styles.names = names;
        work.cells_compared = work.cells_compared.saturating_add(doc.styles.len() as u64);
        diff.styles.paragraph = splice::styles::newstyles::paragraph_ids(doc, baseline);
    }
}

/// The save of a model that is not edited: the file copied, the kind stated when another was asked for, a first save's thumbnail and a Save As's time.
pub(in crate::write) fn unedited_save(
    opened: &mut Opened<'_>,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    version: Option<&str>,
    retype: Option<Retype>,
    copies: Vec<crate::write::SaveNote>,
    work: &mut WriteWork,
) -> Saved {
    let limits = &options.limits;
    // The file copied, and the two statements of the media type changed when the other kind was asked for: the model is not edited either way. The first
    // save of a new drawing also gives a package that has none the thumbnail it was passed (`first.rs`).
    let first_thumbnail = options.thumbnail.as_deref().filter(|_| options.first_save && opened.archive.position(meta::THUMBNAIL).is_none());
    let (bytes, mut notes) = match (first_thumbnail, retype) {
        (Some(thumbnail), retype) => splice::package::first::copy_with_thumbnail(opened, thumbnail, retype, limits, work)?,
        (None, Some(retype)) => splice::package::media::retyped_copy(opened, retype, limits, work)?,
        (None, None) => (splice::package::archive::copy_all(opened, limits, work)?, Vec::new()),
    };
    let mut index = original.index.clone();
    // An unedited Save As writes the save's time all the same, and the index goes with the file that has it.
    let bytes = match options.modified.as_deref().filter(|_| options.save_as) {
        Some(date) => match dated(&bytes, date, version, limits, work)? {
            Some(dated) => {
                if index.fingerprint().is_some() {
                    index = index.with_fingerprint(fingerprint_of_made(&dated, limits, work)?);
                }
                // The time is written into `meta.xml`, so a signature no longer matches the drawing.
                if opened.signed && dated != bytes && !notes.contains(&crate::write::SaveNote::SignatureStale) {
                    notes.push(crate::write::SaveNote::SignatureStale);
                }
                dated
            }
            None => {
                notes.push(crate::write::SaveNote::MetaNotUpdated);
                bytes
            }
        },
        None => bytes,
    };
    notes.extend(copies);
    Ok(Written::boxed(bytes, index, notes, false, work))
}
