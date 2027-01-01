//! The start of a flat save: the kind asked for, the baseline read and compared with the model, and what a flat drawing refuses of its own (a change
//! of master pages, a group's data).

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::Document;

use super::super::super::super::bookkeeping::came_back;
use super::super::super::super::changes::compare::{self, Diff};
use super::super::super::super::model;
use super::super::super::super::save::splice_into_phases::WORDS_OTHER_BYTES;
use super::super::super::super::save::thin_read::OldFile;
use super::super::super::super::{Beside, SaveNote, WriteError, WriteOptions, WriteWork, check_index, growth};
use super::super::super::styles::pages;
use super::super::parts::Source;
use super::{WORDS_FLAT_BACKGROUND, flat_fingerprint, media_to_write};
use crate::ext::flat_document;
use crate::package::flat::Head;
use crate::write::elements::shapes::connection_points::group_points;
use crate::{DataKind, Figures, OriginalPackage, ReadReport, ShapeIndex, Variant};

/// The kinds of data a flat drawing has no place for: the parts of the other formats, whose bytes a package holds as entries.
const NO_PLACE: [DataKind; 1] = [DataKind::KeptParts];

/// Those of a drawing whose file has the element for the rest in a version this build does not read, which a save keeps as it is. The custom properties are not among them: `office:meta`
/// holds each by its name, its value and the nearest type.
const NO_PLACE_BESIDE_ANOTHER_VERSION: [DataKind; 7] = [
    DataKind::ShapeDataSets,
    DataKind::LinkedData,
    DataKind::DiagramRules,
    DataKind::PageData,
    DataKind::StyleData,
    DataKind::DocumentData,
    DataKind::KeptParts,
];

/// What a flat save began with: the kind asked for, the model's figures and the baseline read.
pub(super) struct Begun {
    pub(super) media: Option<Variant>,
    pub(super) figures: Figures,
    pub(super) grown: u64,
    pub(super) old: Arc<OldFile>,
}

/// Which of DiaCraft's two elements the save writes: the drawing holds something else than the file says in it.
#[derive(Clone, Copy)]
pub(super) struct OwnChanges {
    /// DiaCraft's own data.
    pub(super) extension: bool,
    /// What a package keeps in DiaCraft's document file.
    pub(super) document: bool,
}

impl OwnChanges {
    pub(super) fn any(self) -> bool {
        self.extension || self.document
    }
}

/// What a save that asked for a kind writes of it: refused before the file is read when the root cannot say it.
pub(super) fn begin(
    doc: &Document,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
    head: Option<&Head>,
) -> Result<Begun, WriteError> {
    let limits = &options.limits;
    let media = media_to_write(head, options.variant)?;
    check_index(doc, original.index, limits)?;
    if original.index.fingerprint().is_some_and(|f| *f != flat_fingerprint(original.bytes)) {
        return Err(WriteError::Mismatch(WORDS_OTHER_BYTES));
    }
    let figures = crate::figures::of(doc);
    work.model_walk_steps = figures.steps;
    let grown = growth(&figures, &original.index.read_cost().figures);
    work.grown_bytes = grown;
    let beside = Beside::flat(original.bytes, original.index, grown).weighing((doc, &figures), original.index.read_cost());
    let old = OldFile::of(doc, original, beside, limits, work)?;
    Ok(Begun { media, figures, grown, old })
}

/// The drawing compared with the file, and the pages planned.
pub(super) fn compare_flat(
    doc: &Document,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    old: &OldFile,
    work: &mut WriteWork,
) -> Result<Diff, WriteError> {
    let limits = &options.limits;
    work.flat = true;
    work.tables = Arc::clone(&options.tables);
    let mut diff = compare::compare_with(doc, &old.doc, original.index, &old.report.index, true, limits, work)?;
    // (A flat drawing holds each object whole in its frame: there is no entry to put back.)
    came_back::mark(doc, &mut diff, work)?;
    compare::tables::mark(&mut diff, doc, original.index, &work.tables);
    diff.pages_plan = pages::plan(&mut Source::Flat(original.bytes), &diff, doc, (original.index, &old.report.masters.0), limits, work)?;
    group_points::choose(doc, &diff.pages, work)?;
    Ok(diff)
}

/// A flat drawing takes a layout of a background page edited where it is, and no other change of the master pages.
pub(super) fn check_background(diff: &Diff) -> Result<(), WriteError> {
    let back = &diff.pages_plan.back;
    if !(back.masters.is_empty() && back.removed.is_empty() && back.relayout.is_empty() && back.pages.is_empty() && back.layouts.is_empty()) {
        return Err(WriteError::Unsupported(WORDS_FLAT_BACKGROUND));
    }
    Ok(())
}

/// **A group's own data has no place in a flat file**: a package keeps it in the document file's `group` entries, which a flat drawing has none of, and the comparison above
/// leaves a group's data to them (`compare::classify`), so a change of it was no edit and was dropped without a word. Refused in words, edited or not, with nothing written.
pub(super) fn check_group_data(
    doc: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    baseline: &Document,
    diff: &Diff,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let members = Default::default();
    let elements = crate::ext::docfile::Elements { st: &diff.structure, held, fresh, members: &members };
    crate::ext::docfile::refuse_flat_group_data(doc, baseline, &elements, work)?;
    Ok(())
}

/// The shapes read as copies of another (their style carries a DiaCraft id an earlier shape carries): said on every save, edited or not.
pub(super) fn copy_notes(report: &ReadReport) -> Vec<SaveNote> {
    super::super::super::super::duplicate_notes(&report.index)
}

/// Which of DiaCraft's elements the save writes, and the note of what the model holds beyond the baseline that a flat drawing has no place for: the save writes what it can and says the rest, on
/// each save while the drawing holds it. `other_version` says that the file has the second element in a version this build does not read: then it is not written, and what it would hold is said.
pub(super) fn own_data(doc: &Document, baseline: &Document, other_version: bool, drop_macros: bool) -> (OwnChanges, Option<SaveNote>) {
    let changes = OwnChanges { extension: doc.diacraft != baseline.diacraft, document: !other_version && flat_document::differs(doc, baseline) };
    let mut baseline = Cow::Borrowed(baseline);
    let no_place: &[DataKind] = if other_version {
        // The save writes the title and the properties into `office:meta`, so they are compared with what it holds of them.
        baseline.to_mut().props = Arc::new(model::meta::held_props(&doc.props));
        &NO_PLACE_BESIDE_ANOTHER_VERSION
    } else {
        &NO_PLACE
    };
    let lost: Vec<DataKind> = no_place.iter().copied().filter(|kind| kind.differs(doc, &baseline, drop_macros)).collect();
    (changes, (!lost.is_empty()).then_some(SaveNote::NotInAFlatFile(lost)))
}
