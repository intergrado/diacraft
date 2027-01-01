//! A new drawing or a file that waits for several stencils' files in the browser, behind the card "Loading 3 stencils for Office Layout…".
//!
//! File > New from a template, a `file.new` that answers `not_loaded` however it was run, Finish in the template setup (`startup_wizard.rs`),
//! an import of an organization chart into the open drawing (`features/org/import.rs`) and a draw.io diagram opened or pasted whose library
//! shapes need a stencil not here yet each wait for the files with the card and Cancel, and run, open or paste again when every one is ready
//! or failed; what the window asks for, and what a failed stencil leaves out, are "In the browser" of `docs/commands/file.md` and
//! `docs/web-app.md`. The engine gives a template's list ([`diacraft_engine::template::needs`]) and an import's
//! ([`diacraft_engine::org_import::needs`]). Cancel in the setup or an import goes back to it with what the person entered, and a stencil
//! its import needs that could not be loaded says why there. In the first moments of a visit all of them, any file that opens and shapes pasted from another
//! drawing wait in the same way for the list of the stencils' shapes ([`rows`]), and nothing is made where it cannot be had. The prefetch of an opened drawing's stencils is `stencil_host.rs`. The desktop, the command line and the MCP server read the files inside
//! the command and never wait: a window without a [`crate::StencilHost`] never shows the card.

use std::sync::Arc;

use diacraft_engine::external::Kind;
use diacraft_engine::stencil::store::{self, LoadState, rows};
use diacraft_engine::{EngineError, FilesRead, org_import, template};
use diacraft_i18n::{current, reason, tl, tn};
use egui::{Context, vec2};
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::features::org::import::DRAWING_CHANGED;
use crate::files::file_open::OpenRequest;
use crate::help::ScreenTips as _;
use crate::host::system_clipboard::Ask;
use crate::window::theme::{self, Tokens, size};

/// What runs when every stencil a [`Gathering`] waits for is ready or failed.
pub(crate) enum Resume {
    /// A command, run again as the window ran it: `file.new` with a template, `file.open` of a path.
    Command { id: String, params: Value },
    /// A new drawing in a tab of its own, made by `file.new` with these parameters (`state/drawings/open.rs`).
    New(Value),
    /// A file the window reads as it reads one the person opened (`file_open.rs`): read again from the start.
    Open { name: String, request: OpenRequest },
    /// The template setup's Finish, with its completed parameters (`startup_wizard.rs`).
    Setup(Arc<Value>),
    /// An import of an organization chart into the drawing, with its parameters and the employee file that was read (`startup_wizard.rs`).
    Import { params: Value, read: Box<FilesRead> },
    /// A paste: the bytes of the one format, its kind for a diagram (none for DiaCraft's own shapes), and where it goes (`system_clipboard/window/waiting.rs`).
    Paste { kind: Option<Kind>, bytes: Arc<[u8]>, asks: Vec<Ask> },
}

/// A new drawing or a file that waits for several stencils' files, with the card.
pub(crate) struct Gathering {
    /// What the card names: the template's name, or the file's.
    pub(crate) what: String,
    /// The stencils it waits for, each once.
    stencils: Vec<String>,
    resume: Resume,
    /// The drawing's generation and its revision when it began: a drawing that changed meanwhile (a program's edit) drops the wait, as a waiting command is dropped.
    generation: u64,
    revision: u64,
    /// How many times what it runs has been run again after a wait.
    reruns: u8,
}

impl Gathering {
    /// The ids of the stencils it waits for.
    pub(crate) fn stencils(&self) -> impl Iterator<Item = &str> {
        self.stencils.iter().map(String::as_str)
    }
}

impl DiacraftApp {
    /// Whether a new drawing or a file waits for stencils' files, with the card (for a test and `ui.inspect`).
    pub fn is_gathering_stencils(&self) -> bool {
        self.ui.stencil_files.gathering.is_some()
    }

    /// The words of the card while one is shown.
    pub fn gathering_words(&self) -> Option<String> {
        self.ui.stencil_files.gathering.as_ref().map(|g| words_of(&g.stencils, &g.what))
    }

    /// File > New from a template (`params`: `file.new`'s, with `template` and `units`): in the browser, the files of the stencils it needs that are not here are asked for and the card
    /// shown. → whether it waits; `false` (no host, a template that is not built in, every file here) means the caller runs `file.new` now.
    pub(crate) fn wait_for_template(&mut self, params: &Value) -> bool {
        if self.stencil_host.is_none() {
            return false;
        }
        let Some(spec) = params.get("template").and_then(Value::as_str).and_then(template::find) else { return false };
        let Ok(units) = template::requested_units(params) else { return false };
        let missing: Vec<String> =
            template::needs(spec.id, units).into_iter().filter(|id| store::load_state(id) != LoadState::Ready).map(str::to_owned).collect();
        if missing.is_empty() {
            return false;
        }
        self.gather(template_name(spec.id, spec.name), missing, Resume::New(params.clone()), 0);
        true
    }

    /// Finish in the template setup (`params`: its `file.new`'s): in the browser, the files of the stencils its template needs that are not here are asked for and the card shown,
    /// as File > New from a template does. → whether it waits; `false` means the setup runs now.
    pub(crate) fn wait_for_setup(&mut self, params: &Arc<Value>) -> bool {
        if self.stencil_host.is_none() {
            return false;
        }
        let Some(spec) = params.get("template").and_then(Value::as_str).and_then(template::find) else { return false };
        let Ok(units) = template::requested_units(params) else { return false };
        let missing: Vec<String> =
            template::needs(spec.id, units).into_iter().filter(|id| store::load_state(id) != LoadState::Ready).map(str::to_owned).collect();
        if missing.is_empty() {
            return false;
        }
        self.gather(template_name(spec.id, spec.name), missing, Resume::Setup(Arc::clone(params)), 0);
        true
    }

    /// The template setup's drawing turned out to need `stencil` (`reruns` waits so far): it waits for its file with the card, and runs again.
    pub(crate) fn gather_for_setup(&mut self, params: Arc<Value>, stencil: &str, reruns: u8) {
        let what = params
            .get("template")
            .and_then(Value::as_str)
            .and_then(template::find)
            .map_or_else(|| tl!("the new drawing").to_owned(), |spec| template_name(spec.id, spec.name));
        self.gather(what, vec![stencil.to_owned()], Resume::Setup(params), reruns);
    }

    /// The wait of a template setup or an import that is closed ends with it.
    pub(crate) fn forget_setup_wait(&mut self) {
        if self.ui.stencil_files.gathering.as_ref().is_some_and(|g| matches!(g.resume, Resume::Setup(_) | Resume::Import { .. })) {
            self.cancel_gathering();
        }
    }

    /// An import of the employee file that was `read` onto the page `params` name: in the browser, the files of the stencils its cards need that are not here are asked for and the card shown,
    /// as the setup of a new drawing does. → the read back when the import runs now, `None` when it waits.
    pub(crate) fn wait_for_import(&mut self, params: &Value, read: FilesRead) -> Option<FilesRead> {
        if self.stencil_host.is_none() {
            return Some(read);
        }
        let page = params.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok());
        let Some(doc) = self.session.document() else { return Some(read) };
        let missing: Vec<String> =
            org_import::needs(doc, page).into_iter().filter(|id| store::load_state(id) != LoadState::Ready).map(str::to_owned).collect();
        if missing.is_empty() {
            return Some(read);
        }
        self.gather(tl!("Organization Chart").to_owned(), missing, Resume::Import { params: params.clone(), read: Box::new(read) }, 0);
        None
    }

    /// A paste waits for `stencils`, a diagram of `kind` or DiaCraft's own shapes: a wait before it (a file that opens, say) ends.
    pub(crate) fn gather_for_paste(&mut self, stencils: &[&'static str], kind: Option<Kind>, bytes: Arc<[u8]>, asks: Vec<Ask>, reruns: u8) {
        self.cancel_gathering();
        let stencils = stencils.iter().map(|id| (*id).to_owned()).collect();
        let what = if kind.is_some() { tl!("the pasted diagram") } else { tl!("the pasted shapes") };
        self.gather(what.to_owned(), stencils, Resume::Paste { kind, bytes, asks }, reruns);
    }

    /// The wait of a pasted diagram ends with a newer paste.
    pub(crate) fn forget_paste_wait(&mut self) {
        if self.ui.stencil_files.gathering.as_ref().is_some_and(|g| matches!(g.resume, Resume::Paste { .. })) {
            self.cancel_gathering();
        }
    }

    /// `file.new` or `file.open`, run with `params`, answered `not_loaded` for `stencil` (`reruns` times run again so far): it waits for every stencil it needs, with the card. A template's
    /// whole list is waited for, not only the stencil that was named, so that the command runs again once, not once for each stencil.
    pub(crate) fn gather_for_command(&mut self, id: &str, params: &Value, stencil: &str, reruns: u8) {
        self.gather_what_is_needed(Resume::Command { id: id.to_owned(), params: params.clone() }, params, stencil, reruns);
    }

    /// [`DiacraftApp::gather_for_command`] for a new drawing that comes in a tab of its own: `params` are those of its `file.new`.
    pub(crate) fn gather_for_new(&mut self, params: &Value, stencil: &str) {
        self.gather_what_is_needed(Resume::New(params.clone()), params, stencil, self.ui.stencil_files.rerun);
    }

    fn gather_what_is_needed(&mut self, resume: Resume, params: &Value, stencil: &str, reruns: u8) {
        let template = params.get("template").and_then(Value::as_str);
        let spec = template.and_then(template::find);
        let units = template::requested_units(params).unwrap_or_else(|_| template::system_units());
        let mut stencils: Vec<String> = spec.map(|spec| template::needs(spec.id, units)).unwrap_or_default().into_iter().map(str::to_owned).collect();
        if !stencils.iter().any(|s| s == stencil) {
            stencils.push(stencil.to_owned());
        }
        let what = match (&resume, spec) {
            (_, Some(spec)) => template_name(spec.id, spec.name),
            (Resume::Command { id, .. }, None) if id == "file.open" => params
                .get("path")
                .and_then(Value::as_str)
                .map_or_else(|| tl!("the file").to_owned(), |p| crate::files::file_open::name_of(std::path::Path::new(p))),
            _ => tl!("the new drawing").to_owned(),
        };
        // Only the stencils still to come, and the one named: a stencil that failed before is asked for once more.
        stencils.retain(|s| s == stencil || store::load_state(s) != LoadState::Ready);
        self.gather(what, stencils, resume, reruns);
    }

    /// A file the window read answered `not_loaded` for `stencil` (a draw.io diagram whose library shapes need it): it is kept, and read again when the file has come.
    pub(crate) fn gather_for_open(&mut self, stencil: &str, name: &str, request: OpenRequest) {
        let reruns = self.ui.stencil_files.open_reruns;
        self.gather(name.to_owned(), vec![stencil.to_owned()], Resume::Open { name: name.to_owned(), request }, reruns);
    }

    /// Starts waiting for `stencils`: each file is asked for (one that failed, once more), the status bar says so, and the card is shown.
    fn gather(&mut self, what: String, stencils: Vec<String>, resume: Resume, reruns: u8) {
        for id in &stencils {
            match store::load_state(id) {
                LoadState::Failed(_) => store::retry(id),
                LoadState::Idle => store::request(id),
                LoadState::Ready | LoadState::Loading => {}
            }
        }
        let words = words_of(&stencils, &what);
        self.ui.stencil_files.gathering =
            Some(Gathering { what, stencils, resume, generation: self.ui.generation, revision: self.session.revision(), reruns });
        self.set_loading_notice(&words);
    }

    /// Each frame: when every stencil is ready or failed, what waited runs; until then the status bar's words follow the count. A drawing that changed meanwhile drops the wait; a paste goes
    /// where it was asked even after an edit, and only another drawing drops it.
    pub(crate) fn advance_gathering(&mut self, ctx: &Context) {
        let Some(gathering) = self.ui.stencil_files.gathering.as_ref() else { return };
        let edited = self.session.revision() != gathering.revision && !matches!(gathering.resume, Resume::Paste { .. });
        if self.ui.generation != gathering.generation || edited {
            if matches!(gathering.resume, Resume::Import { .. })
                && let Some(setup) = &mut self.ui.new_page.wizard
            {
                setup.error = Some(diacraft_i18n::text(DRAWING_CHANGED).to_owned());
            }
            self.cancel_gathering();
            return;
        }
        if pending(&gathering.stencils) > 0 {
            let words = words_of(&gathering.stencils, &gathering.what);
            if self.notice() != Some(words.as_str()) {
                self.set_loading_notice(&words);
            }
            return;
        }
        let Some(gathering) = self.ui.stencil_files.gathering.take() else { return };
        self.clear_loading_notice();
        let reruns = gathering.reruns.saturating_add(1);
        // The stencils that could not be had, in their words: a setup that needs one says so instead of waiting for it again.
        let mut failed: Vec<(String, String)> = gathering
            .stencils
            .iter()
            .filter_map(|id| match store::load_state(id) {
                LoadState::Failed(failure) => Some((id.clone(), reason(&failure.to_string()).into_owned())),
                _ => None,
            })
            .collect();
        if let LoadState::Failed(failure) = rows::state() {
            let words = reason(&failure.to_string()).into_owned();
            if !matches!(gathering.resume, Resume::Setup(_) | Resume::Import { .. }) {
                // Nothing is made without the list of the stencils' shapes, and what waited would only wait for it again.
                self.let_go(gathering, |_| words.clone());
                self.set_notice(&words);
                return;
            }
            failed.push((rows::ID.to_owned(), words));
        }
        match gathering.resume {
            Resume::Setup(params) => self.run_setup(ctx, params, failed, reruns),
            Resume::Import { params, read } => self.run_import(&params, *read, failed),
            Resume::Paste { kind, bytes, asks } => self.paste_what_waited(kind, &bytes, asks, reruns),
            Resume::New(params) => {
                self.ui.stencil_files.rerun = reruns;
                let made = self.new_drawing(&params);
                self.ui.stencil_files.rerun = 0;
                if let Some(made) = made {
                    self.say_warnings_of(&made);
                }
            }
            Resume::Command { id, params } => {
                self.ui.stencil_files.rerun = reruns;
                let done = self.execute(&id, &params);
                self.ui.stencil_files.rerun = 0;
                match done {
                    Ok(answer) if id == "file.new" => self.say_warnings_of(&answer),
                    Ok(_) => {}
                    // It waits again, for a stencil it did not name before (`gather_for_command`).
                    Err(EngineError::NotLoaded { .. }) => {}
                    Err(error) => self.say_failure(&error),
                }
            }
            Resume::Open { request, .. } => {
                self.ui.stencil_files.open_reruns = reruns;
                if let Err(message) = self.start_request(ctx, request) {
                    self.ui.stencil_files.open_reruns = 0;
                    self.set_notice(&message);
                }
            }
        }
        ctx.request_repaint();
    }

    /// What the warnings of a new drawing say (a stencil not opened, a seed shape left out) is said in the status bar.
    fn say_warnings_of(&mut self, made: &Value) {
        let said: Vec<_> = made.get("warnings").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(reason).collect();
        if !said.is_empty() {
            self.set_drawing_notice(&said.join(" "));
        }
    }

    /// Cancel (the card's button, Escape): the wait ends and nothing is made. The drawing on view stays as it was; a file that waited is let go, and a program waiting for it is told.
    pub(crate) fn cancel_gathering(&mut self) {
        let Some(gathering) = self.ui.stencil_files.gathering.take() else { return };
        self.clear_loading_notice();
        if let Some(opening) = self.let_go(gathering, |name| format!("Opening {name} was canceled.")) {
            self.set_drawing_notice(&tl!("Canceled opening {name}.").replace("{name}", &opening));
        }
    }

    /// Nothing is made of what waited: a file is let go, and a program waiting for it is told `why`, given the file's name. → the name of the file it was to open, if it was.
    fn let_go(&mut self, gathering: Gathering, why: impl FnOnce(&str) -> String) -> Option<String> {
        match gathering.resume {
            Resume::Open { name, request } => {
                self.ui.stencil_files.open_reruns = 0;
                self.release_file(&request.path);
                if let Some(reply) = request.reply {
                    let _ = reply.send(Err(why(&name)));
                }
                Some(name)
            }
            // The card of a command's open is the same card, and its Cancel says the same.
            Resume::Command { id, .. } if id == "file.open" => Some(gathering.what),
            _ => None,
        }
    }

    /// The card while a new drawing or a file waits for stencils' files: a modal over the window (the File view or the drawing), the words with a spinner, and Cancel. Escape is Cancel.
    pub(crate) fn gathering_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(text) = self.gathering_words() else { return };
        let area = self.ui.canvas_rect.unwrap_or_else(|| ctx.content_rect());
        let mut cancelled = false;
        let modal =
            crate::modal(ctx, egui::Id::unique("card_loading_stencils")).backdrop_color(t.scrim).frame(DiacraftApp::card_frame(&t)).show(ctx, |ui| {
                // The words wrap inside the room there is, and Cancel sits under them, so that a long name or a narrow window cuts nothing off.
                ui.set_max_width((area.width() - 80.0).clamp(160.0, 420.0));
                ui.horizontal_top(|ui| {
                    ui.add(egui::Spinner::new().color(t.accent));
                    let label = ui.add(egui::Label::new(egui::RichText::new(&text).font(theme::font(size::TAB)).color(t.text)).wrap());
                    label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
                    crate::window::widgets::dialog_label(ui, &text, label.id);
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    crate::window::widgets::dialog_help(ui, "card_loading_stencils", None);
                    let cancel =
                        ui.add(egui::Button::new(egui::RichText::new(tl!("Cancel")).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    self.note("loading.cancel", cancel.rect, true);
                    if cancel.screen_tip(tl!("Stop waiting for the stencils and make nothing (Esc)")).clicked() {
                        cancelled = true;
                    }
                });
            });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            cancelled = true;
        }
        if cancelled {
            self.cancel_gathering();
        }
    }
}

/// What the card and the status bar say while `count` stencils are still on their way for `what`.
pub fn gathering_words(count: usize, what: &str) -> String {
    let count = u64::try_from(count).unwrap_or(u64::MAX);
    tn!(count, "Loading {n} stencil for {what}…", "Loading {n} stencils for {what}…").replace("{what}", what)
}

/// The words of the card while `stencils` are waited for: the stencils by their number, and the list of the stencils' shapes by itself when it is all there is.
fn words_of(stencils: &[String], what: &str) -> String {
    if stencils.iter().all(|id| id == rows::ID) {
        return tl!("Loading the list of shapes for {what}…").replace("{what}", what);
    }
    let left = stencils.iter().filter(|id| *id != rows::ID && is_pending(id)).count();
    gathering_words(left.max(1), what)
}

/// The name of a template as File > New shows it, in the window's language.
fn template_name(id: &str, name: &str) -> String {
    template::shown_name(current(), id, name).to_owned()
}

/// How many of `stencils` are still on their way (neither ready nor failed).
fn pending(stencils: &[String]) -> usize {
    stencils.iter().filter(|id| is_pending(id)).count()
}

fn is_pending(id: &str) -> bool {
    matches!(store::load_state(id), LoadState::Idle | LoadState::Loading)
}
