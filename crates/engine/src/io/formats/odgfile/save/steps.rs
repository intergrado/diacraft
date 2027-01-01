//! The steps both `.odg` saves share: the copies handed to the writer, the thumbnail, the notes and the check.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Format, MAX_SHAPE_DEPTH, PartRole};
use diacraft_odg::WriteOptions;
use diacraft_render::Clock;

use super::super::OdgState;
use super::super::flatten::empty_groups::is_drawn_group;
use super::super::flatten::shown_effects;
use super::super::held_numbers::with_held_numbers;
use super::refused::writer_refused_words;
use super::{thumbnail, thumbnail_words, wants_thumbnail, what_the_save_said};
use crate::across::{self, Carried, Options};
use crate::draw::protect::document_protection::preview_is_locked;
use crate::error::{EngineError, failed};

/// What the check leaves alone for a shape whose text is longer than DiaCraft's data holds (`SaveNote::LongText`): the file has no formula of its rows and its fields are text, and the
/// markup numbers its rows anew, so they are told by the characters they format.
pub(super) const LONG_TEXT: u32 = crate::check::Class::Formulas.bit() | crate::check::Class::Fields.bit() | crate::check::BY_CHARACTERS;

/// The copies a save into a file gives the writer in place of `doc`.
pub(super) struct SaveBase {
    pub(super) numbers: Option<Document>,
    pub(super) bare: Option<Document>,
    pub(super) without: Option<Document>,
    pub(super) carried: Option<Document>,
}

/// The copies a save from the model gives the writer in place of `doc`.
pub(super) struct ModelBase {
    pub(super) bare: Option<Document>,
    pub(super) without: Option<Document>,
    pub(super) given: across::onto::Given,
    pub(super) carried_objects: bool,
}

/// The copies a save into a file gives the writer: the model with the numbers that the file's own shapes keep in their groups ([`with_held_numbers`]) and the colour drawn of automatic letters that
/// a person made see-through ([`across::automatic_letters::for_odg`]), without DiaCraft's own skeleton, the objects this
/// Save As leaves out, and the embeddings the file holds as object frames.
///
/// **What the save that wrote the file from the model left out is left out of every save into it** (`LeftOut`): the drawing keeps it and the file never held it, so the drawing
/// given whole differs from the file in what no save of it writes, and a save after the first, with no edit, would be refused or counted as a change. DiaCraft's own skeleton (a drawing made from a
/// built-in template, `save_model`), and what the Save As was asked to leave out: the embedded objects here, the macro project by the writer (`WriteOptions::drop_macros`). A drawing read from
/// a file leaves nothing out, and is given as it is.
/// **A Save As is asked what to leave out, too**: what the file was written without and what this
/// save is asked to leave out are both left out of the file it writes, and of every save into it after.
pub(super) fn save_base(
    cmd: &str,
    doc: &Document,
    left_out: super::super::LeftOut,
    flat_file: bool,
    (state, baseline): (&OdgState, Option<&Document>),
) -> Result<SaveBase, EngineError> {
    let numbers = with_held_numbers(doc, state, baseline, flat_file);
    let entries = || (0..state.index().pages()).filter_map(|at| state.index().page(at));
    let held = |id: u32| entries().find(|entry| entry.page_id() == Some(id))?.held_page().map(|held| &**held.page());
    let page_of_file = |id: u32| held(id).or_else(|| baseline?.pages.iter().find(|page| page.id == id).map(|page| &**page));
    let coloured = across::automatic_letters::for_odg(numbers.as_ref().unwrap_or(doc), page_of_file, &mut 0).map_err(|why| failed(cmd, why))?;
    let numbers = coloured.or(numbers);
    let doc = numbers.as_ref().unwrap_or(doc);
    let bare = if left_out.skeleton { super::super::skeleton::without_skeleton(doc) } else { None };
    let base: &Document = bare.as_ref().unwrap_or(doc);
    let without = if left_out.asked.drop_objects {
        across::onto::given(base, diacraft_doc::Format::Odf, left_out.asked).map_err(|why| failed(cmd, why))?.doc
    } else {
        None
    };
    let base: &Document = without.as_ref().unwrap_or(base);
    // **The objects the model writer writes as object frames do not ride**: the file holds each once, as the frame's `Object N`, and the drawing, which still holds the VSDX embedding, is given
    // without it, as the model writer is given what it carries: a save of it with no edit is no edit, and an edit does not write the object a second time under DiaCraft's own folder.
    let carried = if left_out.carried_objects {
        diacraft_odg::without_carried_objects(base).map_err(|e| {
            log::warn!("`{cmd}` could not save the drawing: {e}");
            failed(cmd, writer_refused_words(&e, flat_file))
        })?
    } else {
        None
    };
    Ok(SaveBase { numbers, bare, without, carried })
}

/// The picture of the first page a save into a file writes, when [`wants_thumbnail`] says so; a failure is said among the warnings. A drawing that holds no page has no picture.
///
/// A drawing with no file yet is saved for the first time (`OpenFile::is_named`), and R25 lists the thumbnail among the parts of a new drawing: its package, made
/// by DiaCraft or taken from a template, has none, so the picture is rendered and written even when nothing was changed. A drawing that has a file is
/// not: its save that is no edit is the file's own bytes, whatever the session says of changes.
pub(super) fn save_thumbnail(doc: &Document, dirty: bool, first_save: bool, flat_file: bool, warnings: &mut Vec<String>) -> Option<Vec<u8>> {
    if doc.pages.is_empty() || preview_is_locked(doc) || !wants_thumbnail(dirty, first_save, flat_file) {
        return None;
    }
    match thumbnail(doc, Clock::system()) {
        Ok(png) => Some(png),
        Err(why) => {
            warnings.push(thumbnail_words(first_save, &why));
            None
        }
    }
}

/// **The check after the save**: the file is read back as an Open reads it and compared with the drawing the save was made from, as a save from the model is.
/// What the splice carries from the file byte for byte reads back as it was read, so it is no difference; a macro project left out at this save or an earlier one is the person's choice.
pub(super) fn save_checked(
    base: &Document,
    baseline: Option<&Document>,
    state: &OdgState,
    left_out: super::super::LeftOut,
    to_write: &Document,
    written: &diacraft_odg::Written,
    options: &WriteOptions,
) -> (crate::check::Outcome, crate::check::Rewritten) {
    let mut said = what_the_save_said(written, to_write);
    said.of_tables(base, &options.tables);
    let names = given_names(base, to_write, &options.from_master);
    let beside = (&options.shown_effects, &options.shown_effects_before, &names, &options.style_looks);
    let room = room_of_the_check(written, options);
    crate::check::check_odg_splice(base, baseline, (state.rewritten(), &said), &written.bytes, left_out.asked.drop_macros, beside, room)
}

/// The bytes of memory the check may read the file back in: what the save has left of those it may hold.
fn room_of_the_check(written: &diacraft_odg::Written, options: &WriteOptions) -> u64 {
    written.work.room_after().min(options.limits.max_write_memory)
}

/// **The names the copy gave groups**: where a group of the copy handed to the writer holds another name than the drawing's, by page `ID` and group `ID`, which the
/// check asks the file for. Pages and shapes the copy did not change are shared with the drawing and are not walked.
fn given_names(base: &Document, to_write: &Document, from_master: &diacraft_odg::FromMaster) -> crate::check::GivenNames {
    let mut given = HashMap::new();
    for (was, now) in base.pages.iter().zip(to_write.pages.iter()) {
        if was.id != now.id || Arc::ptr_eq(was, now) {
            continue;
        }
        let mut lists = vec![(&was.shapes, &now.shapes, 1_usize)];
        while let Some((was_list, now_list, depth)) = lists.pop() {
            // The shapes made for members left to a master are none of the drawing's.
            let of_drawing = now_list.iter().filter(|shape| !from_master.contains(&(now.id, shape.id)));
            for (old, new) in was_list.iter().zip(of_drawing) {
                if old.id != new.id || Arc::ptr_eq(old, new) || !is_drawn_group(new) {
                    continue;
                }
                if old.name_u != new.name_u
                    && let Some(name) = &new.name_u
                {
                    given.insert((now.id, new.id), Arc::clone(name));
                }
                if depth <= MAX_SHAPE_DEPTH {
                    lists.push((&old.children, &new.children, depth.saturating_add(1)));
                }
            }
        }
    }
    Arc::new(given)
}

/// The copies a save from the model gives the writer: the model without DiaCraft's own skeleton, the objects this Save As leaves out, and the
/// embeddings the file holds as object frames.
pub(super) fn model_base(cmd: &str, doc: &Document, choice: Options) -> Result<ModelBase, EngineError> {
    // A drawing started from a built-in template holds the VSDX package data of DiaCraft's own skeleton, which no `.odg` says and which is no person's (`skeleton`): the writer is given the
    // drawing without it. The data a person's VSDX file gave stays, and the writer carries it inside the file.
    let bare = super::super::skeleton::without_skeleton(doc);
    let base: &Document = bare.as_ref().unwrap_or(doc);
    // **A save across**: a drawing of a VSDX file is given as it is but for the objects left out when asked (`across::onto`), which the drawing keeps.
    let mut given = across::onto::given(base, diacraft_doc::Format::Odf, choice).map_err(|why| failed(cmd, why))?;
    let without = given.doc.take();
    let base: &Document = without.as_ref().unwrap_or(base);
    let coloured = across::automatic_letters::for_odg(base, |_| None, &mut 0).map_err(|why| failed(cmd, why))?;
    let without = coloured.or(without);
    let base: &Document = without.as_ref().or(bare.as_ref()).unwrap_or(doc);
    // Whether the writer may write a VSDX object as an object frame and take its embedding out of what rides, which every save into the file written then leaves out too
    // (`LeftOut`). Asked here is only whether there is an embedding it could take out: the objects are found by the writer, which walks the drawing once.
    let carried_objects = base.parts.iter().any(|part| part.format == Format::Vsdx && part.role == PartRole::Embedding);
    Ok(ModelBase { bare, without, given, carried_objects })
}

/// The thumbnail of a save from the model: rendered when the content is not what a file held (or no file did), the stamp deciding, never the dirty flag. A drawing that holds no page has none.
pub(super) fn model_thumbnail(doc: &Document, content_unchanged: bool, clock: fn() -> Clock, warnings: &mut Vec<String>) -> Option<Vec<u8>> {
    if content_unchanged || doc.pages.is_empty() || preview_is_locked(doc) {
        return None;
    }
    match thumbnail(doc, clock()) {
        Ok(png) => Some(png),
        Err(why) => {
            warnings.push(thumbnail_words(true, &why));
            None
        }
    }
}

/// What a save from the model says and carries: the writer's notes that are warnings, what the file carries, and how many parts of the macro project it left out.
pub(super) fn model_notes(to_write: &Document, notes: &[diacraft_odg::SaveNote]) -> (Vec<String>, Carried, usize) {
    // What the file carries is the save result's `carried` field, never a warning: the writer's notes of it, and of the signatures, are the field's.
    let is_carried = |note: &&diacraft_odg::SaveNote| matches!(note, diacraft_odg::SaveNote::Carried { .. } | diacraft_odg::SaveNote::SignatureStale);
    let words = notes.iter().filter(|note| !is_carried(note)).map(ToString::to_string).collect();
    let signatures = if notes.contains(&diacraft_odg::SaveNote::SignatureStale) {
        across::classes::signatures_of(to_write, diacraft_doc::Format::Odf)
            .saturating_add(across::classes::signatures_of(to_write, diacraft_doc::Format::Vsdx))
            .max(1)
    } else {
        0
    };
    let carried = across::carried_into_odg(to_write, notes, signatures);
    let macros_dropped = notes
        .iter()
        .map(|note| match note {
            diacraft_odg::SaveNote::MacroProjectLeftOut { parts } => *parts,
            _ => 0,
        })
        .sum();
    (words, carried, macros_dropped)
}

/// **The check after the save**: the file is read back as an Open reads it, and compared with the drawing the writer was given before its shapes were flattened to what a shape of an
/// `.odg` is (so that what the flattening gave up, a link to a style sheet, is what the check sees).
pub(super) fn model_checked(
    base: &Document,
    to_write: &Document,
    written: &diacraft_odg::Written,
    drop_macros: bool,
    options: &WriteOptions,
) -> crate::check::Outcome {
    let names = given_names(base, to_write, &options.from_master);
    let beside = (&options.shown_effects, &options.shown_effects_before, &names, &options.style_looks);
    let mut said = what_the_model_save_said(written, to_write);
    said.of_tables(base, &options.tables);
    let mut checked = crate::check::check_odg(base, &written.bytes, drop_macros, &said, beside, room_of_the_check(written, options));
    // A form of an earlier ODF version written in 1.4's: DiaCraft's read gives the source's back, and the card says it in the values group, as the other allowances are.
    if let crate::check::Outcome::Checked(found) = &mut checked
        && written.work.forms_1_4
    {
        found.as_values = true;
    }
    checked
}

/// What a save from the model said of its file that the check after it does not name again: the texts longer than DiaCraft's data holds, by the pages in the order the file has them.
pub(super) fn what_the_model_save_said(written: &diacraft_odg::Written, given: &Document) -> crate::check::Said {
    let ordered = diacraft_odg::file_order(given);
    let pages = &ordered.as_ref().unwrap_or(given).pages;
    let mut said = crate::check::Said::default();
    for note in &written.notes {
        if let diacraft_odg::SaveNote::LongText { page, shape } = note
            && let Some(page) = pages.get(*page)
        {
            said.muted.insert((page.id, *shape), LONG_TEXT);
        }
    }
    said
}

/// What the shapes showed when the file was last read or saved: a theme changed since changes what a shape shows and none of its cells. It is held
/// beside the drawing as what they show now is, in what that left. A bevel a shape showed then, and takes from no theme, master or style now, is
/// turned off in the element a file gave it.
pub(super) fn effects_before(baseline: Option<&Document>, held: u64, max: u64) -> Result<(diacraft_odg::ShownEffects, u64), String> {
    baseline.map(|read_as| shown_effects(read_as, max.saturating_sub(held))).transpose().map(|shown| shown.unwrap_or_default())
}
