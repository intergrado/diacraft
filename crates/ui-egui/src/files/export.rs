//! Exporting from the window: a page or the shapes selected as a picture, a page as a Mermaid flowchart, the drawing as a draw.io diagram, or its pages as one web page or
//! one presentation, with Export in the File view and in the View tab's Export group.
//!
//! The person chooses a file with the app's native Save dialog (`ExportPicker`, filtered to `EXPORT_EXTENSIONS`), on a thread of its own as
//! Open's and Save's are, and the window runs the engine's `file.export` (`docs/commands/file.md`); a web page is asked about first on the
//! Save as Web Page card (`web_export.rs`), a BPMN process model on its own card (`bpmn_export.rs`), a picture made of pixels on the output options card
//! (`picture_options.rs`), and what a diagram or a model could not keep is shown in the save note's card (`save_note.rs`). **The export
//! is made off the UI thread**, since it scans the machine's fonts and draws the whole page, which can take seconds: in a session of its own
//! that holds a copy of the document (cheap, as pages are shared), so the drawing in the window is never touched, locked or waited for. A shape
//! report written as CSV is made in the same way (`dialogs/reports_run.rs`), and **one export at a time** is under way, a picture or a report.
//! Failures are told in words for a person, with no command id, class or path (`export_failure_text`). The browser has no dialog: the page's
//! host (or the window's card) names the file, and the export runs on the page's thread a frame after the work notice (`file_host.rs`).

mod job_start;
pub(crate) mod publish;
mod words;

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

use diacraft_engine::file::WriteGate;
use diacraft_engine::file_access::{Access, ScopeHandle, allow};
use diacraft_engine::{EngineError, Session, said, shown};
use diacraft_i18n::{reason, tl};
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::canvas::preview_worker::PreviewHold;
use crate::dialogs::reports_run::ReportRun;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::file_dialog::FileDialog;
use crate::files::picture_options::{PictureType, picture_type};
use crate::files::save_kinds::{BPMN_EXTENSION, SaveKind, SaveRequest, is_drawio, stem_of};
use crate::window::fonts::face_waits::ExportAsked;
pub(crate) use words::{export_failure_text, own_file_text, skipped_text};
use words::{exported_head, exported_text, name_of, not_exported, other_extension_text};

/// The kinds of file the engine writes an export as, by extension: the pictures (`.jpeg`, `.jpe`, `.jfif`, `.tiff` and `.dib` the other names of theirs), a web page of the
/// drawing (`.htm` is its other name), a presentation of its pages, a diagram of the drawing and a BPMN process model of its pages, then a page as a Mermaid flowchart
/// (`.mermaid` is its other name). The Save dialog's filters and the window's check of a chosen name are these (a diagram called `.dio` is taken too).
pub(crate) const EXPORT_EXTENSIONS: [&str; 25] = [
    "png",
    "svg",
    "svgz",
    "jpg",
    "jpeg",
    "jpe",
    "jfif",
    "gif",
    "tif",
    "tiff",
    "bmp",
    "dib",
    "emf",
    "emz",
    "wmf",
    "wmz",
    "pdf",
    "html",
    "htm",
    "pptx",
    "drawio",
    BPMN_EXTENSION,
    "excalidraw",
    "mmd",
    "mermaid",
];

/// The name of the work of an export on the page's thread, and of its thread on the desktop.
const EXPORT_WORK: &str = "diacraft-export";

/// The extension a name chosen without one gets: a picture of the page the people can open anywhere.
pub(crate) const DEFAULT_EXTENSION: &str = "png";

/// Why an export cannot begin while one is being written, as the end of "<name> was not exported: ".
pub(crate) const UNDER_WAY: &str = said!("another export is still under way");

/// An export under way: the file's name for the words that tell its end, the path it writes (a host hands that file over when it is done, `file_host.rs`), the answer to come and what
/// follows it.
struct ExportJob {
    name: String,
    path: PathBuf,
    /// The parameters the command was given, and the roots it was given them under: a refused export is run again with both.
    params: Value,
    scope: ScopeHandle,
    rx: Receiver<Result<Value, EngineError>>,
    then: Then,
    /// The write of the job goes through it, so that a close can end the job before it writes (`save/close_wait.rs`).
    gate: Arc<WriteGate>,
}

/// What an export under way is of, and what the window does when it has ended.
pub(crate) enum Then {
    /// `file.export`. `open` shows the file in the browser once it is written (a web page, with the card's tick on and the app able to), and `note` is a sentence that ends what the window
    /// says of the file.
    Drawing { open: bool, note: Option<&'static str> },
    /// `report.export`, asked by the Run Report step (`dialogs/reports_run/report_run.rs`).
    Report(ReportRun),
    /// `process.document`, asked by the Process Document card (`features/process_document.rs`): `open` shows the file once it is written and `note` ends what the window says of it.
    ProcessDocument { open: bool, note: Option<&'static str> },
}

/// What the window keeps of exporting.
#[derive(Default)]
pub(crate) struct Exporting {
    picker: Option<ExportPicker>,
    /// The Save dialog of the Run Report step, filtered to CSV (`reports_run.rs`).
    pub(crate) csv_picker: Option<ExportPicker>,
    /// The Save dialog, running on its thread.
    pick: Option<Chooser>,
    /// The export, running on its thread: the file's name, and the answer to come.
    job: Option<ExportJob>,
    /// What a web page adds: its card, what it keeps for the session and the opener of the browser (`web_export.rs`).
    pub(crate) web: crate::files::web_export::WebExport,
    /// What opening an exported picture adds: the opener, the setting of a window with no settings and the answer to come (`open_exported.rs`).
    pub(crate) opened: crate::files::open_exported::OpenExported,
    /// What a BPMN process model adds: its card and what it keeps for the session (`bpmn_export.rs`).
    pub(crate) bpmn: crate::files::bpmn_export::BpmnExport,
    /// What a picture adds: the shapes selected, the output options card and what it keeps for the session (`picture_options.rs`).
    pub(crate) picture: crate::files::picture_options::PictureExport,
    /// What publishing adds: the Publish as PDF card, what it keeps and the opener of the file (`publish.rs`).
    pub(crate) publish: publish::Publishing,
    /// What a process document adds: its card, what it keeps for the session and what the name asked for is written with (`features/process_document.rs`).
    pub(crate) process: crate::features::process_document::ProcessDocument,
    /// A test's gate in front of the export's thread (`seams.rs`).
    hold: Option<Arc<PreviewHold>>,
}

/// What the name the person chose ends in.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// One of [`EXPORT_EXTENSIONS`], or `.dio`, in any case.
    Kind,
    /// No extension: the window adds the default.
    None,
    /// Another extension, which the engine would refuse.
    Other(String),
}

/// What chooses the file to export to: the desktop app's native Save dialog, with the kinds as its filters. It is given the name to
/// suggest (the drawing's, with `.png`), blocks until the person chooses or cancels, and answers the path or `None`.
pub type ExportPicker = Arc<dyn Fn(String) -> Option<PathBuf> + Send + Sync>;

impl DiacraftApp {
    /// Gives the window a native Save dialog for Export. Without one (and without a host for files, `file_host.rs`), Export stays disabled.
    pub fn with_export_picker(mut self, picker: ExportPicker) -> DiacraftApp {
        self.exporting.picker = Some(picker);
        self
    }

    /// Gives the window a native Save dialog for the Run Report step's Browse: it is given the name to suggest (the report's, with `.csv`) and answers the file chosen.
    /// Without one, and without a host for files, the step has no Browse and its box takes the whole path.
    pub fn with_csv_picker(mut self, picker: ExportPicker) -> DiacraftApp {
        self.exporting.csv_picker = Some(picker);
        self
    }

    /// Whether the window has a dialog to name the picture with now: the app gave one, and neither it nor an export is under way. (A program
    /// that runs `file.export` with a path needs none.)
    pub(crate) fn export_dialog_available(&self) -> bool {
        (self.exporting.picker.is_some() || self.has_file_host())
            && !self.export_dialog_open()
            && !self.name_card_for(crate::host::file_host::Purpose::Export)
            && !self.picture_card_open()
            && !self.publish_card_open()
            && !self.exporting_now()
            && !self.export_waits()
            && self.file_dialog().is_none()
    }

    /// Whether Export can be used now: a drawing is open (the engine's check, `command_enabled`) and the window has a dialog for it.
    pub fn can_export(&self) -> bool {
        self.command_enabled("file.export").is_ok()
    }

    /// Whether the Export dialog is on the screen (its thread has not answered yet).
    pub fn export_dialog_open(&self) -> bool {
        self.exporting.pick.is_some()
    }

    /// Whether a picture is being made and written.
    pub fn exporting_now(&self) -> bool {
        self.exporting.job.is_some()
    }

    /// Export: asks for a file with the dialog, then writes the page on view there.
    pub fn export_dialog(&mut self, ctx: &Context) {
        // The picture is of the drawing with the label being typed in it.
        self.commit_pending_text();
        if !self.can_export() {
            return;
        }
        // Who asks says whether the picture may be opened when it is written.
        self.note_export_asked();
        // The name asked for next is an export's, not that of a report whose dialog was closed.
        self.exporting.process.forget_the_name();
        self.take_picture_selection();
        let suggestion = self.suggested_picture_name();
        let kinds = if self.has_file_host() { self.export_kinds() } else { Vec::new() };
        self.ask_export_name(ctx, suggestion, kinds);
    }

    /// Asks for the name of a file to export to, starting with `suggestion`: with the app's dialog, or with a host for files with the host's box or the window's card, which offers
    /// `kinds`. The answer comes to [`DiacraftApp::take_export_answer`].
    ///
    /// On the desktop only a process document names `kinds` (`features/process_document.rs`): a drawing is exported as PDF and HTML too, so an ending alone cannot tell which is asked.
    /// The dialog that is told them asks then, when the app gave one.
    pub(crate) fn ask_export_name(&mut self, ctx: &Context, suggestion: String, kinds: Vec<SaveKind>) {
        // With a host (the browser) the page names the file, or the window's own card does (`file_host.rs`).
        if self.has_file_host() {
            if self.export_dialog_available() {
                let request = SaveRequest { name: suggestion, kinds, directory: None };
                self.exporting.pick = self.ask_for_name(ctx, crate::host::file_host::Purpose::Export, request);
            }
            return;
        }
        if let Some(picker) = self.exporting.process.picker.clone().filter(|_| !kinds.is_empty()) {
            let request = SaveRequest { name: suggestion, kinds, directory: None };
            self.start_export_chooser(ctx, move || picker(request));
            return;
        }
        let Some(picker) = self.exporting.picker.clone() else { return };
        self.start_export_chooser(ctx, move || picker(suggestion));
    }

    /// Shows the Save dialog of an export on a thread of its own.
    fn start_export_chooser(&mut self, ctx: &Context, pick: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        match self.start_chooser(ctx, FileDialog::Export, "diacraft-export-dialog", pick) {
            Ok(chooser) => self.exporting.pick = Some(chooser),
            Err(words) => self.set_notice(&words),
        }
    }

    /// The name the dialog starts with: the drawing's name without its type (`flow` of `flow.drawio.svg`), and `.png`.
    fn suggested_picture_name(&self) -> String {
        let name = self.file_title();
        format!("{}.{DEFAULT_EXTENSION}", stem_of(&name))
    }

    /// Takes the dialog's answer and the export's when they come, and goes on with a close that waited for the export. Runs before every frame.
    pub(crate) fn advance_export(&mut self, ctx: &Context) {
        self.advance_web_page_opening(ctx);
        self.advance_file_opening(ctx);
        self.advance_printer_density(ctx);
        self.take_export_answer(ctx);
        self.advance_export_job(ctx);
        self.advance_close_wait(ctx);
    }

    /// Takes the Export dialog's answer when it has come, and starts what it asks for.
    pub(crate) fn take_export_answer(&mut self, ctx: &Context) {
        match chooser::answered(&mut self.exporting.pick, ctx) {
            Some(Answer::Chosen(path)) => self.export_to(ctx, path),
            Some(Answer::Failed) => {
                self.exporting.process.forget_the_name();
                self.set_notice(chooser_closed());
            }
            Some(Answer::Nothing) => self.exporting.process.forget_the_name(),
            None => {}
        }
    }

    fn advance_export_job(&mut self, ctx: &Context) {
        let Some(job) = &self.exporting.job else { return };
        let outcome = match job.rx.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => {
                Err(EngineError::Internal { cmd: "file.export".to_owned(), msg: "the export stopped without an answer".to_owned() })
            }
        };
        let Some(ExportJob { name, path, params, scope, then, .. }) = self.exporting.job.take() else { return };
        // Before the job's end is told: a close that waited is off, so that the step a failed report opens again is not behind its question.
        if let Some(words) = words_of_nothing_written(&name, &then, &outcome) {
            self.call_off_close(words);
        }
        let Some(outcome) = self.unless_asked_to_replace(ctx, outcome, &path, (params, scope)) else {
            self.release_file(&path);
            return;
        };
        match then {
            Then::Drawing { open, note } => self.finish_drawing_export(ctx, &name, &path, open, note, outcome),
            Then::Report(run) => self.finish_report_export(ctx, &name, run, outcome),
            Then::ProcessDocument { open, note } => self.finish_process_document(ctx, &name, &path, open, note, outcome),
        }
    }

    /// The name of the file being written, while one is.
    pub(crate) fn exporting_name(&self) -> Option<&str> {
        self.exporting.job.as_ref().map(|job| job.name.as_str())
    }

    /// Ends the export under way before it writes, and with it the hand-over of what it wrote. → whether it is ended: a write that has begun is not cut off, so it ends by itself.
    pub(crate) fn drop_export(&mut self) -> bool {
        if self.exporting.job.as_ref().is_some_and(|job| !job.gate.shut()) {
            return false;
        }
        // Work that the page's thread has not begun (the browser's) is never begun.
        self.cancel_background(EXPORT_WORK);
        if let Some(job) = self.exporting.job.take() {
            self.release_file(&job.path);
        }
        self.forget_deliveries();
        true
    }

    /// What the window does when a `file.export` has ended.
    fn finish_drawing_export(
        &mut self,
        ctx: &Context,
        name: &str,
        path: &Path,
        open: bool,
        note: Option<&'static str>,
        outcome: Result<Value, EngineError>,
    ) {
        match outcome {
            Ok(done) => {
                self.opening.banner = None;
                let mut said = exported_text(name, &done);
                if let Some(note) = note {
                    said = format!("{said} {note}");
                }
                self.set_notice(&said);
                // What a diagram could not keep, in the engine's words. A picture's export leaves the card of a save as it is.
                self.set_export_note(&done, name);
                // In the browser the engine wrote the picture in memory: it is handed to the person now.
                let head = exported_head(name);
                let tail = said.strip_prefix(&head).unwrap_or_default().trim().to_owned();
                self.hand_over(ctx, path, &head, &tail);
                // The card said to show the file, and the app can (the desktop's, after the file is whole on the disk).
                if open {
                    self.show_written_file(ctx, path);
                }
                // A picture is shown by the system's program for its type when the person asked for it and Options says so.
                self.show_exported_picture(ctx, path);
            }
            Err(e) => {
                self.opening.banner = Some(export_failure_text(name, &e));
                self.release_file(path);
            }
        }
    }

    /// Shows the file that an export has just written to the person who asked: a PDF with the opener of published files, a web page with the browser's. Without that opener nothing happens,
    /// nor with a file of another type: a name can be typed with another ending than the type chosen, and the browser's opener refuses what is no web page.
    pub(crate) fn show_written_file(&mut self, ctx: &Context, path: &Path) {
        if publish::is_pdf(path) {
            if let Some(opener) = self.exporting.publish.opener.clone() {
                self.open_written_file(ctx, opener, path);
            }
        } else if crate::files::web_export::is_web_page(path) {
            self.open_written_page(ctx, path);
        }
    }

    /// Starts writing the page on view to `path`, on a thread. **A name with no file type gets `.png` here**: the dialog gives a name the extension of the kind chosen, so this is the
    /// fallback for one that did not. It comes after the dialog's own check of the name it was given, so when that file is there the person is asked before it is replaced.
    pub(crate) fn export_to(&mut self, ctx: &Context, path: PathBuf) {
        // The name a process document was asked for is written by its own command.
        if self.exporting.process.waits_for_a_name() {
            self.write_process_document(ctx, path);
            return;
        }
        let Some(text) = path.to_str() else {
            self.opening.banner = Some(tl!("That file name is not text DiaCraft can use, so nothing was exported.").to_owned());
            return;
        };
        // A name with no extension gets the default; one with an extension the engine does not write is told so, in words.
        let (text, typed) = match chosen_extension(&path) {
            Chosen::Kind => (text.to_owned(), false),
            Chosen::None => (format!("{text}.{DEFAULT_EXTENSION}"), true),
            Chosen::Other(extension) => {
                self.opening.banner = Some(other_extension_text(&name_of(&path), &extension));
                return;
            }
        };
        let name = name_of(Path::new(&text));
        // The export runs on a copy of the drawing in a session that has no file, so the engine cannot know which file is the drawing's own:
        // the window does, and never writes over it (the engine's rule: "an export never writes the drawing's own file").
        if is_own_file(Path::new(&text), self.session().drawing_path()) {
            self.opening.banner = Some(own_file_text(&name));
            return;
        }
        // A web page is asked about first: which pages, the title, the shape data, the text and whether to open it (`web_export.rs`).
        if crate::files::web_export::is_web_page(Path::new(&text)) {
            self.open_web_page_card(ctx, PathBuf::from(text));
            return;
        }
        // And a process model: which pages, the shape data and the simulation (`bpmn_export.rs`).
        if crate::files::bpmn_export::is_model(Path::new(&text)) {
            self.open_bpmn_card(ctx, PathBuf::from(text));
            return;
        }
        // And a PDF: its size, pages and options (`publish.rs`).
        if publish::is_pdf(Path::new(&text)) {
            self.open_publish_card(ctx, PathBuf::from(text));
            return;
        }
        if typed && matches!(crate::dialogs::ask::is_there(&text), Ok(true)) {
            self.saving.replacing = Some(crate::dialogs::ask::Replacing::Export(PathBuf::from(text)));
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
            return;
        }
        self.export_text_to(ctx, &text);
    }

    /// Writes the page on view to `text`, whose file type is settled and which is not the drawing's own file, on a thread.
    pub(crate) fn export_text_to(&mut self, ctx: &Context, text: &str) {
        // The person said to replace the file a process document was named for.
        if self.exporting.process.waits_for_a_name() {
            self.run_process_document(ctx, text);
            return;
        }
        let target = Path::new(text);
        let name = name_of(target);
        // The copy of the drawing that writes the file does not know that it is a stencil: the drawing on view is asked here.
        if let Some(why) = stencil_refusal(target).filter(|_| self.session().is_stencil()) {
            self.opening.banner = Some(not_exported(&name, why));
            self.release_file(target);
            ctx.request_repaint();
            return;
        }
        // The picture is of the drawing with the label being typed in it.
        self.commit_pending_text();
        let Some(mut params) = export_params(text, self.current_page()) else { return };
        if let Some(of) = picture_type(text) {
            self.add_picture_scope(&mut params, of);
            // A picture made of pixels is asked about first: its format, color, resolution and size (`picture_options.rs`).
            if let PictureType::Raster(format) = of {
                self.open_picture_card(ctx, text, format, params);
                return;
            }
        }
        self.export_run(ctx, text, params, false);
    }

    /// Runs `file.export` with `params` to `text` on a thread, and shows the file in the browser afterwards when `open`.
    pub(crate) fn export_run(&mut self, ctx: &Context, text: &str, params: Value, open: bool) {
        // OK of an output options card comes here.
        self.note_export_pressed();
        let name = name_of(Path::new(text));
        if let Err(why) = self.start_export_job(ctx, "file.export", params, text, Then::Drawing { open, note: None }) {
            self.opening.banner = Some(not_exported(&name, why));
        }
    }

    /// Ends what the window will say of the export under way with `words`, when it is done.
    pub(crate) fn end_export_notice_with(&mut self, words: &'static str) {
        if let Some(ExportJob { then: Then::Drawing { note, .. }, .. }) = &mut self.exporting.job {
            *note = Some(words);
        }
        if let Some(ExportAsked { then: Then::Drawing { note, .. }, .. }) = self.ui.handwriting.waits.export_mut() {
            *note = Some(words);
        }
    }
}

/// Why a stencil is not exported to `target`, or `None` for a type it is exported as.
fn stencil_refusal(target: &Path) -> Option<&'static str> {
    if diacraft_engine::file::ExcalidrawExport::of_path(target).is_some() {
        return Some(said!("a stencil is not saved as an Excalidraw scene"));
    }
    let extension = target.extension().and_then(|e| e.to_str())?;
    crate::files::kinds::MERMAID_EXTENSIONS
        .iter()
        .any(|k| k.eq_ignore_ascii_case(extension))
        .then_some(said!("a stencil is not exported as a Mermaid flowchart"))
}

/// What a person is told when a job ended with no file: an export that failed, or a report that matched nothing. `None` when the file was written.
fn words_of_nothing_written(name: &str, then: &Then, outcome: &Result<Value, EngineError>) -> Option<String> {
    match outcome {
        Err(e) => Some(export_failure_text(name, e)),
        Ok(done) if matches!(then, Then::Report(_)) && done["rows"].as_u64() == Some(0) => {
            let said = done["message"].as_str().map(reason);
            Some(said.map_or_else(|| tl!("Nothing matches the report, so no file was written.").to_owned(), Cow::into_owned))
        }
        Ok(_) => None,
    }
}

/// The parameters of the export to `text`. **A diagram and a presentation hold every page, so they are given none**; a picture is of the page on view, and with no page there is nothing to export.
fn export_params(text: &str, page: Option<u32>) -> Option<Value> {
    if Path::new(text).extension().and_then(|e| e.to_str()).is_some_and(|ext| is_drawio(ext) || ext.eq_ignore_ascii_case("pptx")) {
        return Some(json!({ "path": text }));
    }
    page.map(|page| json!({ "path": text, "page": page }))
}

/// Runs `command` with `params` on a copy of the drawing, in a session of its own: the engine's command, and nothing else, does it.
/// The session has no file of its own, so a link named like a picture that leads to the drawing's file is refused as any link is.
pub(crate) fn run_in_working_copy(document: diacraft_engine::doc::Document, command: &str, params: &Value) -> Result<Value, EngineError> {
    // A copy that nobody saves: it is not held to what a save of the drawing writes.
    let mut session = Session::working_copy();
    session.execute("file.new", &json!({}))?;
    session.edit("Copy of the drawing", |doc| {
        *doc = document;
        Ok(())
    })?;
    session.execute(command, params)
}

/// Whether writing to `target` would replace the drawing that is open: it is the file the drawing came from or was last saved to, by its path
/// or by where the paths lead (a link, a `..`, another spelling). The engine's own rule, which a session with no file cannot apply. **A program's
/// path outside the folders granted is not followed** to find that out: the write that comes after refuses it.
pub(crate) fn is_own_file(target: &Path, own: Option<&Path>) -> bool {
    let Some(own) = own else { return false };
    if target == own {
        return true;
    }
    let Ok(real) = allow(target, Access::Write) else { return false };
    matches!((std::fs::canonicalize(real), std::fs::canonicalize(own)), (Ok(a), Ok(b)) if a == b)
}

pub(crate) fn chosen_extension(path: &Path) -> Chosen {
    let Some(extension) = path.extension() else { return Chosen::None };
    let extension = extension.to_string_lossy();
    let known = EXPORT_EXTENSIONS.iter().any(|k| k.eq_ignore_ascii_case(&extension)) || is_drawio(&extension);
    if known { Chosen::Kind } else { Chosen::Other(shown(&extension, 16)) }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/export/seams.rs"]
mod seams;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/export/tests.rs"]
mod tests;
