//! The card of the documentation of a BPMN shape, a flow, a lane or a page: a box of several lines and, beside it or below it, the preview that follows the typing.

use diacraft_i18n::tl;
use egui::{Context, Id, Key, Modifiers, Rect, Response, RichText, TextEdit, Ui, vec2};

use super::Preview;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most characters the box takes.
pub(super) const MOST_CHARS: usize = 32_768;

/// The name of the card in `ui.elements`, before `.box`, `.preview`, `.ok` and `.cancel`.
const NAME: &str = "documentation";

/// From this width of the room the preview stands beside the box, else below it.
const SIDE_BY_SIDE_FROM: f32 = 640.0;

/// The card while it is open. `held` is the text the drawing held when it opened: OK writes only a text that differs from it.
pub(crate) struct DocumentationCard {
    pub(super) generation: u64,
    pub(super) page: u32,
    /// The shape, or none for the page's own description.
    pub(super) id: Option<u32>,
    /// The shapes OK writes to when the card was opened with several selected, `id`'s among them; empty for one.
    pub(super) also: Vec<u32>,
    pub(super) held: String,
    pub(super) draft: String,
    pub(super) preview: Preview,
    /// Why a write was refused, said over the buttons.
    pub(super) error: Option<String>,
    /// Whether the box takes the keyboard in the next frame.
    pub(super) focus: bool,
}

/// The room the box and the preview have: whether they stand side by side, the width of each and the height of each.
#[derive(Clone, Copy)]
struct Room {
    side_by_side: bool,
    width: f32,
    high: f32,
}

impl DocumentationCard {
    /// Draws the box and the preview, which follows what is in the box. What it drew is added to `seen`.
    fn content(&mut self, ui: &mut Ui, t: &Tokens, title: &Response, room: Room, seen: &mut Vec<(String, Rect)>) {
        if room.side_by_side {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.vertical(|ui| {
                    ui.set_width(room.width);
                    self.text_box(ui, title, room, seen);
                });
                ui.vertical(|ui| {
                    ui.set_width(room.width);
                    self.preview_column(ui, t, room, seen);
                });
            });
        } else {
            self.text_box(ui, title, room, seen);
            ui.add_space(4.0);
            self.preview_column(ui, t, room, seen);
        }
    }

    fn text_box(&mut self, ui: &mut Ui, title: &Response, room: Room, seen: &mut Vec<(String, Rect)>) {
        let scrolled = crate::card_scroll(room.high).id_salt("documentation_box").auto_shrink([false, true]).show(ui, |ui| {
            let edit = TextEdit::multiline(&mut self.draft)
                .desired_width(room.width)
                .min_size(vec2(room.width, room.high))
                .char_limit(MOST_CHARS)
                .font(theme::font(size::LABEL));
            ui.add(edit).labelled_by(title.id)
        });
        let edit = scrolled.inner;
        if std::mem::take(&mut self.focus) {
            edit.request_focus();
        }
        if edit.changed() {
            self.error = None;
        }
        seen.push((format!("{NAME}.box"), edit.rect.intersect(scrolled.inner_rect)));
    }

    fn preview_column(&mut self, ui: &mut Ui, t: &Tokens, room: Room, seen: &mut Vec<(String, Rect)>) {
        self.preview.follow(&self.draft);
        self.preview.show(ui, t, NAME, room.high, seen);
    }
}

impl DiacraftApp {
    /// Draws the card, writes it on OK and Ctrl+Enter and takes it away on Cancel and Escape.
    pub(crate) fn documentation_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.ui.documentation_card.take() else { return };
        if card.generation != self.ui.generation {
            return;
        }
        let window = crate::dialog_room(ctx);
        let (width, room) = room_of(window.width(), window.height());
        // Ctrl+Enter is OK, and is taken before the box, in which Enter starts a new line.
        let ctrl_enter = !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter));
        let (mut ok, mut cancel) = (false, false);
        let mut seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("documentation_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = ui.label(RichText::new(tl!("Documentation")).font(theme::font(size::TAB + 1.0)).color(t.text));
            card.content(ui, &t, &title, room, &mut seen);
            let help = RichText::new(tl!("A backslash before * or # shows the character itself.")).font(theme::font(size::LABEL)).color(t.text_dim);
            ui.add(egui::Label::new(help).wrap());
            if let Some(error) = &card.error {
                ui.add(egui::Label::new(RichText::new(error).color(t.notice_text)).wrap());
            }
            ui.add_space(6.0);
            (ok, cancel) = buttons(ui, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in seen {
            self.note(name, rect, true);
        }
        if cancel || crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            return;
        }
        let ok = ok || ctrl_enter || crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        if ok && self.write_documentation_card(&mut card) {
            return;
        }
        self.ui.documentation_card = Some(card);
    }
}

/// What the card gets of a window of `width` by `height` points: the title, the lines and the buttons take the rest. → the card's width and the room.
fn room_of(width: f32, height: f32) -> (f32, Room) {
    let side_by_side = width >= SIDE_BY_SIDE_FROM;
    let card = (width - 60.0).clamp(200.0, if side_by_side { 760.0 } else { 460.0 });
    let room = if side_by_side {
        Room { side_by_side, width: (card - 10.0) / 2.0, high: (height - 220.0).clamp(80.0, 360.0) }
    } else {
        Room { side_by_side, width: card, high: ((height - 240.0) / 2.0).clamp(60.0, 240.0) }
    };
    (card, room)
}

/// The help button, OK and Cancel. → whether OK and whether Cancel was pressed.
fn buttons(ui: &mut Ui, seen: &mut Vec<(String, Rect)>) -> (bool, bool) {
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "documentation", None);
        let button = |words| egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
        let save = ui.add(button(tl!("OK")));
        let close = ui.add(button(tl!("Cancel")));
        seen.push((format!("{NAME}.ok"), save.rect));
        seen.push((format!("{NAME}.cancel"), close.rect));
        (save.clicked(), close.clicked())
    })
    .inner
}
