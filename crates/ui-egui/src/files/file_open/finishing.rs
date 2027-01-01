//! The end of a reading: the drawing that was read is shown, or the person and the program that waits are told why it is not.

use std::path::Path;

use diacraft_engine::{EngineError, OpenProblem};
use diacraft_i18n::{n_, tl};
use serde_json::{Value, json};

use super::outgoing::Outgoing;
use super::{Failure, OpenJob, OpenKind, OpenRequest, Opened, Origin, answer_text, failure_text, name_of};
use crate::app::DiacraftApp;
use crate::state::drawings::{DrawingId, Place};

/// The command whose doing an open is, for a refusal.
const OPEN: &str = "file.open";

impl DiacraftApp {
    /// Takes in what the thread of `job` brought back.
    pub(super) fn finish_open(&mut self, job: OpenJob, outcome: Result<Opened, Failure>) {
        let OpenJob { name, outgoing, request, .. } = job;
        let Some((request, outcome)) = self.or_wait_for_a_stencil(&name, request, outcome) else { return };
        self.ui.stencil_files.open_reruns = 0;
        // Whatever the reading was, what the host kept of the file is not needed now: the engine has the bytes, or has refused them.
        self.release_file(&request.path);
        let answer = match self.show_outcome(&request, &outgoing, outcome) {
            Ok(shown) => Ok(shown),
            Err(failure) => {
                if let Failure::Panicked(msg) = &failure {
                    log::error!("opening {name} stopped on a panic: {msg}");
                }
                let gone = request.origin == Origin::Recent
                    && matches!(&failure, Failure::Refused(EngineError::CannotOpen { problem: OpenProblem::NotFound, .. }));
                let text = if gone { self.gone_words(&request.path) } else { self.words_of_failure(&name, &failure) };
                self.opening.banner = Some(text.clone());
                // A recent drawing that is gone keeps its row, and the message offers to take it off.
                self.opening.banner_recent = gone.then(|| request.path.to_str().map(|p| (text.clone(), p.to_owned()))).flatten();
                // A program is told a refusal of the engine in the engine's own words, and every other failure in English.
                Err(if let Failure::Refused(error) = &failure { error.to_string() } else { self.answer_words(&name, &failure) })
            }
        };
        if let Some(reply) = request.reply {
            let _ = reply.send(answer);
        }
    }

    /// Opens the file at `path` in a tab of its own before this returns, for a command of a program that answers at once. The `Err` says why it is not open, as `file.open` says it.
    pub(crate) fn open_in_a_tab_now(&mut self, path: &Path, kind: OpenKind) -> diacraft_engine::Result<Value> {
        if !self.gives_way() {
            self.switch_verdict().map_err(|reason| EngineError::Disabled { cmd: OPEN.to_owned(), reason })?;
        }
        let request = OpenRequest { path: path.to_path_buf(), kind, place: Place::Tab, origin: Origin::Program, reply: None };
        let (name, outgoing) = (name_of(path), self.outgoing());
        let outcome = self.to_read(&request).read();
        let failed = |msg: String| EngineError::Failed { cmd: OPEN.to_owned(), msg };
        let Some((request, outcome)) = self.or_wait_for_a_stencil(&name, request, outcome) else {
            return Err(failed(format!("{name} waits for a stencil that is not loaded yet, and opens when it has come")));
        };
        self.show_outcome(&request, &outgoing, outcome).map_err(|failure| match failure {
            Failure::Refused(error) => error,
            other => failed(self.answer_words(&name, &other)),
        })
    }

    /// In the browser, a file whose reading needs a stencil's file that has not come (a draw.io diagram's library shapes) is kept, with what the file host holds of it, and read again when
    /// the stencil's file has come or failed (`stencil_wait.rs`): the answer is then `None`. The open drawings stay as they were meanwhile.
    fn or_wait_for_a_stencil(
        &mut self,
        name: &str,
        request: OpenRequest,
        outcome: Result<Opened, Failure>,
    ) -> Option<(OpenRequest, Result<Opened, Failure>)> {
        if let Err(Failure::Refused(EngineError::NotLoaded { stencil, .. })) = &outcome
            && self.has_stencil_host()
            && self.ui.stencil_files.open_reruns < crate::host::stencil_host::MOST_RERUNS
        {
            self.gather_for_open(stencil, name, request);
            return None;
        }
        Some((request, outcome))
    }

    /// Shows what was read, or the tab of the drawing that is the file already. → the answer for a program: that of the engine, and for a drawing in a tab of its own its number.
    fn show_outcome(&mut self, request: &OpenRequest, outgoing: &Outgoing, outcome: Result<Opened, Failure>) -> Result<Value, Failure> {
        match outcome {
            Ok(opened) => self.show_opened(request, outgoing, opened),
            Err(Failure::OpenAlready(id)) => {
                let answer = self.show_open_already(id).map_err(Failure::NoTab)?;
                // By the path it was opened by: another path that leads to the file makes no row of its own.
                if let Some(path) = self.session.drawing_path().map(Path::to_path_buf) {
                    self.record_opened(request, &path);
                }
                Ok(answer)
            }
            Err(failure) => Err(failure),
        }
    }

    fn show_opened(&mut self, request: &OpenRequest, outgoing: &Outgoing, opened: Opened) -> Result<Value, Failure> {
        let Opened { mut session, mut result, stencil_notes } = opened;
        if request.place == Place::Front && !outgoing.held.ptr_eq(&self.session.document_version()) {
            return Err(Failure::DrawingChanged);
        }
        // The drawing that is replaced, whose last version is kept.
        let mut replaced = None;
        // What a person opens in a tab gives way to a change made meanwhile: the start's drawing is then no untouched one, and stays.
        if request.place == Place::Front || self.gives_way() {
            // The stencils open for editing stay open, with their changes, as `file.open` keeps them.
            session.carry_editable_stencils(&mut self.session).map_err(Failure::Refused)?;
            {
                replaced = self.take_for_keeping();
            }
            self.replace_session(session);
            self.count_a_new_drawing(&result);
        } else {
            self.add_read_session(session, outgoing.last_choice).map_err(Failure::NoTab)?;
            if matches!(request.kind, OpenKind::Copy { .. }) {
                self.drawings.give_number_back();
            }
        }
        self.began_opened_drawing(&result, Some(&request.path));
        self.keep_the_replaced(replaced);
        // After the drawing's own notices are cleared: the stencils that did not open again are said beside the drawing that was read.
        if !stencil_notes.is_empty() {
            self.set_drawing_notice(&crate::stencils::stencil_files::notes_message(&stencil_notes));
        }
        self.record_opened(request, &request.path);
        if request.place == Place::Tab {
            self.name_the_drawing_in(&mut result);
        }
        Ok(result)
    }

    /// What the person opened in the window goes to the top of the list of recent drawings, read now or open already: a drawing with a file of its own,
    /// and no template made into a new drawing, no import with no file, no stencil.
    fn record_opened(&mut self, request: &OpenRequest, file: &Path) {
        if request.origin != Origin::Program && matches!(request.kind, OpenKind::Open { .. }) {
            self.record_recent(file);
        }
    }

    /// The drawing in front was read from a file: it shows its first page, fitted, with its View settings as the drawing holds them (`window_settings.rs`). `from` is the file, when
    /// it is known: a draw.io diagram's card says what the open did (`open_note.rs`), and the Save dialog of the drawing made of it starts in the file's folder.
    pub(crate) fn began_opened_drawing(&mut self, result: &Value, from: Option<&Path>) {
        self.drawing_replaced();
        // A copy of a file (Open a copy) is named after it until it is saved: "Copy of plan.vsdx".
        if result.get("file").and_then(|f| f.get("as_copy")).and_then(Value::as_bool) == Some(true) {
            self.recent_menu.named_copy(from.map(name_of));
        }
        self.ui.stencils.forget_list();
        self.showed_template_stencils(result);
        self.ui.page = None;
        self.ui.views.clear();
        self.ui.pictures.reset();
        self.ui.print.began_another_drawing();
        self.ui.backstage = None;
        self.edit_reset();
        self.clear_drawing_notice();
        // What the drawing shows: a new drawing's settings with no windows part, its drawing window's with one, and where that holds no
        // value the grid and the rulers off, the guides on, the connection points off (`window_settings.rs`).
        self.showed_drawings_window_settings();
        self.opening.banner = None;
        let file = result.get("file");
        // `file.open` lists the reader's warnings under `file`; `file.new {template}` lists them at the top of its answer (and counts them in `file`).
        let warnings: Vec<String> = file
            .and_then(|f| f.get("warnings"))
            .or_else(|| result.get("warnings"))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|w| w.as_str().map(str::to_owned)).collect())
            .unwrap_or_default();
        let total = file.and_then(|f| f.get("warning_count")).and_then(Value::as_u64).unwrap_or(warnings.len() as u64);
        // An import's `warning_count` adds up the counts of every class (forty shapes are forty), and its warnings are the sentences, one for each class: the list says how many
        // sentences there are past the first twenty, not how many times something happened.
        let total = crate::files::open_note::sentences_of(result).unwrap_or(total);
        self.opening.read_notes = (warnings, total);
        // The card of an import, and its folder, or none for any other drawing.
        self.set_import_note(result, from);
        self.set_diagram_origin(result, from);
        // In the browser, the files of the drawing's stencils are fetched now, behind everything else (`stencil_host.rs`).
        self.prefetch_stencils_of_drawing();
        // A drawing saved with Show this dialog box on file open ticked shows Refresh Data; nothing is read until the person presses Refresh.
        self.show_refresh_on_open();
    }

    /// The file is open already: its drawing comes to the front as it is, with its changes.
    fn show_open_already(&mut self, id: DrawingId) -> Result<Value, String> {
        self.switch_drawing(id)?;
        self.ui.backstage = None;
        // i18n: {name}: the name of a drawing.
        self.set_notice(&tl!("{name} is open already.").replace("{name}", &self.drawing_name()));
        let mut answer = json!({"already_open": true});
        self.name_the_drawing_in(&mut answer);
        Ok(answer)
    }

    /// What a person is told of `failure`, with the way out that several open drawings leave.
    fn words_of_failure(&self, name: &str, failure: &Failure) -> String {
        let text = failure_text(name, failure, self.session.document().is_some());
        self.with_the_way_out(text, failure, tl!("Closing a drawing makes room."))
    }

    /// The words of [`Self::words_of_failure`] as a program is answered, in English.
    fn answer_words(&self, name: &str, failure: &Failure) -> String {
        let text = answer_text(name, failure, self.session.document().is_some());
        self.with_the_way_out(text, failure, n_!("Closing a drawing makes room."))
    }

    fn with_the_way_out(&self, text: String, failure: &Failure, way_out: &str) -> String {
        let no_memory = matches!(failure, Failure::Refused(EngineError::CannotOpen { problem: OpenProblem::OutOfMemory, .. }));
        if no_memory && self.drawings.are_several() { format!("{text} {way_out}") } else { text }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/file_open/finishing/tests.rs"]
mod tests;
