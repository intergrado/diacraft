//! **A save beside its session**: what a save takes out of the session ([`SaveInputs`]), and how the session takes back what the save made ([`SavedFile`]), of the drawing as it is by then.

pub(crate) mod let_go;

mod doc_mark;
mod forms;
mod save_inputs;
mod saved_file;
mod stamps;
mod written_out;

pub(crate) use save_inputs::{SaveInputs, TakenFrom};
pub(crate) use saved_file::{Crossed, SavedFile};

pub(super) use doc_mark::DocMark;
pub(super) use forms::Forms;
pub(super) use stamps::Stamps;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Weak};

use diacraft_doc::Document;
use serde_json::Value;

use super::{DocId, Session};
use crate::cmd::{self, MadeSave, SaveJob, find_command};
use crate::draw::counted_ids::counted_highest;
use crate::draw::page_index::PageIndex;
use crate::error::{EngineError, Result, internal, shown};

impl Session {
    /// The count of [`Session::panics_caught`], for the work of a save on another thread.
    pub(crate) fn panic_count(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.panics_caught)
    }

    /// **Begins a save**, the first of its three calls: takes out of the session what making the file needs, and refuses at once what can be told before anything is made (no file yet, a name
    /// that is no type, a link, a file that something else has changed). Nothing in the session changes, and nothing is written.
    ///
    /// The caller then runs [`SaveJob::make`] and [`MadeSave::write`], on any thread, and gives the [`MadeSave`] back to [`Session::finish_save`]. `command` is one of `file.save`,
    /// `file.save_as`, `file.check_compatibility`, `stencil.save` and `stencil.save_as`, and `params` are its params: the command itself is the same calls in a row.
    ///
    /// # Errors
    /// What the command answers, in its words; [`EngineError::UnknownCommand`] for a command that makes no file of a save.
    pub fn begin_save(&mut self, command: &str, params: &Value) -> Result<SaveJob> {
        let known = find_command(command).zip(cmd::save_begun_by(command));
        let (spec, begin) = known.ok_or_else(|| EngineError::UnknownCommand(shown(command)))?;
        if self.depth > 0 {
            return Err(internal(spec.id, "a save is begun by a frontend, and not inside a command"));
        }
        let (job, params) = self.run_checked(spec, params, begin)?;
        Ok(job.called_by(spec, params.into_owned()))
    }

    /// **Finishes a save**, the last of its three calls: tells the session of the file that was written → the answer of the command.
    ///
    /// * The drawing is as it was when the save began: it is saved, as the command leaves it.
    /// * The drawing has been changed since: the file holds it as it was, and is the drawing's own from now on. The drawing keeps its changes and stays unsaved, and the answer's `dirty` is
    ///   true. An undo back to what was saved makes it clean.
    /// * The drawing was closed or replaced: the session is told nothing, and the answer has `drawing_gone: true` and says it in its first warning.
    ///
    /// **The call runs within the folders that automation could reach when the save was begun**, whoever makes it: a frontend finishes the save of a request in a later frame, and what is written
    /// or read here is the request's.
    ///
    /// Files of My Shapes and files in memory are written here, through the session's store. So is a save that has no room beside the undo steps: only the session can let go of them.
    ///
    /// # Errors
    /// The file was not written ([`MadeSave::write`] was not called, or failed), or could not be written here. The session is as it was.
    pub fn finish_save(&mut self, made: MadeSave) -> Result<Value> {
        let Some((spec, params)) = made.journaled_call().filter(|_| self.depth == 0) else {
            return Err(internal(made.command(), "a save is finished by the frontend that began it, and not inside a command"));
        };
        self.forget_notes();
        let mut value = made.scope().run(|| self.run_guarded(spec.id, |s| made.finish_here(s)))?;
        self.say_all(&mut value);
        let unjournaled = std::mem::take(&mut self.skip_journal);
        if spec.journal && !unjournaled && value.get(cmd::DRAWING_GONE).is_none() {
            self.record(spec.id, Cow::Owned(params));
        }
        Ok(value)
    }

    /// What a save takes out of the session: of the active document. `None` with no document.
    pub(crate) fn save_inputs(&self) -> Option<SaveInputs> {
        let state = self.state.as_ref()?;
        let hold = Arc::new(self.budget.hold(0));
        state.mark.leave_to(&hold, state.published());
        Some(SaveInputs {
            doc: Arc::clone(&state.doc),
            source: state.source.clone(),
            baseline: state.baseline.clone(),
            clean: Arc::clone(&state.clean),
            given_ids: state.given_ids.clone(),
            history: state.history.clone(),
            model_held: state.held.bytes,
            untitled_stencil: state.untitled_stencil,
            crossed: state.forms.crossed(state.history.form()),
            open_stencils: self.stencils.open_builtins().to_vec(),
            unopened_stencils: self.stencils.unopened().to_vec(),
            stencil_bytes: self.stencils.memory_bytes(),
            now: self.now(),
            zone: self.zone(),
            language: self.new_drawing_language(),
            picture_clock: self.picture_clock,
            budget: self.budget.clone(),
            stamp_work: Arc::clone(&self.stamp_work),
            hold,
            taken_from: TakenFrom { mark: Arc::downgrade(&state.mark), version: Arc::downgrade(&state.doc), form: state.history.form() },
        })
    }

    /// The document of this session that has the mark `mark`, whichever is active; `None` once it was closed or replaced.
    pub(crate) fn document_marked(&self, mark: &Weak<DocMark>) -> Option<DocId> {
        let mark = mark.upgrade()?;
        let is_it = |id: &DocId| self.state_of(id).is_some_and(|state| Arc::ptr_eq(&state.mark, &mark));
        self.document_ids().find(|id| is_it(id))
    }

    /// Takes what a save of the active document made, which is still the drawing the save was taken from. `doc` is the drawing that was saved: that one, or it with the name a Save As gave it.
    pub(crate) fn take_saved(&mut self, doc: &Arc<Document>, saved: SavedFile) {
        let SavedFile { file, baseline, adopted, crossed, recorded } = saved;
        if let Some(state) = self.state.as_mut() {
            if !Arc::ptr_eq(&state.doc, doc) {
                self.judged.follow(&state.doc, doc);
                state.doc = Arc::clone(doc);
            }
            let form = state.note_form_saved(state.history.form(), crossed.filter(|_| adopted.is_some()));
            state.history.take_form(form);
        }
        self.record_save(recorded);
        match adopted {
            Some(adopted) => self.adopt_saved_with(adopted, file, baseline),
            None => self.mark_saved(doc, file, baseline),
        }
    }

    /// Takes what a save of the active document made, which has been changed since: `from` is the drawing the save was taken from and `doc` is the one that was saved. The file, its model and
    /// the marks of the `ID`s are those of what was saved, and **the drawing keeps its changes and is unsaved**. It does not become what the file reads as, which would take the changes away: where
    /// its form is not the file's, the next save writes the file whole ([`Crossed`]).
    ///
    /// A step of the history that holds the drawing as it was saved holds it with the time of the save from now on, so that an undo or a redo back to it finds the drawing saved.
    pub(crate) fn take_saved_behind(&mut self, from: &TakenFrom, doc: &Arc<Document>, saved: SavedFile) {
        let SavedFile { file, baseline, adopted: _, crossed, recorded } = saved;
        if let Some(state) = self.state.as_mut() {
            state.note_form_saved(from.form, crossed);
        }
        self.record_save(recorded);
        self.mark_saved(doc, file, baseline);
        if let Some(state) = self.state.as_mut() {
            let clean = Arc::clone(&state.clean);
            state.history.put_in_place(&from.version, &clean);
        }
        self.recount();
    }

    /// What is asked of the drawing's content stamp.
    pub(super) fn stamps(&self) -> Option<Stamps<'_>> {
        let state = self.state.as_ref()?;
        Some(Stamps { doc: &state.doc, source: state.source.as_ref(), budget: &self.budget, work: &self.stamp_work })
    }
}

/// The `ID` a new shape on `page` must be above: the highest that was given on the page (`given`), and the highest the page holds in the model of the file (`baseline`).
pub(super) fn id_floor_of(given: &BTreeMap<u32, u32>, baseline: Option<&Document>, page: u32, index: &mut PageIndex) -> u32 {
    let given = counted_highest(given.get(&page).copied());
    let saved = baseline.and_then(|doc| doc.page(page)).map_or(0, |p| index.stats(&p.shapes).0);
    given.max(saved)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/saving/tests.rs"]
mod tests;
