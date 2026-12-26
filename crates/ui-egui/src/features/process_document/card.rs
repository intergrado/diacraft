//! The Process Document card: the boxes, ticks and radios over the choices, from the title to the file type, and the buttons Save... and Cancel.

use diacraft_engine::process_doc::{Order, Paper};
use diacraft_i18n::tl;
use egui::{Button, Context, Id, RichText, TextEdit, Ui, vec2};
use serde_json::{Map, Value, json};

use super::choices::Choices;
use super::file_types;
use super::pages::PageList;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most characters of a title and of a subtitle, as the engine takes them.
const TITLE_CHARS: usize = 500;

/// The height the card leaves of the window to its heading, its buttons and its margins.
const AROUND_THE_BODY: f32 = 170.0;

/// The card while it is open.
pub(super) struct Card {
    pub(super) generation: u64,
    pub(super) choices: Choices,
    pub(super) pages: PageList,
    /// Keep the choices in the drawing.
    pub(super) remember: bool,
    /// Why Save could not go on, said over the buttons.
    pub(super) error: Option<String>,
}

impl Card {
    /// The card over `answer`, what `process.document_options` said of the drawing of `generation`.
    pub(super) fn new(generation: u64, answer: &Value) -> Card {
        Card { generation, choices: Choices::read(answer), pages: PageList::read(answer), remember: true, error: None }
    }

    /// What the card holds, as the window state says it.
    pub(super) fn state(&self) -> Map<String, Value> {
        let choices = &self.choices;
        let kinds = &choices.kinds;
        let said = json!({
            "title": choices.title, "subtitle": choices.subtitle, "pages": self.pages.state(), "chosen": self.pages.ticked().len(),
            "kinds": {"activities": kinds.activities, "gateways": kinds.gateways, "events": kinds.events, "data": kinds.data},
            "notes": choices.notes, "shapeData": choices.shape_data, "unusedResources": choices.unused_resources, "order": choices.order_word(),
            "landscape": choices.landscape, "blackAndWhite": choices.black_and_white, "contents": choices.contents, "paper": choices.paper_word(),
            "remember": self.remember, "error": self.error,
        });
        said.as_object().cloned().unwrap_or_default()
    }

    /// Draws the choices from top to bottom. → whether Enter was pressed on a row of the list of pages.
    fn body(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, width: f32) -> bool {
        self.headings(app, ui, t, width);
        ui.add_space(4.0);
        let entered = self.pages.show(app, ui, t);
        ui.add_space(4.0);
        self.told(app, ui, t);
        self.drawn(app, ui, t);
        self.output(app, ui, t);
        entered
    }

    fn headings(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, width: f32) {
        let font = || theme::font(size::LABEL);
        for (key, words, text) in [("title", tl!("Title"), &mut self.choices.title), ("subtitle", tl!("Subtitle"), &mut self.choices.subtitle)] {
            let caption = ui.label(RichText::new(words).font(font()).color(t.text));
            let edit = ui.add(TextEdit::singleline(text).desired_width(width).char_limit(TITLE_CHARS).font(font())).labelled_by(caption.id);
            if edit.changed() {
                self.error = None;
            }
            app.note(format!("processDocument.{key}"), edit.rect, true);
        }
    }

    /// What the report tells of each page, and in which order.
    fn told(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens) {
        let choices = &mut self.choices;
        ui.label(caption(t, tl!("Tell about")));
        ui.horizontal_wrapped(|ui| {
            tick(app, ui, "kind.activities", &mut choices.kinds.activities, tl!("Activities"));
            tick(app, ui, "kind.gateways", &mut choices.kinds.gateways, tl!("Gateways"));
            tick(app, ui, "kind.events", &mut choices.kinds.events, tl!("Events"));
            tick(app, ui, "kind.data", &mut choices.kinds.data, tl!("Data"));
            tick(app, ui, "notes", &mut choices.notes, tl!("Notes"));
            tick(app, ui, "shapeData", &mut choices.shape_data, tl!("Shape Data"));
            tick(app, ui, "unusedResources", &mut choices.unused_resources, tl!("Resources nobody is named for"));
        });
        ui.add_space(4.0);
        ui.label(caption(t, tl!("Order")));
        ui.horizontal_wrapped(|ui| {
            let orders = [
                ("flow", Order::Flow, tl!("As the process flows")),
                ("name", Order::Name, tl!("By name")),
                ("drawing", Order::Drawing, tl!("As drawn")),
            ];
            for (key, order, words) in orders {
                if radio(app, ui, &format!("order.{key}"), choices.order == order, words) {
                    choices.order = order;
                }
            }
        });
    }

    /// The look of the diagrams and the table of contents.
    fn drawn(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens) {
        let choices = &mut self.choices;
        ui.add_space(4.0);
        ui.label(caption(t, tl!("Diagram")));
        ui.horizontal_wrapped(|ui| {
            tick(app, ui, "landscape", &mut choices.landscape, tl!("Landscape page"));
            tick(app, ui, "blackAndWhite", &mut choices.black_and_white, tl!("Black and white"));
        });
        tick(app, ui, "contents", &mut choices.contents, tl!("Table of contents"));
    }

    /// The type of the file and its paper, what is kept in the drawing and whether the file is opened.
    fn output(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens) {
        ui.add_space(4.0);
        ui.label(caption(t, tl!("File type")));
        ui.horizontal_wrapped(|ui| {
            for kind in file_types() {
                let on = app.exporting.process.file_type == kind.word;
                if radio(app, ui, &format!("type.{}", kind.word), on, &kind.label) {
                    app.exporting.process.file_type = kind.word;
                }
            }
        });
        if matches!(app.exporting.process.file_type, "pdf" | "docx") {
            ui.label(caption(t, tl!("Paper")));
            ui.horizontal_wrapped(|ui| {
                for (key, paper, words) in [("a4", Paper::A4, "A4"), ("letter", Paper::Letter, tl!("Letter"))] {
                    if radio(app, ui, &format!("paper.{key}"), self.choices.paper == paper, words) {
                        self.choices.paper = paper;
                    }
                }
            });
        }
        ui.add_space(6.0);
        tick(app, ui, "remember", &mut self.remember, tl!("Remember these choices in the drawing"));
        if app.can_open_the_report() {
            let mut open = app.exporting.process.open_when_done;
            tick(app, ui, "openWhenDone", &mut open, tl!("Open when done"));
            app.exporting.process.open_when_done = open;
        }
    }
}

impl DiacraftApp {
    /// Draws the card, saves on OK and takes it away on Cancel and Escape.
    pub(crate) fn process_document_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.exporting.process.card.take() else { return };
        if card.generation != self.ui.generation {
            return;
        }
        let window = crate::dialog_room(ctx);
        let width = (window.width() - 60.0).clamp(260.0, 440.0);
        let room = (window.height() - AROUND_THE_BODY).max(80.0);
        let why = self.why_no_document(&card);
        let typing = ctx.text_edit_focused();
        let (mut ok, mut cancel, mut entered) = (false, false, false);
        let modal = crate::modal(ctx, Id::unique("process_document")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(tl!("Process Document")).font(theme::font(size::TAB + 1.0)).color(t.text));
            // The bar is drawn wherever the pointer is, so that nothing of the card is hidden without a sign.
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            let body = crate::card_scroll(room).id_salt("process_document_body").auto_shrink([false, true]);
            entered = body.show(ui, |ui| card.body(self, ui, &t, width - 12.0)).inner;
            if let Some(error) = &card.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                self.note("processDocument.error", said.rect, true);
            }
            ui.add_space(6.0);
            (ok, cancel) = self.process_document_buttons(ui, why);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        if cancel || crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            return;
        }
        let ok = ok || entered || (!typing && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open));
        if why.is_none() && ok && self.save_process_document(ctx, &mut card) {
            return;
        }
        self.exporting.process.card = Some(card);
    }

    /// The help button, Save... and Cancel; Save is dim with `why` as its tooltip. → (Save pressed, Cancel pressed).
    fn process_document_buttons(&mut self, ui: &mut Ui, why: Option<&'static str>) -> (bool, bool) {
        let mut pressed = (false, false);
        ui.horizontal(|ui| {
            crate::window::widgets::dialog_help(ui, "process_document", None);
            let button = |words: &'static str| Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
            let mut save = ui.add_enabled(why.is_none(), button(tl!("Save...")));
            if let Some(why) = why {
                save = save.on_disabled_hover_text(why);
            }
            self.note("processDocument.save", save.rect, why.is_none());
            let close = ui.add(button(tl!("Cancel")));
            self.note("processDocument.cancel", close.rect, true);
            pressed = (save.clicked(), close.clicked());
        });
        pressed
    }
}

/// The caption of a group of ticks or radios.
fn caption(t: &Tokens, words: &str) -> RichText {
    RichText::new(words).font(theme::font(size::LABEL)).color(t.text)
}

fn tick(app: &mut DiacraftApp, ui: &mut Ui, name: &str, on: &mut bool, words: &str) {
    let shown = ui.checkbox(on, RichText::new(words).font(theme::font(size::LABEL)));
    app.note(format!("processDocument.{name}"), shown.rect, true);
}

/// One radio button. → whether it was pressed.
fn radio(app: &mut DiacraftApp, ui: &mut Ui, name: &str, on: bool, words: &str) -> bool {
    let shown = ui.radio(on, RichText::new(words).font(theme::font(size::LABEL)));
    app.note(format!("processDocument.{name}"), shown.rect, true);
    shown.clicked()
}
