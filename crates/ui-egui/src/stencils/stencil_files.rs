//! Stencil files from the window: `stencil.open`, `stencil.close` and `shape.drop {stencil}`.
//!
//! More Shapes, Open Stencil shows the desktop app's native chooser on a thread of its own ([`DiacraftApp::with_stencil_picker`]: the
//! crate depends on no dialog library); in the browser the page's host chooses the file and the engine's memory keeps it while the
//! stencil is open (`file_host.rs`). **A file a person chooses is read beside the window's thread** (`stencil_reads.rs`),
//! while a program's `stencil.open` and the browser's file are read where they are asked for. The stencil then has a title row in the Shapes
//! window and is the one shown, Close on the row's menu sends `stencil.close`, and a tile dropped or inserted with Ctrl+Enter sends
//! `shape.drop` with the stencil's id. A drawing read from a file opens the stencils again in its own session (`reopen`). The window
//! commands and what becomes of a master the engine refuses (gap F7) are in `docs/commands/stencils.md`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{TryRecvError, channel};
use std::time::Duration;

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::stencil::OpenedStencil;
use diacraft_engine::{EngineError, Result, Session, guard};
use diacraft_i18n::{filled, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use super::shapes_window::DOCUMENT_STENCIL;
use super::stencil_reads::{Choice, MOST_WAITING, Read, reading_id};
use crate::app::DiacraftApp;
use crate::commands::refusal::{english_reason, refusal_reason};
use crate::features::data::file::chooser_closed;
use crate::files::file_open::FilePicker;

/// How often the window looks again at the dialog's thread if the thread has not woken it.
const POLL: Duration = Duration::from_millis(250);

/// The most stencils a message names that were not opened again: the rest are counted.
const MOST_NAMED: usize = 3;

/// A stencil file the window has open, as the thread that reads a drawing is given it: the path it was opened from, the scope it was opened in, and the model the window's session holds, which the
/// new session takes where the file is as it was.
pub(crate) struct OpenFile {
    path: PathBuf,
    scope: ScopeHandle,
    held: Option<Arc<OpenedStencil>>,
}

impl DiacraftApp {
    /// Gives the window a native chooser for stencil files. Without one, Open Stencil stays quiet.
    pub fn with_stencil_picker(mut self, picker: FilePicker) -> DiacraftApp {
        self.ui.stencils.picker = Some(picker);
        self
    }

    /// Whether there is a chooser for a stencil file and none is on the screen now: whether Open Stencil can be used.
    pub fn can_pick_stencil(&self) -> bool {
        (self.ui.stencils.picker.is_some() || self.has_file_host()) && self.file_dialog().is_none()
    }

    /// Whether the chooser of a stencil file is asked for or on the screen: a command has asked for it and the next frame has not started it yet, or its
    /// thread has not answered yet (the answer is taken in a frame after that, and the file is then read beside the window's thread). **A caller that waits for a chosen
    /// file waits on this, then on [`DiacraftApp::reading_stencils`]**: until both are false the stencil is not open yet, and no frame is owed that would show it.
    pub fn stencil_dialog_open(&self) -> bool {
        self.ui.stencils.want_dialog || self.ui.stencils.pick.is_some()
    }

    /// Shows the chooser on a thread of its own, and opens what it chooses.
    pub(crate) fn pick_stencil(&mut self, ctx: &Context) {
        // With a host (the browser) the page chooses the file and keeps it in the engine's memory while the stencil is open (`file_host.rs`).
        if self.has_file_host() {
            if self.can_pick_stencil() {
                self.ui.stencils.pick = self.host_choose(ctx, crate::host::file_host::Want::Stencil);
            }
            return;
        }
        let Some(picker) = self.ui.stencils.picker.clone() else {
            self.set_notice(tl!("Opening a stencil needs a file dialog, which this build does not have."));
            return;
        };
        if !self.can_pick_stencil() {
            return;
        }
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-stencil-dialog".into()).spawn(move || {
            // A chooser that failed answers nothing, so that the window says it closed: an answer of no file would look like Cancel.
            if let Ok(chosen) = guard::catch_panic(|| picker()) {
                let _ = tx.send(chosen);
            }
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.ui.stencils.pick = Some(rx),
            Err(e) => self.set_notice(&tl!("The file dialog could not be started: {why}").replace("{why}", &e.to_string())),
        }
    }

    /// Starts the chooser a command asked for, takes its answer when it has come, and moves the reads of stencils along. Runs before every frame.
    pub(crate) fn advance_stencil_dialog(&mut self, ctx: &Context) {
        if std::mem::take(&mut self.ui.stencils.want_dialog) {
            self.pick_stencil(ctx);
        }
        self.advance_stencil_reads(ctx);
        self.advance_tile_reads(ctx);
        // After the reads: the row of a file chosen now is drawn before its read starts.
        self.take_chosen_stencil(ctx);
    }

    fn take_chosen_stencil(&mut self, ctx: &Context) {
        let Some(rx) = &self.ui.stencils.pick else { return };
        match rx.try_recv() {
            Ok(chosen) => {
                self.ui.stencils.pick = None;
                if let Some(path) = chosen {
                    self.choose_stencil(path);
                }
                ctx.request_repaint();
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(POLL),
            Err(TryRecvError::Disconnected) => {
                self.ui.stencils.pick = None;
                self.set_notice(chooser_closed());
            }
        }
    }

    /// `stencil.open` of the file at `path`, and the stencil it makes is the one the Shapes window shows. → the engine's answer (`id`, `name`, `masters`, ...);
    /// a refusal is the engine's, in words that hold nothing of the file.
    pub fn open_stencil_file(&mut self, path: &Path) -> Result<Value> {
        let text = path
            .to_str()
            .ok_or_else(|| EngineError::BadParams { cmd: "shapes.openStencil".to_owned(), msg: "the name of the file is not text".to_owned() })?;
        // `execute` notes the file (`noted_stencil_open`), whoever sent the command.
        self.execute("stencil.open", &json!({ "path": text }))
    }

    /// A file a person chose: it is read beside the window's thread ([`DiacraftApp::reading_stencils`]) and shown when it has been. It is opened at once where the window reads nothing for it
    /// (it is open already, no more stencils fit, or there is no such file), and in the browser, which has no thread.
    fn choose_stencil(&mut self, path: PathBuf) {
        if !self.reads_beside(&path) {
            if let Err(e) = self.open_stencil_file(&path) {
                self.stencil_not_opened(&path, &e);
            }
            return;
        }
        match self.ui.stencils.reads.choose(path, ScopeHandle::capture()) {
            Some(row) => self.ui.stencils.pane.reveal_title = Some(reading_id(row)),
            None => self.set_notice(&tn!(
                u64::try_from(MOST_WAITING).unwrap_or(u64::MAX),
                "The stencil could not be opened: {n} stencil file already waits to be read.",
                "The stencil could not be opened: {n} stencil files already wait to be read."
            )),
        }
    }

    /// Whether the file at `path` is read beside the window's thread: not where nothing would be read, and not in the browser.
    fn reads_beside(&self, path: &Path) -> bool {
        let stencils = self.session.stencils();
        !self.has_file_host()
            && path.to_str().is_some()
            && stencils.room_for_one().is_ok()
            && std::fs::canonicalize(path).is_ok_and(|file| stencils.of_file(&file).is_none())
    }

    /// Takes into the window's session the stencil that was read beside it for `choice`, and shows it. **A file that changed since it was read is read again here**
    /// (`Session::reopen_stencil_file`), and a refusal is told as a refusal of the file that was chosen.
    pub(crate) fn take_read_stencil(&mut self, choice: &Choice, read: Read) {
        let Some(text) = choice.path.to_str() else { return };
        let params = json!({ "path": text });
        let taken = read.and_then(|held| {
            // In the scope the file was chosen in, as the command that opened it would run.
            choice.scope.clone().run_replay(|| -> Result<()> {
                let answer = self.session.reopen_stencil_file(text, &held)?;
                self.noted_stencil_open(&params, &answer);
                Ok(())
            })
        });
        if let Err(e) = taken {
            self.stencil_not_opened(&choice.path, &e);
        }
    }

    /// The stencil file at `path` did not open: the status bar says why, unless the command waits for the list of shapes and opens it when that has come (the browser).
    pub(crate) fn stencil_not_opened(&mut self, path: &Path, error: &EngineError) {
        if matches!(error, EngineError::NotLoaded { .. }) && self.ui.stencil_files.waiting.is_some() {
            self.say_failure(error);
            return;
        }
        self.set_notice(&tl!("The stencil could not be opened: {why}").replace("{why}", &refusal_reason(error)));
        // A stencil that did not open is not kept.
        self.release_file(path);
    }

    /// `stencil.open` succeeded (from the window or from a program): the file it was opened from is kept, and the stencil is the one the Shapes window shows, unless a heading of
    /// the search results opened it ([`crate::state::StencilState::keep_view`]).
    pub(crate) fn noted_stencil_open(&mut self, params: &Value, answer: &Value) {
        let Some(id) = answer.get("id").and_then(Value::as_str) else { return };
        if let Some(path) = params.get("path").and_then(Value::as_str)
            && !self.ui.stencils.files.iter().any(|(known, ..)| known == id)
        {
            // The scope this runs in is the one the command ran in: a request's roots, or none for the window's own.
            self.ui.stencils.files.push((id.to_owned(), PathBuf::from(path), ScopeHandle::capture()));
        }
        if !self.ui.stencils.keep_view {
            self.ui.stencils.current = Some(id.to_owned());
        }
        self.ui.stencils.forget_opened();
        // Read the list now, so that what answers the next question about the window has the stencil in it.
        let _ = self.stencil_list();
    }

    /// `stencil.new` succeeded: the new stencil is the one on view.
    pub(crate) fn noted_stencil_new(&mut self, answer: &Value) {
        let Some(id) = answer.get("id").and_then(Value::as_str) else { return };
        self.ui.stencils.current = Some(id.to_owned());
        self.ui.stencils.forget_list();
        let _ = self.stencil_list();
    }

    /// `stencil.save_as` succeeded: the file is kept as an opened one is. A copy of a stencil that was not open for editing (`copy_of` in the answer) stands where the
    /// original stood and is the one on view.
    pub(crate) fn noted_stencil_save_as(&mut self, params: &Value, answer: &Value) {
        let copy = answer.get("stencil").and_then(|stencil| stencil.get("id")).and_then(Value::as_str);
        let id = copy.or_else(|| params.get("stencil").and_then(Value::as_str));
        let (Some(id), Some(path)) = (id, params.get("path").and_then(Value::as_str)) else { return };
        self.ui.stencils.files.retain(|(known, ..)| known != id);
        self.ui.stencils.files.push((id.to_owned(), PathBuf::from(path), ScopeHandle::capture()));
        let Some(original) = answer.get("copy_of").and_then(Value::as_str) else { return };
        // The list the window holds is of before the copy: its order says where the original stands.
        let mut order = self.ui.stencils.list.as_ref().map(|list| super::stack::movable(list)).unwrap_or_default();
        let place = order.iter().position(|known| known == original).unwrap_or(order.len());
        order.insert(place, id.to_owned());
        if answer.get("closed").and_then(Value::as_str) == Some(original) {
            order.retain(|known| known != original);
            self.ui.stencils.files.retain(|(known, ..)| known != original);
        }
        self.ui.stencils.order = order;
        self.ui.stencils.current = Some(id.to_owned());
        self.ui.stencils.forget_opened();
        let _ = self.stencil_list();
    }

    /// `stencil.close` succeeded: what was kept of the stencil goes, and the Shapes window shows the first stencil if it was showing this one.
    pub(crate) fn noted_stencil_close(&mut self, params: &Value) {
        let Some(id) = params.get("id").and_then(Value::as_str) else { return };
        let file = self.ui.stencils.files.iter().find(|(known, ..)| known == id).map(|(_, path, _)| path.clone());
        // A stencil closed while it was on its way is not opened when its file comes.
        self.forget_waiting_open(id);
        self.ui.stencils.files.retain(|(known, ..)| known != id);
        // A stencil that no open drawing has open no longer needs what the host kept of its file.
        if let Some(path) = file.filter(|path| !self.stencil_file_is_used(path)) {
            self.release_file(&path);
        }
        self.ui.stencils.order.retain(|known| known != id);
        if self.ui.stencils.current.as_deref() == Some(id) {
            self.ui.stencils.current = None;
        }
        self.ui.stencils.forget_opened();
        let _ = self.stencil_list();
    }

    /// `stencil.close` of the stencil opened with this id; the Shapes window shows the first stencil if it was showing this one.
    pub(crate) fn close_stencil(&mut self, id: &str) -> Result<()> {
        // The Document Stencil is no stencil the engine holds open: closing its row hides it.
        if id == DOCUMENT_STENCIL {
            return self.show_document_stencil(false);
        }
        self.execute("stencil.close", &json!({ "id": id })).map(|_| ())
    }

    /// The stencil files the window has open, in the order opened, for the session a drawing is read into. **One that is open for editing** stays with its drawing: with `beside`, when that drawing
    /// stays open, the new one opens the stencil's file read-only, as it is on the disk. Without, the new session takes the stencil over as it is, with its changes
    /// (`Session::carry_editable_stencils`), and it is not among them.
    pub(crate) fn stencil_paths(&self, beside: bool) -> Vec<OpenFile> {
        let file = |(id, path, scope): &(String, PathBuf, ScopeHandle)| {
            let edited = self.is_editable_stencil(id);
            let held = if edited { None } else { self.session.stencils().get(id).cloned() };
            (beside || !edited).then(|| OpenFile { path: path.clone(), scope: scope.clone(), held })
        };
        self.ui.stencils.files.iter().filter_map(file).collect()
    }

    fn is_editable_stencil(&self, id: &str) -> bool {
        self.session.editable_stencils().any(|stencil| stencil.id == id)
    }

    /// A session read from a file replaced the old one, and opened the stencils again: the ids they have now are found by their files, and every id the window keeps of them
    /// follows (`StencilState::renumber`).
    pub(crate) fn stencils_after_open(&mut self) {
        let before = std::mem::take(&mut self.ui.stencils.files);
        // The id each stencil file had, and the one it has now: `None` where it did not open again.
        let mut ids = HashMap::new();
        for (old, path, scope) in before {
            // The engine knows a stencil by the file its name leads to, links followed, and the window keeps the name it was given: the two differ through a
            // link, and on macOS every temporary folder is under one (`/var` is `/private/var`), so the name alone does not find the stencil. A file that
            // is gone leads nowhere, and its stencil does not open again.
            // (A file in the engine's memory, the browser's, has one name and is no link: it is its own file, `memfs`.)
            let file = if diacraft_engine::memfs::active() { Some(path.clone()) } else { std::fs::canonicalize(&path).ok() };
            // One that is open for editing came over with its id.
            let found = if self.is_editable_stencil(&old) {
                Some(old.clone())
            } else {
                file.and_then(|file| self.session.stencils().of_file(&file).map(|s| s.id().to_owned()))
            };
            if let Some(id) = &found {
                self.ui.stencils.files.push((id.clone(), path, scope));
            }
            ids.insert(old, found);
        }
        self.ui.stencils.renumber(&ids);
        // A stencil whose file did not open again is not shown.
        let listed: Vec<String> = self.session.stencils().iter().map(|s| s.id().to_owned()).collect();
        if self.ui.stencils.current.as_ref().is_some_and(|id| id.starts_with("file-") && !listed.contains(id)) {
            self.ui.stencils.current = None;
        }
        self.ui.stencils.forget_opened();
        let _ = self.stencil_list();
    }

    /// The `shapes.openStencil` command: the chooser (shown by the next frame) without a `path`, the file at `path` with one.
    pub(crate) fn command_open_stencil(&mut self, path: Option<&str>) -> Result<Value> {
        if let Some(path) = path {
            return self.open_stencil_file(Path::new(path));
        }
        if self.in_control_request {
            return Err(EngineError::Disabled {
                cmd: "shapes.openStencil".to_owned(),
                reason: "a program's call opens no file dialog: give a `path`".to_owned(),
            });
        }
        if !self.can_pick_stencil() {
            let why = match self.file_dialog_busy() {
                _ if self.ui.stencils.picker.is_none() && !self.has_file_host() => "there is no file dialog in this build: give a `path`".to_owned(),
                Some(words) => words,
                None => "a stencil file is being chosen".to_owned(),
            };
            return Err(EngineError::Disabled { cmd: "shapes.openStencil".to_owned(), reason: why });
        }
        self.ui.stencils.want_dialog = true;
        Ok(json!({"dialog": true}))
    }
}

/// What of a session's stencils makes the window read `stencil.list` again, besides which are open: how often one was made again in place, and each one that is open for editing, with
/// whether it has unsaved changes (its title is marked then).
pub(crate) fn list_key(session: &Session) -> impl Iterator<Item = String> + '_ {
    let editing = session.editable_stencils().map(|stencil| [stencil.id, if stencil.unsaved { "*" } else { "+" }].concat());
    std::iter::once(session.stencils().changes().to_string()).chain(editing)
}

/// Opens, in a session that was just made, the stencils the window had open: **each as the window's session holds it where its file looks as it did when it was read** (`Session::reopen_stencil_file`: the
/// model is shared and nothing is parsed), and by the path it was opened from where the file changed. A file that cannot be opened now (it is
/// gone, it changed into something that is not a stencil, or it does not fit the memory a read may use beside the drawing just read) is left out, and the list shows what is
/// open. **What is left out is said**, so that no stencil drops out unseen: one note for each, in words and by the file's name, for the window's
/// message and the answer of the open.
///
/// **Each is opened again in the scope it was first opened in** (`ScopeHandle::run_replay`): a stencil a request opened is judged again under that request's roots, so that a link
/// put in its place since is refused (and said), and one the person opened is the person's, so that a request that has a drawing read does not take it away.
pub(crate) fn reopen(session: &mut Session, files: &[OpenFile]) -> Vec<String> {
    let mut notes = Vec::new();
    for OpenFile { path, scope, held } in files {
        let name = crate::files::file_open::name_of(path);
        let Some(text) = path.to_str() else {
            let words = diacraft_engine::said!("{name} was not opened again in the new drawing: its name is not text DiaCraft can use.");
            notes.push(filled(words, &[("name", &name)]));
            continue;
        };
        // **A file is parsed once for as long as the window holds it**: where it still looks as it did, the new session takes the model the window's session holds, and a file that
        // changed is read again. A stencil the window's session does not hold (it was closed meanwhile) is opened by its path.
        let opened = scope.clone().run_replay(|| match held {
            Some(held) => session.reopen_stencil_file(text, held),
            None => session.execute("stencil.open", &json!({ "path": text })),
        });
        if let Err(e) = opened {
            notes.push(not_opened_again(&name, &e));
        }
    }
    notes
}

/// The words for a stencil that did not open again: why, by the kind of trouble, and that it is not in the new drawing's stencils.
fn not_opened_again(name: &str, error: &EngineError) -> String {
    match error {
        EngineError::CannotOpen { problem, msg, refusal, .. } => {
            let why = crate::files::file_open::refusal_words(name, *problem, msg, *refusal);
            filled(diacraft_engine::said!("{why} It was not opened again in the new drawing."), &[("why", &why)])
        }
        other => {
            let words = diacraft_engine::said!("The stencil {name} was not opened again in the new drawing: {why}");
            filled(words, &[("name", name), ("why", &english_reason(other))])
        }
    }
}

/// One message for the notes of [`reopen`]: the first few, and how many more.
pub(crate) fn notes_message(notes: &[String]) -> String {
    let mut text = notes.iter().take(MOST_NAMED).cloned().collect::<Vec<_>>().join(" ");
    if let Some(more) = notes.len().checked_sub(MOST_NAMED).filter(|more| *more > 0) {
        let more = u64::try_from(more).unwrap_or(u64::MAX);
        text.push(' ');
        text.push_str(&tn!(more, "{n} more stencil was not opened again.", "{n} more stencils were not opened again."));
    }
    text
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/stencil_files/tests.rs"]
mod tests;
