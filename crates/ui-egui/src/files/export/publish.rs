//! Publish as PDF: the card Export asks after the name of a `.pdf` file is
//! chosen, and the Options dialog over it (`options.rs`).
//!
//! **The card only asks.** Publish sends `file.export` the pages and choices it made, and the export runs as every export does (`export.rs`).
//! Standard is chosen at every opening; the tick of Open file after publishing is a setting of the program, PDF/A is kept until the program
//! ends, and the other choices go back. The tick stands only in a window that can open a file (`with_published_opener`), and it is the
//! person's: a program's press of Publish opens nothing.

mod choices;
mod options;
mod words;

pub use choices::{PublishChoices, PublishRange};

use std::path::{Path, PathBuf};

use crate::app::DiacraftApp;
use crate::files::pages_choice::{Seen, range_of, words as card_words};
use crate::files::save_kinds::stem_of;
use crate::files::web_export::FileOpener;
use crate::window::theme::{self, Tokens, size};
use diacraft_engine::print::area_json;
use diacraft_i18n::{text, tl};
use egui::{Context, Id, RichText, vec2};
use serde_json::{Value, json};

/// The card while it is open.
pub(crate) struct PublishCard {
    /// The file the PDF is written to.
    path: PathBuf,
    minimum_size: bool,
    choices: PublishChoices,
    open_after: bool,
    /// The page on view when the card was opened.
    page: Option<u32>,
    /// The shapes selected when Export was pressed, and their page.
    selection: Option<(u32, Vec<u32>)>,
    /// The choices the Options dialog is making, while it is open.
    editing: Option<PublishChoices>,
    /// What is wrong with the choices of the Options dialog, said in it.
    error: Option<String>,
}

/// What the window keeps of publishing.
#[derive(Default)]
pub(crate) struct Publishing {
    card: Option<PublishCard>,
    /// PDF/A compliant, until the program ends.
    archive: bool,
    /// The tick of Open file after publishing, in a window with no settings.
    open_after: bool,
    /// What opens a file that the window wrote.
    pub(crate) opener: Option<FileOpener>,
}

/// What the card was asked to do.
#[derive(Default)]
struct Pressed {
    publish: bool,
    cancel: bool,
    options: bool,
}

impl DiacraftApp {
    /// Gives the window the way to open a PDF it wrote with the system's program. Without one the card has no Open file after publishing.
    #[must_use]
    pub fn with_published_opener(mut self, opener: FileOpener) -> DiacraftApp {
        self.exporting.publish.opener = Some(opener);
        self
    }

    /// Whether the Publish as PDF card is on the screen.
    pub fn publish_card_open(&self) -> bool {
        self.exporting.publish.card.is_some()
    }

    /// Whether the Options dialog is over the card.
    pub fn publish_options_open(&self) -> bool {
        self.exporting.publish.card.as_ref().is_some_and(|card| card.editing.is_some())
    }

    /// The choices of the open card: those the Options dialog is making while it is open.
    pub fn publish_choices(&self) -> Option<PublishChoices> {
        self.exporting.publish.card.as_ref().map(|card| card.editing.clone().unwrap_or_else(|| card.choices.clone()))
    }

    /// Whether Minimum size is chosen on the open card.
    pub fn publish_minimum_size(&self) -> Option<bool> {
        self.exporting.publish.card.as_ref().map(|card| card.minimum_size)
    }

    /// Opens the card for the PDF to be written at `path`: Standard, every page, and the tick as the last publish left it.
    pub(crate) fn open_publish_card(&mut self, ctx: &Context, path: PathBuf) {
        let choices = PublishChoices::first(self.printable_page_count(), self.exporting.publish.archive);
        let (open_after, page, selection) = (self.open_published(), self.current_page(), self.taken_selection());
        let card = PublishCard { path, minimum_size: false, choices, open_after, page, selection, editing: None, error: None };
        self.exporting.publish.card = Some(card);
        ctx.request_repaint();
    }

    /// Closes the card with nothing written, and lets go of the file picked for it.
    pub(crate) fn close_publish_card(&mut self) {
        if let Some(card) = self.exporting.publish.card.take() {
            self.release_file(&card.path);
        }
    }

    /// The Publish as PDF card over the window, and the Options dialog over it.
    pub(crate) fn publish_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.exporting.publish.card.take() else { return };
        let editing = card.editing.is_some();
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(260.0, 420.0);
        let typing = ctx.text_edit_focused();
        let can_open = self.exporting.publish.opener.is_some();
        let mut pressed = Pressed::default();
        let mut seen: Seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("publish_pdf")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            card_body(ui, &mut card, can_open, &t, (&mut pressed, &mut seen));
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if editing {
            self.publish_options_dialog(ctx, t, &mut card);
        } else {
            pressed.cancel |= crate::window::widgets::take_escape(ctx, self.ui.menu_was_open);
            pressed.publish |= !typing && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        }
        if pressed.options {
            card.editing = Some(card.choices.clone());
            ctx.request_repaint();
        }
        self.exporting.publish.card = Some(card);
        if pressed.cancel {
            self.close_publish_card();
        } else if pressed.publish {
            self.apply_publish_card(ctx);
        }
    }

    /// Publish: keeps what the program keeps and runs the export.
    fn apply_publish_card(&mut self, ctx: &Context) {
        let Some(card) = self.exporting.publish.card.take() else { return };
        // The file is of the drawing with the label being typed in it.
        self.commit_pending_text();
        let Some(path) = card.path.to_str().map(str::to_owned) else {
            self.opening.banner = Some(tl!("That file name is not text DiaCraft can use.").to_owned());
            return self.release_file(&card.path);
        };
        self.exporting.publish.archive = card.choices.archive;
        let has_opener = self.exporting.publish.opener.is_some();
        if has_opener {
            self.set_open_published(card.open_after);
        }
        let Some(params) = self.publish_params(&card, &path) else {
            self.opening.banner = Some(tl!("There is no page on view.").to_owned());
            return self.release_file(&card.path);
        };
        // The tick is the person's: a press that a program made opens nothing.
        let asked = has_opener && card.open_after;
        let open = asked && !self.automated();
        self.export_run(ctx, &path, params, open);
        if asked && !open {
            self.end_export_notice_with(text(words::PERSON_OPENS));
        }
    }

    /// What `file.export` is asked for `card`; `None` when the choice names a page or shapes that are not there.
    fn publish_params(&mut self, card: &PublishCard, path: &str) -> Option<Value> {
        let choices = &card.choices;
        let mut params = json!({
            "path": path,
            "name": stem_of(&self.display_name()),
            "pdf": {
                "minimum_size": card.minimum_size,
                "color_as_black": choices.black,
                "background": choices.background,
                "properties": choices.properties,
                "tags": choices.tags,
                "archive": choices.archive,
            },
        });
        match choices.range {
            PublishRange::All => params["scope"] = json!("all"),
            PublishRange::Current => params["page"] = json!(card.page?),
            PublishRange::View => {
                let page = card.page?;
                (params["scope"], params["page"]) = (json!("view"), json!(page));
                params["view"] = area_json(self.part_in_view(page));
            }
            PublishRange::Selection => {
                let (page, shapes) = card.selection.as_ref()?;
                (params["scope"], params["page"], params["shapes"]) = (json!("selection"), json!(page), json!(shapes));
            }
            PublishRange::Pages => {
                let range = range_of(&choices.from, &choices.to, self.printable_page_count()).ok()?;
                (params["scope"], params["from"], params["to"]) = (json!("custom"), json!(range.start()), json!(range.end()));
            }
        }
        Some(params)
    }

    /// The tick of Open file after publishing: the program's setting, or the window's own when it has no settings.
    fn open_published(&self) -> bool {
        self.prefs().map_or(self.exporting.publish.open_after, |profile| profile.get().interface.open_published)
    }

    fn set_open_published(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.open_published = on);
            }
            None => self.exporting.publish.open_after = on,
        }
    }
}

/// Whether `path` names a PDF: it ends in `.pdf`, in any case.
pub(crate) fn is_pdf(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
}

/// The controls of the card.
fn card_body(ui: &mut egui::Ui, card: &mut PublishCard, can_open: bool, t: &Tokens, (pressed, seen): (&mut Pressed, &mut Seen)) {
    ui.label(RichText::new(text(words::TITLE)).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    ui.label(RichText::new(text(words::OPTIMIZE_FOR)).font(theme::font(size::LABEL)).color(t.text_dim));
    for (minimum, key, caption) in [(false, "publish.standard", words::STANDARD), (true, "publish.minimum", words::MINIMUM)] {
        let radio = ui.radio(card.minimum_size == minimum, card_words(t, text(caption)));
        seen.push((key.to_owned(), radio.rect, true));
        if radio.clicked() {
            card.minimum_size = minimum;
        }
    }
    if can_open {
        ui.add_space(4.0);
        let open = ui.checkbox(&mut card.open_after, card_words(t, text(words::OPEN_AFTER)));
        seen.push(("publish.open".to_owned(), open.rect, true));
    }
    ui.add_space(6.0);
    pressed.options |= card_button(ui, text(words::OPTIONS_BUTTON), "publish.options", seen);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "publish_pdf", None);
        pressed.publish |= card_button(ui, text(words::PUBLISH), "publish.ok", seen);
        pressed.cancel |= card_button(ui, tl!("Cancel"), "publish.cancel", seen);
    });
}

/// A button of the card named `name`; `true` when it was pressed.
fn card_button(ui: &mut egui::Ui, caption: &str, name: &str, seen: &mut Seen) -> bool {
    let button = ui.add(egui::Button::new(RichText::new(caption).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
    seen.push((name.to_owned(), button.rect, true));
    button.clicked()
}
