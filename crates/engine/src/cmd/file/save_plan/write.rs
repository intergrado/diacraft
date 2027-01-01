//! The dressing, writing, checking and settling phases of a VSDX save.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_sheetxml::model::hold_once;
use diacraft_vsdx::{AddedCells, Kind, WriteError, WriteOptions, Written, write_with_threads};
use serde_json::{Value, json};

use super::super::made::Settle;
use super::super::{
    Made, WARNINGS_SHOWN, Writer, is_the_open_drawing, keeping_diacraft, not_recorded_words, restamp_of_a_new_time, stencil_meta,
    took_the_files_package_data,
};
use super::room::{Needs, check_save_peak};
use super::{DocumentPlan, ForOthers, Inputs, VsdxSave, WritePlan, WriterDoc, master_icons, written_kind};
use crate::across::{self, Carried};
use crate::check;
use crate::draw::container::swimlane::marks::lane_masters;
use crate::error::{NotMade, Result, failed, macros_not_allowed};
use crate::file::{FileFormat, OpenFile};
use crate::picture_standin::Failure;
use crate::session::saving::SavedFile;
use crate::solutions::process::settings;

/// What the answer says of a save that wrote the drawing's own file whole ([`super::SavePlan`]).
const WRITTEN_WHOLE: &str = crate::said!("there was no room to change the file in place, so it was written whole from the drawing");

/// Phase five: the page names, language cells and stencil description a save from the model or a stencil gives the writer.
pub(super) fn dress_of(save: &VsdxSave<'_>, inputs: &mut Inputs, doc: &mut DocumentPlan) {
    let plan = save.plan;
    let (s, by_extension) = (&plan.taken, plan.ask.by_extension);
    // A drawing given marks it lacked is a change of the content: the bookkeeping of an unedited visit is not kept for it.
    inputs.write_options.content_unchanged = inputs.write_options.content_unchanged && !doc.marked;
    // **A drawing written from the model has the page names the program that opens a VSDX file keeps**: an `.odg`'s `page1` and a name two pages have are given the default
    // form (`Page-N`, the lowest N no page has) before the writer is handed the drawing, so that the check after the save compares the file with the drawing it was written from, and the
    // drawing becomes what the file reads as. The `.odg` and `.diacraft` writers keep the names as they are. A save into a file leaves the names the file holds, and its writer gives a page it writes new names.
    let kept = if inputs.from_model { diacraft_vsdx::keep_page_names(doc.to_write.doc(), None) } else { None };
    doc.names_said = if let Some(kept) = kept {
        let words = (!kept.renamed.is_empty()).then(|| kept.words());
        // The formulas that named a renamed page already name its new name (the writer's rule, `diacraft_vsdx::keep_page_names`: the name is DiaCraft's choice and no formula may read `#REF!`
        // for it). What reads the pages themselves, a cell that gives the page's name (`PAGENAME()`) and a field that shows it, and the cells that read a rewritten name, are worked out,
        // so that the file holds what the drawing is then. **A field that shows anything else keeps the text the file held** (a page number or a page count a
        // producer cached, a date, a file's name, until `text.update_fields`): the rename is the writer's, and no person edited the drawing. A budget the work does not fit leaves
        // the drawing as it was named, and the save goes on.
        let mut named = kept.doc.clone();
        let named = match crate::draw::settle_pages_for_save(&mut named, doc.to_write.doc()) {
            Ok(()) => {
                crate::draw::fields::refresh_page_name_fields(&mut named, &crate::draw::fields::Env::none());
                named
            }
            Err(_) => kept.doc,
        };
        // A page given a new name is a change of the content: the bookkeeping of an unedited visit is not kept for it.
        inputs.write_options.content_unchanged = false;
        doc.to_write = WriterDoc::Owned(Box::new(named));
        words
    } else {
        None
    };
    // **A language cell of a drawing written from the model is the tag alone**: the files hold `V="fr-FR"` with no formula and no unit, and a cell that holds the string formula
    // `"fr-FR"` is read by the program that opens the file as an error and falls back to a language of its own. The writer is handed the drawing with the cells so written, so that the check after the
    // save compares the file with the drawing it was written from (a formula it did not keep would be a difference), and the drawing becomes what the file reads as. A save into a file writes the
    // cells an edit wrote the same way, and leaves the ones the file holds as they are.
    let plain = if inputs.from_model { diacraft_vsdx::plain_languages(doc.to_write.doc(), None) } else { None };
    if let Some(plain) = plain {
        doc.to_write = WriterDoc::Owned(Box::new(plain));
    }
    // **A formula of a file written from the model has the form every program reads**, asked for here for the same check.
    let common = if inputs.from_model { diacraft_vsdx::in_common_form(doc.to_write.doc(), &inputs.write_options) } else { None };
    if let Some(common) = common {
        doc.to_write = WriterDoc::Owned(Box::new(common));
    }
    // **What a stencil file says** (to -3; `stencil_meta`): its title, its masters' prompts and no Quick Shapes, in the copy that is written and never in
    // the drawing. A save into its own file with no change writes that file as it was.
    doc.stencil = written_kind(save, inputs) == Kind::Stencil;
    doc.into_own_file = inputs.source.is_some()
        && (!inputs.from_model || plan.whole)
        && (!by_extension || plan.own.as_ref().is_some_and(|(_, resolved, _)| is_the_open_drawing(&plan.target, &[Some(resolved)])));
    let dressed = if doc.stencil {
        // A save back into the file keeps the prompt the file already holds.
        let held = inputs.baseline.as_deref();
        stencil_meta::for_file(
            doc.to_write.doc(),
            &stencil_meta::Save { new_file: !doc.into_own_file, rewrites: !doc.into_own_file || s.is_dirty(), held },
        )
    } else {
        None
    };
    if let Some(stencil) = dressed {
        // A master Prompt filled for the file leaves the drawing and its preview as read. A changed title or omitted Quick Shapes changes document data.
        let current = doc.to_write.doc();
        inputs.write_options.content_unchanged =
            inputs.write_options.content_unchanged && stencil.title == current.title && stencil.diacraft == current.diacraft;
        doc.to_write = WriterDoc::Owned(Box::new(stencil));
    }
}

/// Phase six: the writer writes the file, the check reads it back, and the answer is put in words.
pub(super) fn write_of(save: &VsdxSave<'_>, inputs: &Inputs, doc: &mut DocumentPlan) -> std::result::Result<WritePlan, NotMade> {
    let (s, cmd) = (&save.plan.taken, &*save.plan.cmd);
    // The PNG that stands for each SVG and WebP picture, which the writer writes beside it as DiaCraft's own data, or leaves the picture's own part.
    let mut undrawn = Vec::new();
    doc.to_write.change(|given| {
        let (made, not) = crate::picture_standin::for_writer_of(Cow::Borrowed(given));
        undrawn = not;
        Ok(made)
    })?;
    // The comments as a file is written with them: nothing a deletion took from them; the drawing in the session keeps the whole list.
    doc.to_write.change(|given| Ok(crate::draw::comments::as_written(given)))?;
    // The rows of each path as the file has them, before the masters are looked at: one whose rows alone are numbered otherwise than in the drawing is not changed.
    number_paths(inputs, doc)?;
    // The icons of the masters that are new or changed, drawn in the copy that is written.
    draw_icons(save, inputs, doc)?;
    let whole = inputs.original().is_none().then_some(inputs.write_options.content_unchanged);
    let needs = Needs::to_write(&inputs.doc, doc.to_write.doc(), inputs.source.as_ref(), whole);
    let room = check_save_peak(cmd, s, needs)?;
    let options = WriteOptions { check_room: Some(room.spare), counted_file: needs.file, ..inputs.write_options.clone() };
    let mut written = write_with_threads(doc.to_write.doc(), inputs.original().as_ref(), &options, crate::threads::save_threads_within(room.beside))
        .map_err(|e| match e {
            // The caller's choice, which a frontend asks the person for, and not a failure of the writer.
            WriteError::MacroProject => macros_not_allowed(cmd, format!("the drawing could not be saved: {e}")).into(),
            e => {
                // The technical sentence is for the log; the person is told the words of its cause.
                log::warn!("`{cmd}` could not save the drawing: {e}");
                let refusal =
                    failed(cmd, crate::shown(&format!(crate::said!("the drawing could not be saved: {why}."), why = e.for_a_person()), 300));
                // (A check that had the room for a whole second copy was short of the reader's own budget, which nothing that is let go of adds to.)
                let short = e.is_for_the_check() && needs.most.saturating_sub(needs.least) > room.spare;
                if short { NotMade::NoRoom { beside: needs.most, refusal } } else { NotMade::of_class(refusal, e.class()) }
            }
        })?;
    // **A Save As over the drawing's own file is a save into it**: a data list DiaCraft could not read would be gone from the file, so nothing is written.
    if written.unread_data_left_out && doc.into_own_file {
        return Err(failed(cmd, format!("the drawing could not be saved: {}", WriteError::UnreadData)).into());
    }
    // **The check after the save**: the file is compared with the drawing it was written from, by the model the writer read it back as, whether it was written from the
    // model or spliced into the drawing's own file (a splice that loses something is told too). The drawing compared is the one the writer wrote: the one it was given with
    // its own forms (`Written::as_written`: low-numbered masters numbered from 5, page names the opening program keeps, language cells as tags, cells of another page in full); a model save was given the last three above. What
    // a splice carries byte for byte reads back as it was read, so it is no difference. A macro project left out at this save or an earlier one is the person's choice (`asked`), and no loss.
    let given = written.as_written.as_ref().unwrap_or(doc.to_write.doc());
    let read_as = inputs.baseline.as_deref().filter(|_| took_the_files_package_data(inputs.source.as_ref(), inputs.from_model));
    let checked = check::compare(&check::as_left(given, (&inputs.doc, read_as)), &written.document, inputs.asked.drop_macros);
    written.as_written = None;
    // **What the file carries**: a structured field and never a warning, for a file written from the model. The warning the writer makes of the signatures is the field's.
    let carried = if inputs.from_model {
        let signatures = across::classes::signatures_of(doc.to_write.doc(), diacraft_doc::Format::Vsdx)
            .saturating_add(across::classes::signatures_of(doc.to_write.doc(), diacraft_doc::Format::Odf));
        written.warnings.retain(|w| !w.contains(crate::said!("digital signature(s) in this file no longer match it")));
        across::carried_into_vsdx(doc.to_write.doc(), written.carried, signatures).map_err(|why| failed(cmd, why))?
    } else {
        Carried::none()
    };
    for failure in &mut undrawn {
        failure.stays_in_file = crate::picture_standin::stays_in_file(&written.document, failure);
    }
    // What stands in the file as a picture alone, or as an empty frame, is said once, by the save that writes the file from the drawing.
    let extension = written.read_back.variant.unwrap_or(save.named).extension();
    let shown_alone = if inputs.from_model { across::shown_alone::words(doc.to_write.doc(), &written.natively, extension) } else { Vec::new() };
    let (said, warnings) = save_words_of(doc, (undrawn, shown_alone), &doc.given, &written);
    let result = save_result_of(&written, carried, &checked, warnings, said);
    Ok(WritePlan { written, checked, result })
}

/// Gives the copy that is written the icons of its masters ([`master_icons`]).
fn draw_icons(save: &VsdxSave<'_>, inputs: &Inputs, doc: &mut DocumentPlan) -> Result<()> {
    let splice = !inputs.from_model;
    let held = held_by_the_file(inputs);
    // A save with no edit into the drawing's own file draws nothing; a file written from the model is written anew.
    let draws = !splice || !doc.into_own_file || save.plan.taken.is_dirty();
    let ask = master_icons::Save { held, splice, draws };
    doc.to_write.change(|given| Ok(master_icons::for_file(given, ask).map_or(Cow::Borrowed(given), Cow::Owned)))?;
    Ok(())
}

/// Gives the rows of each path in the copy that is written the numbers of the file. The writer does the same with what it is given; the drawing in the session keeps its own.
fn number_paths(inputs: &Inputs, doc: &mut DocumentPlan) -> Result<()> {
    let held = held_by_the_file(inputs).filter(|_| !inputs.from_model);
    // A file whose reading is not at hand cannot say which numbers are its own: the writer reads it.
    if !inputs.from_model && held.is_none() {
        return Ok(());
    }
    doc.to_write.change(|given| Ok(diacraft_vsdx::paths_in_order(given, held, &inputs.write_options).map_or(Cow::Borrowed(given), Cow::Owned)))?;
    Ok(())
}

/// The drawing that the drawing's file reads as, which a save into it compares with.
fn held_by_the_file(inputs: &Inputs) -> Option<&Document> {
    inputs.file().or(inputs.baseline.as_deref())
}

/// The notes of a save in words, and the first of them shown.
fn save_words_of(
    doc: &DocumentPlan,
    (undrawn, shown_alone): (Vec<Failure>, Vec<String>),
    given: &across::onto::Given,
    written: &Written,
) -> (usize, Vec<String>) {
    // Said in words, before the writer's own: the file is saved without the list of stencils that are open (its DiaCraft data is of a later build's).
    let mut said: Vec<String> = Vec::new();
    if doc.whole {
        said.push(WRITTEN_WHOLE.to_owned());
    }
    if let Some(what) = doc.not_recorded {
        said.push(not_recorded_words(what));
    }
    said.extend(doc.names_said.clone());
    said.extend(crate::picture_standin::vsdx_words(&undrawn));
    said.extend(shown_alone);
    said.extend(across::onto::left_out_words(given));
    said.extend(across::hidden_words::warning(doc.to_write.doc(), across::hidden_words::Target::Vsdx));
    said.extend(written.warnings.iter().cloned());
    let warnings: Vec<String> = said.iter().take(WARNINGS_SHOWN).cloned().collect();
    (said.len(), warnings)
}

/// The answer of a VSDX save.
fn save_result_of(written: &Written, carried: Carried, checked: &check::Outcome, warnings: Vec<String>, said: usize) -> Value {
    json!({
        "bytes": written.bytes.len(),
        "variant": written.read_back.variant.map(|v| v.extension()),
        "macros_dropped": written.macros_dropped.len(),
        "dirty": false,
        "parts": {
            "kept": written.kept,
            "rewritten": written.rewritten.len(),
            "added": written.added.len(),
            "removed": written.removed.len(),
        },
        "carried": carried.to_json(),
        "checked": checked.to_json(),
        "warnings": warnings,
        "warning_count": said,
    })
}

/// Phase seven: the check's verdict, the drawing's settling and the made file.
pub(super) fn finish(save: &VsdxSave<'_>, inputs: Inputs, doc: DocumentPlan, write: WritePlan) -> Made {
    let VsdxSave { plan, named, .. } = save;
    let (s, named) = (&plan.taken, *named);
    // The drawing of a file written whole stands on a VSDX file and is written as one that stands on none, or on the file whose form it has.
    let working = s.crossed().map_or(plan.working.filter(|_| !plan.whole), |crossed| crossed.from);
    let WritePlan { mut written, checked, result } = write;
    let Inputs { from_model, asked, macro_enabled, held_time, content_unchanged, natively, .. } = inputs;
    let DocumentPlan { settled, to_write, given, restore_from, listed_data, adopts_what_was_settled, stencil, for_others, .. } = doc;
    // **The drawing keeps what it holds when the check found a difference**: the model the file reads as is then a lesser drawing, and the one in the session is the one that has it all.
    let check_clean = nothing_lost(&checked, true);
    // A save into the file that leaves something out takes the file's reading with it put back unless a difference was found: a check that could not finish found none.
    let may_restore = nothing_lost(&checked, from_model);
    let bytes = std::mem::take(&mut written.bytes);
    let added_cells = std::mem::take(&mut written.added_cells);
    // (The copy given to the writer is let go of before the closure takes the drawing: the copy may borrow it.)
    drop(to_write);
    // The drawing takes the stencil list its save wrote, so that it reads back as the drawing that was saved.
    let settled = match listed_data.as_ref() {
        Some(diacraft) => Arc::new(keeping_diacraft(Document::clone(&settled), Some(diacraft))),
        None => settled,
    };
    // The writers give an edited file and every Save As the save's time, and leave a Save with no edit the file's own: the drawing takes what the file holds.
    let saved_at = written.document.props.modified.clone();
    let restamp = restamp_of_a_new_time(s, saved_at.as_ref(), held_time.as_ref(), content_unchanged);
    let writer = if from_model { Writer::VsdxModel } else { Writer::VsdxSplice };
    let settle: Settle = Box::new(move |file| {
        // **The session holds the drawing once**: the model the file reads as takes the drawing's own shapes, pages and masters where they are equal, whichever of the two becomes the drawing below.
        hold_once(&mut written.document, &settled);
        let change = across::adopts_by_working_file(working, &given) || across::adopts_for_objects(working, &written);
        let adopt = from_model && change && across::adopts(&written, &given) && check_clean;
        // **A Save As that left something out**: the drawing becomes what the file reads as, with what was left out put back on it (`across::dropped::restore`), when that holds all the
        // drawing did but what was left out, and the file's baseline is the drawing as the writer is given it. A save into the file that left the shapes of objects out gives the same again. **Not when
        // the check found a difference**: the file's reading is then a lesser drawing, and the one in the session is the one that has it all.
        let restored = (!adopt && !asked.is_empty() && (from_model || given.left.shapes > 0) && may_restore && across::came_back(&written))
            .then(|| across::dropped::restore(written.document.clone(), restore_from.as_ref().unwrap_or(&settled), given.left, &written.natively))
            .flatten();
        let file = file
            .with_extension(Some(named.extension()))
            .with_written_here()
            .with_asked(asked)
            .with_natively(across::natively::union(&natively, &written.natively));
        // The drawing the save began with is clean once it is saved; a drawing that was put in order, or given old glue formulas or routable cells, is the drawing in the session from now on (what its file holds).
        let kept = |file: OpenFile, baseline: Document| {
            if adopts_what_was_settled { SavedFile::adopting(Document::clone(&settled), file, baseline) } else { SavedFile::of(file, baseline) }
        };
        let for_session = |doc: Document| settings::with_entries_of(stencil_meta::for_session(doc, stencil.then_some(&*settled)), &settled);
        // **The drawing becomes what the file reads as** after a save across to VSDX, when that holds everything the drawing did (`across`, "the model after a save across"): the next save into the file
        // is a splice that compares the drawing with the file as it reads, and a drawing that held an `.odg`'s frame where the file holds an embedding would be refused ("a change to the picture of a shape").
        // One that was changed while it was saved keeps that frame, and is written whole until it becomes this.
        if adopt {
            // (The masters of a flowchart with lanes and the wider blocks of labels are the file's: the drawing goes on without them.)
            let without = without_what_is_the_files(&written.document);
            let adopted = as_drawn(without.unwrap_or_else(|| written.document.clone()), &added_cells, &for_others);
            let adopted = for_session(adopted);
            return SavedFile::adopting(adopted, file, written.document).in_the_form_of(working);
        }
        let Some(restored) = restored else { return kept(file, written.document) };
        // (The drawing as the writer is given it, of the drawing that is kept: the baseline the next save compares with.)
        let baseline = across::dropped::given(&restored, asked, !macro_enabled && asked.drop_macros).ok().map(|(baseline, _)| baseline.into_owned());
        match baseline {
            Some(baseline) => {
                let restored = as_drawn(without_what_is_the_files(&restored).unwrap_or(restored), &added_cells, &for_others);
                let saved = SavedFile::adopting(for_session(restored), file, baseline);
                // A drawing of a VSDX file has the form of the file already.
                if working == Some(FileFormat::Vsdx) { saved } else { saved.in_the_form_of(working) }
            }
            None => kept(file, written.document),
        }
    });
    Made::new(writer, FileFormat::Vsdx, result, bytes, &plan.path, plan.target.clone(), settle).records(saved_at, restamp)
}

/// `read`, what the written file reads as, without what the save and its writer gave the file for other programs: the drawing in the window does not change by it. What else the writer was given stays.
fn as_drawn(read: Document, added: &AddedCells, for_others: &ForOthers) -> Document {
    for_others.taken_off(added.taken_back(&read).unwrap_or(read))
}

/// A drawing read from a file without what is the file's alone: the masters of a flowchart with lanes, what the lists say to
/// other programs, the strips of titles as lengths, the wider blocks of labels and the blocks of
/// connectors' labels. `None` when it holds none of them.
pub(in crate::cmd::file) fn without_what_is_the_files(doc: &Document) -> Option<Document> {
    let without = lane_masters::taken_out(doc);
    let without = across::list_heads::taken_out(without.as_ref().unwrap_or(doc)).or(without);
    let without = across::list_heads::members::taken_out(without.as_ref().unwrap_or(doc)).or(without);
    let without = across::title_strips::taken_out(without.as_ref().unwrap_or(doc)).or(without);
    let without = across::long_words::taken_out(without.as_ref().unwrap_or(doc)).or(without);
    across::line_words::taken_out(without.as_ref().unwrap_or(doc)).or(without)
}

/// Whether the check after a save found that the file holds what the drawing holds: it finished with no class that differs. A check that could not finish says so only when `strict`: a save into the file
/// takes the file's reading as it did before it was checked, when nothing was found to be lost.
fn nothing_lost(checked: &check::Outcome, strict: bool) -> bool {
    match checked {
        check::Outcome::Checked(found) => found.classes.is_empty(),
        check::Outcome::Unchecked(_) => !strict,
    }
}
