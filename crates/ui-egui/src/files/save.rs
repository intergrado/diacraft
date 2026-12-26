//! Saving from the window: Save and Save As, the unsaved-changes mark in the title, and asking before a close throws changes away.
//!
//! The commands are the engine's `file.save` and `file.save_as` (`docs/commands/file.md`). A drawing with no file yet is given one by the
//! native Save dialog (`SavePicker`), which offers the kinds of `save_kinds.rs`; a drawing made of a draw.io diagram is saved as
//! say. The window asks first when a close would throw unsaved changes away (Save, Don't Save or Cancel); a close a program asks for with
//! `app.quit` is not asked about. A person's New and Open come in a tab of their own (`state/drawings/open.rs`) and ask nothing. A label being typed is sent first
//! (`DiacraftApp::commit_pending_text`), so the question is about the drawing as the person sees it. The other questions of a save (a file that is there, one changed on the disk, macros the type
//! cannot hold) are `crates/ui-egui/src/dialogs/ask.rs`'s, and what a save carries is told by `save_note.rs`.

mod beside;
mod choose;
pub(crate) mod close;
mod close_wait;
mod diagram_origin;
pub(crate) mod job;
mod prompt;
pub(crate) mod replace_model;
mod then;
mod told;
pub(crate) mod unconfirmed;

pub(crate) use diagram_origin::DiagramOrigin;
pub(crate) use then::Then;
pub(crate) use told::save_failure_text;
use told::{banner_of, save_notes};

use std::path::{Path, PathBuf};

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{EngineError, said};
use diacraft_i18n::{filled, reason, tl};
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::dialogs::ask::{Replacing, SaveAgain, SaveWithout, is_there};
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::file_open::{OpenKind, Origin};
use crate::files::save_kinds::{
    DRAWIO_EXTENSION, DRAWIO_PNG, DRAWIO_SVG, EXCALIDRAW_EXTENSION, SavePicker, SaveRequest, extension_of, is_diagram_image, is_drawio, kind_of,
    macro_twin, names_kind, save_kinds, stem_of,
};
use crate::host::file_host::Purpose;
use crate::window::sentence::sentence;

/// The extension a name chosen without one gets, when the drawing has no file of a type to take it from: a new drawing is a `.diacraft` drawing, DiaCraft's own format and its
/// default from 0.2. A drawing that was opened from a file, or saved to one, is saved as the type it has ([`DiacraftApp::own_extension`]).
pub const DEFAULT_EXTENSION: &str = "diacraft";
/// The extension a stencil that has no file of a type is saved with: DiaCraft's own stencil.
const STENCIL_EXTENSION: &str = "diacraft-stencil";

/// The most characters of an engine refusal the window shows: every refusal for size fits, while a long message is still cut.
const WORDS_SHOWN: usize = 1_000;

/// The window's part of saving.
#[derive(Default)]
pub(crate) struct Saving {
    picker: Option<SavePicker>,
    /// The Save dialog, running on its thread, and what to do after the save that follows it.
    pick: Option<Chooser>,
    /// The name the Save dialog was asked with.
    suggested: String,
    /// The close whose question about unsaved changes is on the screen.
    pub(crate) asking: Option<Then>,
    /// The close that goes on when the save that is under way has worked, and the automation roots it was asked for under: it goes on in a later frame, and under them.
    pub(crate) after: Option<Then>,
    after_scope: ScopeHandle,
    /// The engine serialized the current drawing, but the browser failed to hand it over.
    delivery_failed: bool,
    /// The question about a file that is there, when a name the window gave a file type to names one.
    pub(crate) replacing: Option<Replacing>,
    /// The automation roots in force when each card was raised (`diacraft_engine::file_access`), **one for each card**, so that a card raised later (the person's, with no roots) cannot
    /// loosen the roots a request's card is waiting under: a card a request raised is answered under the request's roots, whoever answers it, and one the person raised and the
    /// control channel answers is answered under the roots of the frame that answers it. Taken again when that card is raised again.
    pub(crate) asking_scope: ScopeHandle,
    pub(crate) replacing_scope: ScopeHandle,
    pub(crate) changed_scope: ScopeHandle,
    pub(crate) macros_scope: ScopeHandle,
    /// The question about a file that changed on the disk, and the save to run again if the answer is to overwrite it.
    pub(crate) changed: Option<SaveAgain>,
    /// The question about a macro project the type chosen cannot hold, and the save to run again if the answer is to leave the macros out.
    pub(crate) macros: Option<SaveWithout>,
    /// The question before a BPMN file that holds more is replaced, and the automation roots it was raised under.
    pub(crate) model: Option<replace_model::ReplaceModel>,
    pub(crate) model_scope: ScopeHandle,
    /// The window may close: the person said so, or a program did.
    pub(crate) may_close: bool,
    /// The save note of an `.odg` has been shown in this session: it is shown once.
    pub(crate) note_shown: bool,
    /// The save note of the last save, on the screen until it is dismissed, the next save replaces it, or another drawing takes it away.
    pub(crate) note: Option<crate::files::save_note::SaveNote>,
    /// How many saves have made a note in this session: each note has a number of its own.
    pub(crate) notes_made: u64,
    /// The diagram the drawing was made from, until another drawing is shown.
    pub(crate) diagram: Option<DiagramOrigin>,
    /// What a close that asks about stencils keeps.
    pub(crate) closing: close::Closing,
    /// The saves under way.
    saves: job::Saves,
    /// The folders said not to confirm a save, so that each is said once.
    told: unconfirmed::Told,
}

impl DiacraftApp {
    /// Gives the window a native Save dialog. Without one, a drawing with no file yet cannot be saved from the window.
    pub fn with_save_picker(mut self, picker: SavePicker) -> DiacraftApp {
        self.saving.picker = Some(picker);
        self
    }

    /// Whether the engine has unsaved changes or the browser has not handed over the latest save.
    pub fn is_dirty(&self) -> bool {
        self.session.is_dirty() || self.save_is_not_handed_over()
    }

    /// Whether the question about unsaved changes is on the screen.
    pub fn prompt_open(&self) -> bool {
        self.saving.asking.is_some()
    }

    /// Whether the Save dialog is open.
    pub fn save_dialog_open(&self) -> bool {
        self.saving.pick.is_some()
    }

    /// Whether Save can be used now: a drawing is open and the engine has the commands.
    pub fn can_save(&self) -> bool {
        // A drawing with a file is saved in place with no dialog; one with none needs the Save dialog, which waits for any other file dialog (`file_dialog.rs`).
        self.command_enabled("file.save").is_ok()
            && !self.save_dialog_open()
            && !self.save_delivery_pending()
            && (self.session.path().is_some() || self.file_dialog().is_none())
    }

    /// Whether Save As can be used now: as [`DiacraftApp::can_save`], and the app has a dialog to ask for the name.
    pub fn can_save_as(&self) -> bool {
        self.command_enabled("file.save_as").is_ok()
            && (self.saving.picker.is_some() || self.has_file_host())
            && !self.save_dialog_open()
            && !self.save_delivery_pending()
            && !self.name_card_for(crate::host::file_host::Purpose::Save)
            && self.file_dialog().is_none()
    }

    /// Save: writes the drawing to its file, or asks for one if it has none (Ctrl+S, the Quick Access Toolbar, the File view).
    pub fn save(&mut self, ctx: &Context) {
        self.commit_pending_text();
        if !self.can_save() {
            return;
        }
        if self.session.path().is_some() {
            self.save_in_place(ctx, false);
        } else {
            self.save_as(ctx);
        }
    }

    /// Save As: asks for a file with the dialog and writes the drawing there (Ctrl+Shift+S).
    pub fn save_as(&mut self, ctx: &Context) {
        self.commit_pending_text();
        // (A drawing that came from a flat `.fodg` is saved as any drawing is: `file.save_as` is usable for it, so nothing here is its own.)
        if self.command_enabled("file.save_as").is_err()
            || self.save_dialog_open()
            || self.save_delivery_pending()
            || self.name_card_for(crate::host::file_host::Purpose::Save)
        {
            return;
        }
        // One file dialog at a time (`file_dialog.rs`).
        if self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        let request = self.save_request();
        self.saving.closing.picking = None;
        self.choose_file_to_save(ctx, request, Purpose::Save);
    }

    /// A file was opened (`file_open.rs`): the diagram it came from, or none for any other file. It comes after `drawing_replaced`, which forgets the last.
    pub(crate) fn set_diagram_origin(&mut self, result: &Value, from: Option<&Path>) {
        self.saving.diagram = DiagramOrigin::of(result, from);
    }

    /// Whether the drawing was made from a diagram and has no file yet: its Save offers the diagram type first.
    fn is_unsaved_diagram(&self) -> bool {
        self.saving.diagram.is_some() && self.session.path().is_none()
    }

    /// Whether `name` is the name of the diagram this drawing came from (in any case: a file system may not tell the cases apart).
    pub(crate) fn names_the_opened_diagram(&self, name: &str) -> bool {
        self.saving.diagram.as_ref().is_some_and(|d| !d.name.is_empty() && d.name.to_lowercase() == name.to_lowercase())
    }

    /// The extension of the type the drawing is saved as: **the type it was read as, or last saved as** (what the package is, which the engine sniffed), and not what the
    /// file is called, which may be anything (an `.odg` called `a.vsdx`, a VSDX file called `v.odg`: the engine refuses to save either as the type its name says). A drawing
    /// with no file of a type (a new one, and one made from a template: the bytes it has are the template's, and are no file) is saved as [`DEFAULT_EXTENSION`], `.diacraft`. A drawing made of
    /// a diagram that has no file yet is saved as a diagram, and a `.dio` file as `.drawio`, the one name the dialog offers.
    fn own_extension(&self) -> &'static str {
        match self.session.source().filter(|f| f.format().is_some()).and_then(|f| f.extension()) {
            Some(extension) if is_drawio(extension) => DRAWIO_EXTENSION,
            Some(extension) => extension,
            None if self.is_unsaved_diagram() => self.saving.diagram.as_ref().map_or(DRAWIO_EXTENSION, |d| d.kind),
            // A stencil that was opened as a new one has no file, and is saved as DiaCraft's own stencil.
            None if self.session.is_stencil() => STENCIL_EXTENSION,
            None => DEFAULT_EXTENSION,
        }
    }

    /// What the Save dialog is asked: [the name it starts with](DiacraftApp::suggested_file_name), and the kinds of file it offers, **the drawing's own first**: the dialog
    /// selects its first kind. Which kinds are offered is the engine's answer (`Session::save_as_allows`, [`save_kinds`]), and their order is the one [`save_kinds`] gives.
    pub(crate) fn save_request(&self) -> SaveRequest {
        let stencil = self.session.is_stencil();
        SaveRequest {
            name: self.suggested_file_name(),
            kinds: save_kinds(self.own_extension(), stencil, |extension| self.session.save_as_allows(extension)),
            // The drawing made of a draw.io diagram has no file: its dialog starts in the folder the diagram came from (`open_note.rs`).
            directory: self.import_folder(),
        }
    }

    /// The name the Save dialog starts with: the drawing's own file name **with the extension of the type it is saved as** (`a.vsdx` of an `.odg` is `a.odg`), or, for a
    /// drawing with no file, its name with `.diacraft` unless it already ends in a type Save As accepts.
    pub(crate) fn suggested_file_name(&self) -> String {
        let name = self.file_title();
        // The title of a drawing made of a diagram is the file's stem, which may hold a dot of its own (`plan.v2`).
        if self.is_unsaved_diagram() {
            return diagram_name(&name, self.own_extension());
        }
        let has_file = self.session.source().is_some_and(|f| f.is_named());
        let own = self.own_extension();
        if has_file && !name.is_empty() {
            return format!("{}.{own}", stem_of(&name));
        }
        // A dot may be part of an imported title, as in `plan.v2.mmd`.
        if extension_of(&name).is_some_and(|ext| self.session.save_as_allows(ext)) { name } else { format!("{name}.{own}") }
    }

    /// `file.save`, with `force` when the person has said to overwrite a file that changed on the disk. A file that changed is asked about.
    pub(crate) fn save_in_place(&mut self, ctx: &Context, force: bool) {
        let params = if force { json!({ "force": true }) } else { json!({}) };
        self.save_for_person(ctx, "file.save", params);
    }

    /// Writes the drawing to the file the Save dialog returned. **A name with no file type gets the drawing's own type here** (`.diacraft` for a new drawing, `.vsdx` for one
    /// opened from a VSDX file, `.odg` for a drawing that came from an `.odg`): the fallback for a dialog that did not set the extension of the kind chosen, such as
    /// the zenity fallback on Linux. **A name that ends in `.svg` or `.png` alone is the diagram inside that picture**: Save As offers no plain picture, so such a name is
    /// `<stem>.drawio.svg` or `<stem>.drawio.png`, for a drawing that is offered that type (a stencil is not, and the engine says what it writes). Both changes come after the
    /// dialog's own check of the name it was given, so when the file of the changed name is there the person is asked before it is replaced.
    pub(crate) fn save_to(&mut self, ctx: &Context, path: PathBuf) {
        let Some(text) = path.to_str() else {
            self.opening.banner = Some(tl!("That file name is not text DiaCraft can use, so the drawing was not saved.").to_owned());
            self.saving.after = None;
            return;
        };
        let picture = picture_kind(text).filter(|kind| self.save_request().kinds.iter().any(|offered| offered.extension == *kind));
        // The name the drawing is written under, and whether it is another than the one the dialog gave.
        let (text, changed) = match picture {
            Some(kind) => (format!("{}.{kind}", stem_of(text)), true),
            None if path.extension().is_none() => (format!("{text}.{}", self.own_extension()), true),
            None => (text.to_owned(), false),
        };
        if changed && matches!(is_there(&text), Ok(true)) {
            self.saving.replacing = Some(if picture.is_some() { Replacing::Picture(text) } else { Replacing::Save(text) });
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
            return;
        }
        self.save_text_to(ctx, &text, false);
    }

    /// `file.save_as` to `text`, with `force` when the person has said to overwrite the drawing's own file that changed on the disk.
    pub(crate) fn save_text_to(&mut self, ctx: &Context, text: &str, force: bool) {
        self.save_text_with(ctx, text, force, false);
    }

    /// `file.save_as` to `text`, with `force` when the person has said to overwrite the drawing's own file that changed on the disk, and with
    /// `drop_macros` when the person has said to leave the macro project out. **A save the engine refuses for the macros is asked about, once**: the card
    /// ([`SaveWithout`]) keeps the name and `force`, and the save runs again with `drop_macros`; a refusal that comes after the person said to leave them
    /// out is a failure like another, told in the banner. The save is still under way while the card is up, so what waits on it (`saving.after`) is kept.
    pub(crate) fn save_text_with(&mut self, ctx: &Context, text: &str, force: bool, drop_macros: bool) {
        self.save_text_dropping(ctx, text, force, drop_macros, false);
    }

    /// [`Self::save_text_with`], and with `drop_unread` when the person has said to replace a BPMN file that holds what DiaCraft did not open.
    pub(crate) fn save_text_dropping(&mut self, ctx: &Context, text: &str, force: bool, drop_macros: bool, drop_unread: bool) {
        let mut params = serde_json::Map::new();
        params.insert("path".to_owned(), json!(text));
        if force {
            params.insert("force".to_owned(), json!(true));
        }
        if drop_macros {
            params.insert("drop_macros".to_owned(), json!(true));
        }
        if drop_unread {
            params.insert("drop_unread".to_owned(), json!(true));
        }
        // A diagram that came compressed is saved compressed, inside a picture or not.
        let diagram = extension_of(text).is_some_and(|e| is_drawio(e) || is_diagram_image(e));
        if diagram && self.saving.diagram.as_ref().is_some_and(|d| d.compressed) {
            params.insert("compressed".to_owned(), json!(true));
        }
        // A scene holds one page: the one on view.
        if extension_of(text).is_some_and(|e| names_kind(EXCALIDRAW_EXTENSION, e))
            && let Some(page) = self.current_page()
        {
            params.insert("page".to_owned(), json!(page));
        }
        self.save_for_person(ctx, "file.save_as", Value::Object(params));
    }

    /// The name the drawing is saved under to keep its macro project, when the type of `text` cannot hold one: the same name with the macro-enabled type of it (`.vsdx` is `.vsdm`, `.vssx`
    /// `.vssm`, `.vstx` `.vstm`), and the type. `None` when the type has no such twin, or the engine does not write the twin for this drawing (`Session::save_as_allows`).
    pub(crate) fn macro_enabled_name(&self, text: &str) -> Option<(String, &'static str)> {
        let twin = macro_twin(extension_of(text)?)?;
        if !self.session.save_as_allows(twin) {
            return None;
        }
        Some((format!("{}.{twin}", stem_of(text)), twin))
    }

    /// The answer to the macros card to keep the project: `file.save_as` onto `path`, the macro-enabled name, with no `drop_macros`. **A file that is there is asked about first**
    /// (the dialog asked about the name it gave, and not this one), unless it is the drawing's own file, which a Save would replace as well. The save is still under way while it is
    /// asked, so what waits on it (`saving.after`) is kept.
    pub(crate) fn save_macro_enabled(&mut self, ctx: &Context, path: &str, force: bool) {
        let own = self.session.path().is_some_and(|own| own == std::path::Path::new(path));
        if !own && matches!(is_there(path), Ok(true)) {
            self.saving.replacing = Some(Replacing::Macros(path.to_owned()));
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
        } else {
            self.save_text_with(ctx, path, force, false);
        }
    }

    /// The file changed on the disk: asks what to do, and keeps what to do afterwards (`saving.after`) until it is answered.
    fn ask_changed(&mut self, ctx: &Context, again: SaveAgain) {
        self.saving.changed = Some(again);
        self.saving.changed_scope = ScopeHandle::capture();
        ctx.request_repaint();
    }

    /// Whether the Save dialog the question about a changed file offers can be shown: the app has one.
    pub(crate) fn can_save_as_now(&self) -> bool {
        self.can_choose_a_file() && self.command_enabled("file.save_as").is_ok()
    }

    /// A save worked: say so, and go on with what the question was about.
    fn after_save(&mut self, ctx: &Context, done: &Value) {
        let name = self.display_name();
        let suffix = save_notes(done, &name);
        let head = self.save_head(done, &name);
        let path = self.session.path().map(Path::to_path_buf);
        // A save by the person moves the drawing to the top of the list of recent drawings, and Save As puts the new file there.
        if let Some(path) = path.as_deref() {
            self.record_recent(path);
        }
        self.opening.banner = None;
        // What the file carries: the note of this save, in the engine's words for the result's `carried` field; for a diagram, for its `written` field.
        self.set_save_note(done);
        // The card of an import says Save asks before it replaces the file it came from, which is past once the drawing has been saved as a diagram: Save then writes its own file.
        if done.get("written").is_some() {
            self.dismiss_import_note();
        }
        // The save note of an `.odg`: what a LibreOffice save would drop of the drawing, said once in a session in the banner, which a person
        // dismisses. A program is told in every result (`notes`).
        if !self.saving.note_shown
            && let Some(words) = done.get("notes").and_then(Value::as_array).and_then(|n| n.first()).and_then(banner_of)
        {
            self.opening.banner = Some(words);
            self.saving.note_shown = true;
        }
        // Browser serialization alone is not a save to a file. Wait for the host's delivery before continuing with a close.
        if self.has_file_host() {
            let Some(path) = path else {
                self.finish_browser_save(ctx, Some(said!("there was no file to hand over")));
                return;
            };
            self.set_drawing_notice(&filled(tl!("Saving {name}…"), &[("name", &name)]));
            self.hand_over_save(ctx, &path, &head, suffix.trim());
            return;
        }
        self.set_drawing_notice(&format!("{head}{suffix}"));
        // A scene holds one page: a drawing with more of them is still not saved, and the question comes again.
        self.go_on_after_save(ctx);
    }

    pub(crate) fn finish_browser_save(&mut self, ctx: &Context, failure: Option<&str>) {
        self.saving.delivery_failed = failure.is_some();
        if let Some(why) = failure {
            // The card says what the file carries, and there is no file.
            self.saving.note = None;
            self.set_drawing_notice(tl!("The drawing was not saved to a file."));
            // i18n: {why}: why the browser did not take the file, a sentence.
            let failed = tl!("The file could not be handed over. {why} Your drawing is still open; save it again.");
            self.tell_save_failure(filled(failed, &[("why", &sentence(&reason(why)))]));
        } else {
            // Edits can still arrive while the browser is writing or starting a download.
            self.go_on_after_save(ctx);
        }
    }

    /// Lets go of the close that waited on a save that did not happen, and says why it did not.
    fn tell_save_failure(&mut self, message: String) {
        self.saving.after = None;
        self.opening.banner = Some(message);
    }

    /// The drawing was replaced (`file.new` or `file.open` of a program on the control channel): a question about saving,
    /// exporting or printing the drawing that is gone is closed, and the close that waited on that save is let go. Left up, Save without, Overwrite or
    /// Replace would write the new drawing, under words about the old one's macro project or file, and then do the close that was waiting. The question
    /// about replacing a stencil's file stays, since a stencil is not of the drawing, and so does the question about unsaved changes, which is not
    /// about a save.
    pub(crate) fn forget_save_questions(&mut self) {
        self.forget_save_delivery();
        self.saving.delivery_failed = false;
        // With them goes the diagram the drawing that is gone came from (`set_diagram_origin` follows for one that is opened).
        (self.saving.macros, self.saving.changed, self.saving.diagram) = (None, None, None);
        let export_of_model =
            matches!(self.saving.model.take(), Some(replace_model::ReplaceModel { again: replace_model::ModelSave::Export { .. }, .. }));
        if export_of_model || matches!(self.saving.replacing, Some(Replacing::Export(_) | Replacing::Print(_) | Replacing::Report(_))) {
            self.tell_that_the_drawing_changed();
        }
        self.saving.replacing = self.saving.replacing.take().filter(|r| matches!(r, Replacing::Stencil { .. }));
        self.saving.after = None;
        // The note is about the file the drawing that is gone was saved to.
        self.saving.note = None;
    }

    fn save_failed(&mut self, error: &EngineError) {
        self.tell_save_failure(save_failure_text(&self.display_name(), error));
    }

    /// Takes in the saves that have ended, and the Save dialog's answer when it comes. Runs before every frame.
    pub(crate) fn advance_save(&mut self, ctx: &Context) {
        self.advance_saves(ctx);
        self.watch_close(ctx);
        let Some(answer) = chooser::answered(&mut self.saving.pick, ctx) else { return };
        match answer {
            Answer::Chosen(path) => {
                let path = mended(&self.saving.suggested, path);
                match self.saving.closing.picking.take() {
                    Some(id) => self.save_stencil_to(ctx, &id, path),
                    None => self.save_to(ctx, path),
                }
            }
            closed => {
                self.saving.after = None;
                self.saving.closing.picking = None;
                if matches!(closed, Answer::Failed) {
                    self.set_notice(chooser_closed());
                }
            }
        }
    }

    /// Why nothing can be closed, made or opened while the browser is writing the file of a save; `None` when it is writing none.
    pub(crate) fn browser_is_saving(&self) -> Option<String> {
        if !self.save_delivery_pending() {
            return None;
        }
        if self.stencil_delivery_pending().is_some() {
            return Some(said!("The browser is still saving a stencil. Wait for the save to finish, and then ask again.").to_owned());
        }
        let still = said!("The browser is still saving {name}. Wait for the save to finish, and then ask again.");
        Some(filled(still, &[("name", &self.drawing_name())]))
    }

    /// `DiacraftApp::ask_then` for a close that is asked for already: the Don't Save answers given to it stay.
    fn ask_on(&mut self, ctx: &Context, then: Then) {
        if let Some(words) = self.browser_is_saving() {
            self.set_notice(&reason(&words));
            return;
        }
        if self.waits_for_a_save(ctx, &then) {
            return;
        }
        self.finish_typing(Some(ctx));
        if self.a_card_waits() && (self.lost_by(&then).is_some() || self.asked_behind(&then).is_some()) {
            self.set_notice(tl!("A question is waiting for its answer: answer it first, and then ask again."));
            return;
        }
        if self.raise_question(&then) {
            ctx.request_repaint();
            return;
        }
        self.proceed(ctx, then);
    }

    /// Whether a card of the saving flow is on the screen: unsaved changes, a file or a model to replace, a file that changed, or macros to leave out.
    fn a_card_waits(&self) -> bool {
        let others = self.saving.replacing.is_some() || self.saving.changed.is_some() || self.saving.macros.is_some() || self.saving.model.is_some();
        self.saving.asking.is_some() || others
    }

    /// Does `then`: a New or an Open puts its drawing in a tab of its own, and a close has had its answers.
    fn proceed(&mut self, ctx: &Context, then: Then) {
        match then {
            Then::New => drop(self.new_drawing(&json!({}))),
            Then::Template(id, units, variant) => {
                let mut params = json!({"template": id,"units":units.word(),"language":crate::backstage::new_page::language_code()});
                if let (Some(variant), Some(map)) = (variant, params.as_object_mut()) {
                    map.insert("variant".to_owned(), Value::String(variant));
                }
                // In the browser, a template whose stencils' files are not all here waits for them first, with a card and Cancel, over the File view (`stencil_wait.rs`).
                if !self.wait_for_template(&params) {
                    self.new_drawing(&params);
                }
            }
            Then::Sample(id) => drop(self.new_drawing(&json!({"sample": id}))),
            Then::FinishWizard(params) => self.finish_wizard(ctx, params),
            Then::Open(path) => self.open_path(ctx, path),
            Then::OpenRecent(path) => self.open_in_a_tab(ctx, path, OpenKind::Open { edit_template: false }, Origin::Recent),
            Then::OpenCopy(path) => self.open_in_a_tab(ctx, path, OpenKind::Copy { edit_template: false }, Origin::Person),
            Then::CloseDrawing(id) => self.close_answered_drawing(ctx, id),
            Then::Close => {
                if self.hold_close(ctx) {
                    return;
                }
                self.saving.may_close = true;
                // In a browser the window is not closed by a viewport command (the web runner has none for it): the page is asked, and says when the browser keeps the window.
                if !self.close_in_browser() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    /// Whether the drawing's own file lacks something drawn that the drawing had when it was saved: a page of a scene, or a shape a BPMN file cannot hold.
    fn lacks_drawn(&self) -> bool {
        self.session.source().is_some_and(diacraft_engine::file::OpenFile::lacks_drawn)
    }

    /// The answer to the question: Save, and then go on if it worked.
    fn answer_save(&mut self, ctx: &Context) {
        let Some(then) = self.saving.asking.take() else { return };
        if !self.bring_the_drawing_to_save() {
            return;
        }
        self.wait_on_save(then);
        if self.session.path().is_some() && !self.lacks_drawn() {
            self.save_in_place(ctx, false);
        } else {
            self.save_as_waited_on(ctx);
        }
    }

    /// Before the Save of the question, which writes the drawing: a master window in front gives way to it, its own changes answered for by now, or kept with its stencil. It stays open behind, with
    /// those changes, so that a Save that fails or is called off has thrown nothing away. → whether the drawing may be saved now.
    fn bring_the_drawing_to_save(&mut self) -> bool {
        if self.session.master_windows().any(|window| window.in_front)
            && let Err(why) = self.execute("document.activate", &json!({"document": "drawing"}))
        {
            self.say_failure(&why);
            return false;
        }
        match self.command_enabled("file.save") {
            Ok(()) => true,
            Err(why) => {
                self.set_notice(&why);
                false
            }
        }
    }
}

/// `name` as the name of a diagram of the type `kind`: `<stem>.drawio`. A name that ends in `.drawio` stays, one that ends in `.dio` takes `.drawio`, and any other, a dotted stem among
/// them, gets it added. A diagram inside an image is `<stem>.drawio.svg` or `<stem>.drawio.png`, the stem without a `.drawio` of its own, and a scene `<stem>.excalidraw`.
fn diagram_name(name: &str, kind: &str) -> String {
    let typed = Path::new(name).extension().and_then(|e| e.to_str());
    let is_typed = typed.is_some_and(|typed| names_kind(kind, typed) || is_diagram_image(kind) && is_drawio(typed));
    // Its last part alone is the type here, whatever is before it.
    let stem = typed.filter(|_| is_typed).and_then(|typed| name.get(..name.len().checked_sub(typed.len() + 1)?)).unwrap_or(name);
    format!("{stem}.{kind}")
}

/// A Save dialog that changes only the last part of a name gives `flow.drawio.drawio` for `flow.drawio.svg` when the person picks the diagram type (and `flow.drawio.vsdx` for a VSDX
/// one): the part of the image's name it left is taken out. Only for a dialog that was asked with an image's name, only for a type the dialog offers, and never onto a file that is
/// there, which the dialog did not ask about.
fn mended(suggested: &str, chosen: PathBuf) -> PathBuf {
    if !extension_of(suggested).is_some_and(is_diagram_image) {
        return chosen;
    }
    let better = chosen.to_str().and_then(|text| {
        let extension = extension_of(text).filter(|e| kind_of(e).is_some())?;
        let stem = stem_of(text);
        let at = stem.len().checked_sub(".drawio".len())?;
        let stem = stem.get(..at).filter(|_| stem.get(at..).is_some_and(|end| end.eq_ignore_ascii_case(".drawio")))?;
        Some(format!("{stem}.{extension}"))
    });
    match better {
        Some(better) if matches!(is_there(&better), Ok(false)) => PathBuf::from(better),
        _ => chosen,
    }
}

/// The diagram picture a name that ends as a plain picture is saved as: `drawio.svg` for `.svg` and `drawio.png` for `.png`, in any case. `None` for any other name, one that ends in
/// `.drawio.svg` or `.drawio.png` among them.
fn picture_kind(name: &str) -> Option<&'static str> {
    let extension = extension_of(name)?;
    [("svg", DRAWIO_SVG), ("png", DRAWIO_PNG)].into_iter().find_map(|(plain, kind)| extension.eq_ignore_ascii_case(plain).then_some(kind))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/save/tests.rs"]
mod tests;
