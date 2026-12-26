//! The card of Process Properties: four boxes over a page's values, the preview of the description, and what a person typed in them.

use diacraft_i18n::{n_, text, tl};
use egui::{Context, Id, Rect, Response, RichText, TextEdit, Ui, vec2};

use crate::app::DiacraftApp;
use crate::features::documentation::Preview;
use crate::window::theme::{self, Tokens, size};

/// From this width of the window's room the preview stands beside the description, else below it.
const SIDE_BY_SIDE_FROM: f32 = 640.0;

/// The boxes of the card, in order: the key `bpmn.process` gives the value by, the caption and the most characters the box takes.
const BOXES: [(&str, &str, usize); 4] = [
    ("name", n_!("Name"), diacraft_engine::doc::MAX_PAGE_NAME_CHARS),
    ("version", n_!("Version"), 255),
    ("author", n_!("Author"), 255),
    ("description", n_!("Description"), 32_768),
];

/// The card while it is open. `held` is what the page said when it opened, in the order of the boxes: OK writes only what differs from it.
pub(crate) struct ProcessCard {
    pub(super) generation: u64,
    pub(super) page: u32,
    pub(super) held: [String; 4],
    pub(super) drafts: [String; 4],
    /// The description read as Markdown, which follows its box.
    pub(super) preview: Preview,
    /// Why the name was refused, said under its box.
    pub(super) name_error: Option<String>,
    /// Why a write was refused, said over the buttons.
    pub(super) error: Option<String>,
    /// Whether the name box takes the keyboard in the next frame.
    pub(super) focus: bool,
}

/// The room the boxes have: the card's width, whether the preview stands beside the description, and the height of the description and of the preview.
#[derive(Clone, Copy)]
struct Room {
    side_by_side: bool,
    width: f32,
    high: f32,
}

impl ProcessCard {
    /// Draws the captions and the boxes, the preview of the description and the refusal of the name under it; → where each is, for a test.
    fn boxes(&mut self, ui: &mut Ui, t: &Tokens, room: Room) -> Vec<(String, Rect)> {
        let width = room.width;
        let font = || theme::font(size::LABEL);
        let mut seen = Vec::with_capacity(BOXES.len() + 1);
        for (draft, &(key, words, most)) in self.drafts.iter_mut().zip(&BOXES) {
            let caption = ui.label(RichText::new(text(words)).font(font()).color(t.text));
            let (edit, shown) = if key == "description" {
                description_row(ui, t, draft, most, &mut self.preview, room, &mut seen)
            } else {
                let edit = ui.add(TextEdit::singleline(draft).desired_width(width).char_limit(most).font(font()));
                let shown = edit.rect;
                (edit, shown)
            };
            let edit = edit.labelled_by(caption.id);
            if key == "name" && std::mem::take(&mut self.focus) {
                edit.request_focus();
            }
            if edit.changed() {
                self.error = None;
                if key == "name" {
                    self.name_error = None;
                }
            }
            seen.push((format!("processprops.{key}"), shown));
            if key == "name"
                && let Some(why) = &self.name_error
            {
                let said = ui.add(egui::Label::new(RichText::new(why).font(font()).color(t.notice_text)).wrap());
                seen.push(("processprops.nameError".to_owned(), said.rect));
            }
            ui.add_space(4.0);
        }
        seen
    }
}

impl DiacraftApp {
    /// Draws the card, writes it on OK and takes it away on Cancel and Escape.
    pub(crate) fn process_properties_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.ui.process_card.take() else { return };
        if card.generation != self.ui.generation {
            return;
        }
        let window = crate::dialog_room(ctx);
        let room = room_of(window.width(), window.height());
        let (mut ok, mut cancel) = (false, false);
        let mut seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("process_properties_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(room.width);
            ui.label(RichText::new(tl!("Process Properties")).font(theme::font(size::TAB + 1.0)).color(t.text));
            seen = card.boxes(ui, &t, room);
            if let Some(error) = &card.error {
                ui.add(egui::Label::new(RichText::new(error).color(t.notice_text)).wrap());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "process_properties", None);
                let button = |words| egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
                let save = ui.add(button(tl!("OK")));
                let close = ui.add(button(tl!("Cancel")));
                seen.push(("processprops.ok".to_owned(), save.rect));
                seen.push(("processprops.cancel".to_owned(), close.rect));
                (ok, cancel) = (save.clicked(), close.clicked());
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in seen {
            self.note(name, rect, true);
        }
        if cancel || crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            return;
        }
        // A box of one line gives up the keyboard on Enter, so that OK takes it; the description keeps it for a new line.
        let ok = ok || crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        if ok && self.write_process_card(&mut card) {
            return;
        }
        self.ui.process_card = Some(card);
    }
}

/// What the card gets of a window of `width` by `height` points: the captions, the three lines and the buttons take the rest.
fn room_of(width: f32, height: f32) -> Room {
    let side_by_side = width >= SIDE_BY_SIDE_FROM;
    let card = (width - 60.0).clamp(200.0, if side_by_side { 760.0 } else { 460.0 });
    let high = if side_by_side { (height - 330.0).clamp(60.0, 240.0) } else { ((height - 360.0) / 2.0).clamp(40.0, 200.0) };
    Room { side_by_side, width: card, high }
}

/// The box of the description and its preview, which follows the typing, beside the box or below it. → the box, and the part of it that shows.
fn description_row(
    ui: &mut Ui,
    t: &Tokens,
    draft: &mut String,
    most: usize,
    preview: &mut Preview,
    room: Room,
    seen: &mut Vec<(String, Rect)>,
) -> (Response, Rect) {
    if !room.side_by_side {
        let edit = lines_box(ui, draft, most, vec2(room.width, room.high));
        preview.follow(draft);
        preview.show(ui, t, "processprops", room.high, seen);
        return edit;
    }
    let half = (room.width - 10.0) / 2.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let edit = ui.vertical(|ui| {
            ui.set_width(half);
            lines_box(ui, draft, most, vec2(half, room.high))
        });
        ui.vertical(|ui| {
            ui.set_width(half);
            preview.follow(draft);
            preview.show(ui, t, "processprops", room.high, seen);
        });
        edit.inner
    })
    .inner
}

/// A box of several lines that scrolls inside `room`, so that the buttons stay in the window. → the box, and the part of it that shows.
fn lines_box(ui: &mut Ui, text: &mut String, most: usize, room: egui::Vec2) -> (Response, Rect) {
    let scrolled = crate::card_scroll(room.y).id_salt("process_description").auto_shrink([false, true]).show(ui, |ui| {
        ui.add(TextEdit::multiline(text).desired_rows(4).desired_width(room.x).min_size(room).char_limit(most).font(theme::font(size::LABEL)))
    });
    let shown = scrolled.inner.rect.intersect(scrolled.inner_rect);
    (scrolled.inner, shown)
}
