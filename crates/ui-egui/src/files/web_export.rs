//! The Save as Web Page card: what Export asks, after the name of a `.html` file is chosen, before
//! the engine's `file.export` writes the drawing as one web page.
//!
//! The rules are `docs/commands/file.md`. **The card** is a modal over the window, as the Zoom dialog is, with Pages to publish,
//! Page title, Include shape data, Text and, on the desktop, Open in browser after saving; Escape is Cancel and Enter is OK while no box has
//! the keyboard, and the choices but the title are kept for the session ([`WebPageOptions`]). **The window only asks**: OK sends
//! `file.export` the parameters the card made ([`params_for`]), and the export runs as every export does (`export.rs`). **Open in browser**
//! hands the file written to the opener the app gave ([`FileOpener`], `with_file_opener`), on a thread of its own: a path DiaCraft made and
//! wrote, **never an address from the drawing**, so it is not `link_open.rs`'s opener, which follows only the schemes a click follows. The
//! browser version has no opener, and so no such tick.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::shown;
use diacraft_i18n::{filled, n_, reason, text, tl};
use egui::{Context, Id, RichText};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::files::card_buttons::ok_cancel;
use crate::files::link_open::OpenError;
use crate::files::opener_run::OpenerRun;
use crate::files::pages_choice::{PagesFields, PagesLook, PagesToPublish, Seen, Which, pages_group, words};
use crate::files::save_kinds::stem_of;
use crate::window::theme::{self, Tokens, size};

/// The most characters the Page title box takes.
const TITLE_CHARS: usize = 200;

/// How the card shows its choice of pages.
const PAGES: PagesLook =
    PagesLook { prefix: "webpage", heading: n_!("Pages to publish"), all: n_!("All"), boxes: ["webpage.from", "webpage.to"], current_off: None };

/// What the card keeps for the session, but the title (which starts as the drawing's name each time).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebPageOptions {
    pub pages: PagesToPublish,
    /// Include shape data.
    pub details: bool,
    /// Text: As outlines (else As text).
    pub outlines: bool,
    /// Open in browser after saving.
    pub open: bool,
}

/// The card while it is open.
pub(crate) struct WebPageCard {
    /// The file the web page is written to.
    path: PathBuf,
    options: WebPageOptions,
    from: String,
    to: String,
    title: String,
    error: Option<String>,
}

/// What the window keeps of exporting a web page.
#[derive(Default)]
pub(crate) struct WebExport {
    card: Option<WebPageCard>,
    kept: WebPageOptions,
    opener: Option<FileOpener>,
    opening: Option<OpenerRun>,
}

/// What shows a file the window wrote in the browser (the desktop app's is `webbrowser`, with a `file:` address made from the path): it is given the path DiaCraft wrote, may block, and
/// is called on a thread of its own.
pub type FileOpener = Arc<dyn Fn(&Path) -> Result<(), OpenError> + Send + Sync>;

impl DiacraftApp {
    /// Gives the window the way to show a file it wrote in the browser. Without one (the browser version) the card has no Open in browser tick.
    #[must_use]
    pub fn with_file_opener(mut self, opener: FileOpener) -> DiacraftApp {
        self.exporting.web.opener = Some(opener);
        self
    }

    /// Whether the app gave a way to show a file it wrote.
    pub(crate) fn can_open_written_files(&self) -> bool {
        self.exporting.web.opener.is_some()
    }

    /// Whether the Save as Web Page card is on the screen.
    pub fn web_page_card_open(&self) -> bool {
        self.exporting.web.card.is_some()
    }

    /// Opens the card for the web page to be written at `path`: the choices of the last card, the drawing's name as the title, and every page from 1 to the last.
    pub(crate) fn open_web_page_card(&mut self, ctx: &Context, path: PathBuf) {
        let count = self.numbered_foreground_ids().len();
        let title = stem_of(&self.display_name()).to_owned();
        let mut options = self.exporting.web.kept.clone();
        // A drawing of backgrounds alone has no range to name.
        if count == 0 && options.pages == PagesToPublish::Range {
            options.pages = PagesToPublish::All;
        }
        self.exporting.web.card = Some(WebPageCard { path, options, from: "1".to_owned(), to: count.max(1).to_string(), title, error: None });
        ctx.request_repaint();
    }

    pub(crate) fn close_web_page_card(&mut self) {
        self.exporting.web.card = None;
    }

    /// OK: checks the range, keeps the choices for the session and runs the export. A range that is not one is said in words and the card stays.
    fn apply_web_page_card(&mut self, ctx: &Context) {
        let Some(card) = self.exporting.web.card.as_ref() else { return };
        let (options, title, from, to, path) = (card.options.clone(), card.title.clone(), card.from.clone(), card.to.clone(), card.path.clone());
        // A title the person cleared is the drawing's name again.
        let title = if title.trim().is_empty() { stem_of(&self.display_name()).to_owned() } else { title };
        let fail = |app: &mut DiacraftApp, words: String| {
            if let Some(card) = app.exporting.web.card.as_mut() {
                card.error = Some(words);
            }
        };
        let which = match self.pages_chosen(options.pages, &from, &to) {
            Ok(which) => which,
            Err(words) => return fail(self, words),
        };
        let Some(text) = path.to_str().map(str::to_owned) else {
            return fail(self, tl!("That file name is not text DiaCraft can use.").to_owned());
        };
        let params = params_for(&text, &options, &title, &which);
        // The tick is the desktop's: with no opener the choice is kept and nothing opens. It is the person's: OK that a program pressed starts no browser.
        let asked = options.open && self.exporting.web.opener.is_some();
        let open = asked && !self.automated();
        self.exporting.web.kept = options;
        self.close_web_page_card();
        self.export_run(ctx, &text, params, open);
        if asked && !open {
            self.end_export_notice_with(tl!("Only a person's click opens the browser."));
        }
    }

    /// Shows the file just written in the browser, on a thread of its own: the opener's answer is taken by [`DiacraftApp::advance_web_page_opening`].
    pub(crate) fn open_written_page(&mut self, ctx: &Context, path: &Path) {
        let Some(opener) = self.exporting.web.opener.clone() else { return };
        let name = path.file_name().map_or_else(|| tl!("the web page").to_owned(), |n| shown(&n.to_string_lossy(), 64));
        match OpenerRun::start(ctx, "diacraft-open-page", opener, path, name) {
            Ok(run) => self.exporting.web.opening = Some(run),
            Err((name, why)) => self.say_page_not_shown(&name, &why),
        }
    }

    /// Takes the answer of the thread that started the browser, when it has come. Runs before every frame.
    pub(crate) fn advance_web_page_opening(&mut self, ctx: &Context) {
        let Some((name, result)) = OpenerRun::answered(&mut self.exporting.web.opening, ctx) else { return };
        match result {
            Ok(()) => {}
            Err(OpenError::Refused(why) | OpenError::NotStarted(why)) => self.say_page_not_shown(&name, &why),
        }
        ctx.request_repaint();
    }

    /// The file is written and stays; the browser could not show it. The reason goes to the log, as for an address.
    fn say_page_not_shown(&mut self, name: &str, why: &str) {
        log::warn!("the web page could not be shown in a browser: {why}");
        self.set_notice(&filled(tl!("Exported {name}, but no web browser could be started to show it."), &[("name", name)]));
    }

    /// The Save as Web Page card over the window.
    pub(crate) fn web_page_card(&mut self, ctx: &Context, t: Tokens) {
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(260.0, 400.0);
        let typing = ctx.text_edit_focused();
        let can_open = self.exporting.web.opener.is_some();
        let count = self.numbered_foreground_ids().len();
        let Some(mut card) = self.exporting.web.card.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("web_page")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(tl!("Save as Web Page")).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            let fields = PagesFields { pages: &mut card.options.pages, from: &mut card.from, to: &mut card.to, count };
            if pages_group(ui, &PAGES, fields, &t, &mut seen) {
                card.error = None;
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(words(&t, tl!("Page title:")));
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut card.title).desired_width(width - 90.0).char_limit(TITLE_CHARS).font(theme::font(size::LABEL)),
                );
                edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "webpage.title"));
                seen.push(("webpage.title".to_owned(), edit.rect, true));
            });
            ui.add_space(4.0);
            options_group(ui, &mut card, can_open, &t, &mut seen);
            ui.add_space(8.0);
            if let Some(error) = &card.error {
                let said = ui.add(egui::Label::new(RichText::new(reason(error)).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("webpage.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                // The card's help button and F1 open the topic's section on the card (`help/context.rs`).
                crate::window::widgets::dialog_help(ui, "web_page", None);
                (ok, cancel) = ok_cancel(ui, "webpage", &mut seen);
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        cancel |= crate::window::widgets::take_escape(ctx, self.ui.menu_was_open);
        ok |= !typing && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        self.exporting.web.card = Some(card);
        if cancel {
            self.close_web_page_card();
        } else if ok {
            self.apply_web_page_card(ctx);
        }
    }
}

impl Default for WebPageOptions {
    fn default() -> WebPageOptions {
        WebPageOptions { pages: PagesToPublish::All, details: true, outlines: false, open: true }
    }
}

/// Whether `path` names a web page: it ends in `.html` or `.htm`, in any case.
pub(crate) fn is_web_page(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
}

/// The parameters of `file.export` for the web page at `path`: the pages, the title when there is one, the shape data and the text.
pub(crate) fn params_for(path: &str, options: &WebPageOptions, title: &str, which: &Which) -> Value {
    let mut params = json!({ "path": path, "details": options.details, "text": if options.outlines { "outlines" } else { "text" } });
    match which {
        Which::All => params["pages"] = json!("all"),
        Which::One(id) => params["page"] = json!(id),
        Which::Ids(ids) => params["pages"] = json!(ids),
    }
    if !title.trim().is_empty() {
        params["title"] = json!(title.trim());
    }
    params
}

/// Include shape data, Text, and (where the app can start a browser) Open in browser after saving.
fn options_group(ui: &mut egui::Ui, card: &mut WebPageCard, can_open: bool, t: &Tokens, seen: &mut Seen) {
    let details = ui.checkbox(&mut card.options.details, words(t, tl!("Include shape data")));
    seen.push(("webpage.details".to_owned(), details.rect, true));
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(words(t, tl!("Text:")));
        for (outlines, key, caption) in [(false, "webpage.text.text", n_!("As text")), (true, "webpage.text.outlines", n_!("As outlines"))] {
            let radio = ui.radio(card.options.outlines == outlines, words(t, text(caption)));
            seen.push((key.to_owned(), radio.rect, true));
            if radio.clicked() {
                card.options.outlines = outlines;
            }
        }
    });
    if can_open {
        ui.add_space(2.0);
        let open = ui.checkbox(&mut card.options.open, words(t, tl!("Open in browser after saving")));
        seen.push(("webpage.open".to_owned(), open.rect, true));
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/web_export/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/web_export/seams.rs"]
mod seams;
