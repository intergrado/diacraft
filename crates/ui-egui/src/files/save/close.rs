//! The questions about master windows and stencils open for editing: what the window asks about besides the drawing, and the saves it makes of them.
//!
//! A close of a drawing asks about each master window with unsaved changes, in front or behind, then the drawing, then each stencil with unsaved changes. A close of the program asks so about one
//! drawing after the other (`state/drawings/close.rs`), and a close of the window of a master about that window alone. A person's New and Open ask nothing, as every drawing stays open with its
//! master windows and its stencils (`state/drawings/open.rs`). Yes to a master window puts its changes into the master, so that what the master belongs to is unsaved and is asked about after. A No
//! or a Don't Save is kept until something is asked for anew, and closes nothing by itself, so that Cancel at a later question loses nothing. Save writes a stencil to its file, or asks for one with
//! the Save dialog, and a browser hands the file over. A program is not asked: what would replace the drawing while a master window of it is open is refused in the engine's words.

mod answers;
mod saving_of_drawing;
mod unsaved_work;

pub(crate) use answers::Answers;
pub(crate) use saving_of_drawing::SavingOfDrawing;
pub(crate) use unsaved_work::UnsavedWork;

use std::path::{Path, PathBuf};

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{CommandSpec, EngineError, find_command, shown};
use diacraft_i18n::{filled, reason, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use super::close_wait::CloseWait;
use super::told::{save_failure_of, save_notes};
use super::{STENCIL_EXTENSION, Then, sentence};
use crate::app::DiacraftApp;
use crate::dialogs::ask::{Replacing, SaveAgain, is_there};
use crate::files::file_open::{OpenKind, OpenRequest, Origin};
use crate::files::kinds::STENCIL_EXTENSIONS;
use crate::files::save_kinds::{SaveRequest, extension_of, save_kinds};
use crate::host::file_host::Purpose;
use crate::state::drawings::Place;

/// The most characters of a stencil's title that a card shows.
const TITLE_SHOWN: usize = 64;

/// What the question about unsaved changes is about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Subject {
    #[default]
    Drawing,
    /// A master window: its id in `document.list`, and what the window calls it.
    Master { id: String, title: String },
    /// A stencil open for editing: its id in `stencil.list`, and what the window calls it.
    Stencil { id: String, title: String },
}

/// What the window keeps of the questions it asks one after another.
#[derive(Debug, Default)]
pub(crate) struct Closing {
    /// What the card on the screen is about.
    pub(crate) about: Subject,
    /// What the person has answered about the drawing in the window's fields.
    answers: Answers,
    /// The stencil a Save dialog or the name card is open for; `None` when it is open for the drawing.
    pub(crate) picking: Option<String>,
    /// The close that waits for the file of an export or a report.
    pub(super) waiting: Option<CloseWait>,
    /// The words of a file that was not written while the close was being asked about: the close does not happen.
    pub(super) failed_file: Option<String>,
}

/// What the window keeps of a stencil for the save it makes of it.
struct Held {
    file: Option<PathBuf>,
    in_my_shapes: bool,
    title: String,
}

impl Closing {
    /// Forgets the Don't Save said to the drawing: another one has taken its place.
    pub(crate) fn forget_the_drawings_answer(&mut self) {
        self.answers.drawing_discarded = false;
    }

    /// Somebody said to let the drawing go without saving: the person at the question, or a program's `discard`.
    pub(crate) fn say_dont_save(&mut self) {
        self.answers.drawing_discarded = true;
    }

    /// Whether somebody said so.
    pub(crate) fn drawing_was_discarded(&self) -> bool {
        self.answers.drawing_discarded
    }
}

impl DiacraftApp {
    /// The engine's answer to whether its command `spec` can run now, but for what a master window does not stop in the window: File > New and File > Open, which leave the drawing it belongs to
    /// open, and Save and Save As, which go to that drawing (`from_master.rs`). The engine has the one drawing, and refuses.
    pub(crate) fn engine_verdict(&self, spec: &CommandSpec) -> Result<(), String> {
        let is_past_a_master = match spec.id {
            "file.new" | "file.open" => true,
            "file.save" | "file.save_as" => self.ui.drawing_views.shows_a_master(),
            _ => false,
        };
        if is_past_a_master { Ok(()) } else { (spec.enabled)(self.session()) }
    }

    /// Refuses a program's `cmd`, which replaces the drawing and asks nothing, while the drawing is being saved, and while the engine would refuse its own, in the engine's words.
    pub(crate) fn refuse_replacing(&self, cmd: &str) -> diacraft_engine::Result<()> {
        self.refuse_while_saving(cmd)?;
        let enabled = find_command("file.open").map_or(Ok(()), |spec| (spec.enabled)(self.session()));
        enabled.map_err(|reason| EngineError::Disabled { cmd: cmd.to_owned(), reason })
    }

    /// The open a program queued for this frame (`window.recent`, a drawing's row of `window.search`): refused if a master window has come to stand in its way.
    pub(crate) fn start_queued_open(&mut self, ctx: &Context, path: PathBuf) -> Result<(), String> {
        self.refuse_replacing("file.open").map_err(|e| e.to_string())?;
        let kind = OpenKind::Open { edit_template: false };
        self.start_request(ctx, OpenRequest { path, kind, place: Place::Front, origin: Origin::Program, reply: None })
    }

    /// What is not saved of the drawing in the window's fields.
    fn unsaved_work(&self) -> UnsavedWork<'_> {
        UnsavedWork {
            session: &self.session,
            answers: &self.saving.closing.answers,
            delivery_failed: self.saving.delivery_failed,
            delivering: self.stencil_delivery_pending(),
        }
    }

    /// Whether closing the window, or leaving its page, would lose changes: those of a master window, a drawing or a stencil, of the drawing in front or of one behind.
    pub(crate) fn has_unsaved_work(&self) -> bool {
        self.drawing_has_unsaved_work() || self.unsaved_work().any() || self.drawings.has_unsaved_behind()
    }

    /// Whether what the window holds of the drawing has changes that would be lost, whichever document is in front: its own, or a change of the window in front.
    pub(crate) fn drawing_has_unsaved_work(&self) -> bool {
        self.is_dirty() || self.session.drawing_is_dirty()
    }

    /// What `then` would lose of the drawing in front, and so what the question before it is about. `None` when nothing is lost, when the person has said Don't Save to what would be, and when
    /// `then` closes another drawing or none.
    pub(crate) fn lost_by(&self, then: &Then) -> Option<Subject> {
        match then {
            Then::CloseStencil(id) | Then::EndEditing(id) => self.unsaved_work().next_question_of(id),
            Then::CloseMaster(id, master) if self.drawings.held() == Some(*id) => self.unsaved_work().question_about(*master),
            Then::CloseDrawing(id) if self.drawings.held() == Some(*id) => self.unsaved_work().next_question(),
            Then::Close => self.unsaved_work().next_question(),
            _ => None,
        }
    }

    /// Puts the question about `then` on the screen, if it would lose changes: over the drawing it is about, which comes to the front first. → whether `then` is held back: by the question, or as that
    /// drawing cannot come to the front now, which the status bar says.
    pub(super) fn raise_question(&mut self, then: &Then) -> bool {
        if let Err(why) = self.bring_the_drawing_asked_about(then) {
            self.set_notice(&why);
            return true;
        }
        let Some(about) = self.lost_by(then) else { return false };
        self.saving.closing.about = about;
        self.saving.asking = Some(then.clone());
        self.saving.asking_scope = ScopeHandle::capture();
        true
    }

    /// Does `then`. **Every New, Open and close of a person comes here**, whichever control it was. A New and an Open leave every open drawing as it is, so nothing is asked
    /// (`DiacraftApp::goes_ahead`). A close asks first if it would lose changes: the drawing's, a master window's, and those of the stencils open for editing. A label being typed is sent first, so it
    /// counts (M1). **While a card is waiting for its answer another is not raised over it** (as `watch_close` does not): the card on the screen is answered first, and what was asked now is said not to
    /// have been done, so that a card a request raised keeps the place, and the roots, it was raised with. No Don't Save given for an earlier request counts for this one.
    pub(crate) fn ask_then(&mut self, ctx: &Context, then: Then) {
        if !then.closes() {
            if !self.waits_for_a_save(ctx, &then) && self.goes_ahead(ctx, &then) {
                self.proceed(ctx, then);
            }
            return;
        }
        // A close asked for while one waits for a file asks whether to close without it.
        if then == Then::Close && self.ask_to_end_the_wait() {
            ctx.request_repaint();
            return;
        }
        if !self.a_card_waits() {
            self.forget_close_answers();
        }
        // A new request lets go what Close Others had yet to close.
        self.drawings.close_others = None;
        self.ask_on(ctx, then);
    }

    /// Something is asked for anew, or was called off: what the person answered before, about any of the drawings, is forgotten.
    pub(crate) fn forget_close_answers(&mut self) {
        self.saving.closing.answers.forget();
        self.saving.closing.failed_file = None;
        self.drawings.forget_close_answers();
    }

    /// Cancel: nothing is closed and nothing is replaced. Every drawing stays open with its changes, also one that was answered for already, and Close Others stops.
    pub(super) fn call_off_the_question(&mut self) {
        self.saving.asking = None;
        self.drawings.close_others = None;
        self.forget_close_answers();
    }

    /// What the question about a drawing says of the changes that are not saved: that its last version is kept for a while, where the window keeps one.
    pub(super) fn unsaved_changes_words(&self) -> &'static str {
        if self.keeps_versions() {
            return tl!("Without saving, DiaCraft keeps this version for 7 days under File, Recover.");
        }
        tl!("Changes that are not saved will be lost.")
    }

    /// Don't Save: what was asked about is let go, and `then` goes on to the next question, or is done.
    pub(super) fn discard_and_go_on(&mut self, ctx: &Context) {
        let Some(then) = self.saving.asking.take() else { return };
        match self.saving.closing.about.clone() {
            Subject::Drawing => self.saving.closing.answers.drawing_discarded = true,
            Subject::Master { id, .. } | Subject::Stencil { id, .. } => self.saving.closing.answers.discarded.push(id),
        }
        self.ask_on(ctx, then);
    }

    /// The answer Yes to the question about the master window `id`: its changes go into the master (Update), which closes the window, and `then` goes on to what that left unsaved.
    pub(super) fn answer_master_save(&mut self, ctx: &Context, id: &str, title: &str) {
        let Some(then) = self.saving.asking.take() else { return };
        // Saved or closed by a program while the card was up: `then` goes on to what is left.
        if self.session.master_windows().any(|window| window.id == id && window.unsaved)
            && let Err(e) = self.execute("master.close", &json!({"document": id, "update": true}))
        {
            let title = self.master_window_read(id, title);
            self.tell_save_failure(save_failure_of("master", &title, &e));
            return;
        }
        self.ask_on(ctx, then);
    }

    /// Keeps `then` until the save that is starting has worked, with the automation roots in force now.
    pub(super) fn wait_on_save(&mut self, then: Then) {
        self.saving.after = Some(then);
        self.saving.after_scope = ScopeHandle::capture();
    }

    /// The save has worked: what waited on it goes on, under the automation roots it was asked for under. It is a later frame, which may be under none.
    pub(super) fn go_on_after_save(&mut self, ctx: &Context) {
        let scope = std::mem::take(&mut self.saving.after_scope);
        if let Some(then) = self.saving.after.take() {
            scope.run_beneath(|| self.ask_on(ctx, then));
        }
    }

    /// A close of one drawing, of the window of a master or of one stencil, or the end of a stencil's editing, has had its answers.
    pub(super) fn close_answered(&mut self, ctx: &Context, then: &Then) {
        match then {
            Then::CloseStencil(id) => self.end_answered_stencil(id, true),
            Then::EndEditing(id) => self.end_answered_stencil(id, false),
            _ => self.close_answered_tab(ctx, then),
        }
    }

    /// The stencil `id` has had its answers: the master windows of it that are still open have nothing to keep, and the stencil is closed (`close`), or its editing ends.
    /// Nothing for one that a program closed, or ended, meanwhile.
    fn end_answered_stencil(&mut self, id: &str, close: bool) {
        if !self.session.editable_stencils().any(|held| held.id == id) {
            return;
        }
        let discard = self.saving.closing.answers.discards(id);
        let windows: Vec<String> = self.session.master_windows().filter(|window| window.stencil == Some(id)).map(|window| window.id).collect();
        for window in windows {
            if let Err(e) = self.execute("master.close", &json!({"document": window, "update": false})) {
                self.say_failure(&e);
                return;
            }
        }
        let done = if close {
            self.execute("stencil.close", &json!({"id": id, "discard": discard}))
        } else {
            self.execute("stencil.edit", &json!({"stencil": id, "on": false, "discard": discard}))
        };
        if let Err(e) = done {
            self.say_failure(&e);
        }
    }

    fn held_stencil(&self, id: &str) -> Option<Held> {
        self.session.editable_stencils().find(|stencil| stencil.id == id).map(|stencil| Held {
            file: stencil.file.map(Path::to_path_buf),
            in_my_shapes: stencil.in_my_shapes,
            title: shown(stencil.title, TITLE_SHOWN),
        })
    }

    /// The answer Save to the question about the stencil `id`: to its file, or to a file the Save dialog gives, and then the close goes on.
    pub(super) fn answer_stencil_save(&mut self, ctx: &Context, id: &str) {
        let Some(then) = self.saving.asking.take() else { return };
        // Saved or closed by a program while the card was up: the close goes on to what is left.
        if !self.unsaved_work().stencils().any(|stencil| stencil.id == id) {
            self.ask_on(ctx, then);
            return;
        }
        self.wait_on_save(then);
        if self.held_stencil(id).is_some_and(|held| held.file.is_some()) {
            self.save_stencil_in_place(ctx, id, false);
        } else {
            self.save_stencil_as(ctx, id);
        }
    }

    /// `stencil.save`, with `force` when the person has said to overwrite a file that changed on the disk.
    pub(crate) fn save_stencil_in_place(&mut self, ctx: &Context, id: &str, force: bool) {
        match self.execute("stencil.save", &json!({"stencil": id, "force": force})) {
            Ok(done) => self.after_stencil_save(ctx, id, &done),
            Err(EngineError::ChangedOnDisk { .. }) => self.ask_changed(ctx, SaveAgain::Stencil { id: id.to_owned() }),
            Err(e) => self.stencil_save_failed(id, &e),
        }
    }

    /// Asks for the file of the stencil `id`: its title with `.diacraft-stencil`, the types a stencil is saved as, starting in the folder of My Shapes where there is one.
    pub(crate) fn save_stencil_as(&mut self, ctx: &Context, id: &str) {
        let Some(held) = self.held_stencil(id) else {
            self.saving.after = None;
            return;
        };
        self.ask_stencil_file(ctx, id, &held.title);
    }

    /// Asks for the file of a copy of the stencil `id`, called `title`, which is not open for editing: its Save As makes a copy that takes its place.
    pub(crate) fn save_copy_of_stencil_as(&mut self, ctx: &Context, id: &str, title: &str) {
        // A title may hold a mark that no file name can.
        let name = shown(title, TITLE_SHOWN).replace(['/', '\\'], "-");
        self.ask_stencil_file(ctx, id, &name);
    }

    fn ask_stencil_file(&mut self, ctx: &Context, id: &str, title: &str) {
        if self.save_dialog_open() || self.name_card_open() || self.refuse_while_a_file_dialog_is_open() {
            self.saving.after = None;
            return;
        }
        let request = self.stencil_request(id, title);
        self.saving.closing.picking = Some(id.to_owned());
        self.choose_file_to_save(ctx, request, Purpose::SaveStencil);
        // No dialog could be opened: nothing will come back, and nothing is waiting.
        if !self.save_dialog_open() && !self.name_card_open() {
            self.saving.closing.picking = None;
            self.saving.after = None;
        }
    }

    /// What the Save dialog of the stencil `id` is asked: one that was opened from a recovery copy starts at the place it stood at, and the dialog asks before a file there is replaced.
    fn stencil_request(&self, id: &str, title: &str) -> SaveRequest {
        let place = self.place_before_recovery(id);
        let named = place.as_deref().and_then(Path::file_name).and_then(|name| name.to_str()).filter(|name| {
            let kind = extension_of(name).unwrap_or_default();
            STENCIL_EXTENSIONS.iter().any(|known| known.eq_ignore_ascii_case(kind))
        });
        let name = named.map_or_else(|| format!("{title}.{STENCIL_EXTENSION}"), str::to_owned);
        SaveRequest {
            kinds: save_kinds(named.and_then(extension_of).unwrap_or(STENCIL_EXTENSION), true, |_| true),
            directory: place.as_deref().and_then(Path::parent).or_else(|| self.session.my_shapes_folder()).map(Path::to_path_buf),
            name,
        }
    }

    /// Writes the stencil to the file the Save dialog returned. A name with no file type gets the stencil's own, and a file that is there under that name is asked about.
    pub(crate) fn save_stencil_to(&mut self, ctx: &Context, id: &str, path: PathBuf) {
        let Some(text) = path.to_str() else {
            self.opening.banner = Some(tl!("That file name is not text DiaCraft can use, so the stencil was not saved.").to_owned());
            self.saving.after = None;
            return;
        };
        if path.extension().is_some() {
            self.save_stencil_text(ctx, id, text, false);
            return;
        }
        let named = format!("{text}.{STENCIL_EXTENSION}");
        if matches!(is_there(&named), Ok(true)) {
            self.saving.replacing = Some(Replacing::Stencil { id: id.to_owned(), path: named });
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
        } else {
            self.save_stencil_text(ctx, id, &named, false);
        }
    }

    /// `stencil.save_as` to `text`, with `force` when the person has said to overwrite the stencil's own file that changed on the disk.
    pub(crate) fn save_stencil_text(&mut self, ctx: &Context, id: &str, text: &str, force: bool) {
        match self.execute("stencil.save_as", &json!({"stencil": id, "path": text, "force": force})) {
            Ok(done) if done.get("copy_of").is_some() => self.after_stencil_copy(ctx, Path::new(text), &done),
            Ok(done) => self.after_stencil_save(ctx, id, &done),
            Err(EngineError::ChangedOnDisk { .. }) => self.ask_changed(ctx, SaveAgain::StencilAs { id: id.to_owned(), path: text.to_owned() }),
            Err(e) => self.stencil_save_failed(id, &e),
        }
    }

    /// The engine wrote the stencil: say so, hand it over in a browser, and go on with what the question was about.
    fn after_stencil_save(&mut self, ctx: &Context, id: &str, done: &Value) {
        // A copy takes its original's place: the stencil that holds the file is the copy.
        let id = done.pointer("/stencil/id").and_then(Value::as_str).unwrap_or(id);
        let Some(held) = self.held_stencil(id) else {
            self.saving.after = None;
            return;
        };
        let name = held.file.as_deref().and_then(Path::file_name).map_or(held.title, |n| shown(&n.to_string_lossy(), TITLE_SHOWN));
        let (head, suffix) = (filled(tl!("Saved {name}."), &[("name", &name)]), save_notes(done, &name));
        self.opening.banner = None;
        // Writing it in the browser is not a save to a file: the host hands it over, except for a stencil of My Shapes, which the store keeps.
        if let Some(path) = held.file.filter(|_| self.has_file_host() && !held.in_my_shapes) {
            self.set_notice(&filled(tl!("Saving {name}…"), &[("name", &name)]));
            self.hand_over_stencil(ctx, &path, &head, suffix.trim(), id);
            return;
        }
        self.saving.closing.answers.undelivered.retain(|other| other != id);
        self.set_notice(&format!("{head}{suffix}"));
        self.go_on_after_save(ctx);
    }

    /// The engine wrote a copy of a stencil that was not open for editing: say so, and what it left out, and hand the file over in a browser. The original is not held for
    /// editing, so nothing waits on it.
    fn after_stencil_copy(&mut self, ctx: &Context, path: &Path, done: &Value) {
        self.saving.after = None;
        self.opening.banner = None;
        let name = path.file_name().map_or_else(|| tl!("The stencil").to_owned(), |name| shown(&name.to_string_lossy(), TITLE_SHOWN));
        let head = filled(tl!("Saved {name}."), &[("name", &name)]);
        let left = done.get("left_out").and_then(Value::as_array).map_or(0, Vec::len);
        let suffix = if left == 0 {
            String::new()
        } else {
            let left = u64::try_from(left).unwrap_or(u64::MAX);
            format!(" {}", tn!(left, "{n} master was left out of the copy.", "{n} masters were left out of the copy."))
        };
        let copy = done.get("stencil").and_then(|stencil| stencil.get("id")).and_then(Value::as_str);
        let in_my_shapes = self.session.my_shapes_folder().is_some_and(|folder| path.starts_with(folder));
        match copy.filter(|_| self.has_file_host() && !in_my_shapes) {
            Some(copy) => {
                self.set_notice(&filled(tl!("Saving {name}…"), &[("name", &name)]));
                self.hand_over_stencil(ctx, path, &head, suffix.trim(), copy);
            }
            None => self.set_notice(&format!("{head}{suffix}")),
        }
    }

    /// The browser's answer to the hand-over of a stencil's file. One it did not hand over is unsaved still, and the close that waited on it is called off.
    pub(crate) fn finish_stencil_delivery(&mut self, ctx: &Context, id: &str, failure: Option<&str>) {
        self.saving.closing.answers.undelivered.retain(|other| other != id);
        let Some(why) = failure else {
            self.go_on_after_save(ctx);
            return;
        };
        self.saving.closing.answers.undelivered.push(id.to_owned());
        self.set_notice(tl!("The stencil was not saved to a file."));
        // i18n: {why}: why the browser did not take the file, a sentence.
        let failed = tl!("The file could not be handed over. {why} The stencil is still open and not saved.");
        self.tell_save_failure(filled(failed, &[("why", &sentence(&reason(why)))]));
    }

    fn stencil_save_failed(&mut self, id: &str, error: &EngineError) {
        let title = self.held_stencil(id).map_or_else(|| tl!("The stencil").to_owned(), |held| held.title);
        self.tell_save_failure(save_failure_of("stencil", &title, error));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/save/close/tests.rs"]
mod tests;
