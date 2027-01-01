//! The tab **Special Characters** of the Symbol dialog: eighteen dashes, spaces and signs by name, each with its code, in a list
//! of three columns that is one stop of Tab's order.

use diacraft_i18n::{context_text, n_, nc_, tl};
use egui::style::ScrollAnimation;
use egui::{Align2, CornerRadius, Id, Modifiers, Popup, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::code::hex;
use super::dialog::SymbolDialog;
use super::grid::KEEP;
use super::keys::{GRID_KEYS, LIST_ID, moved};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::is_double_click;

/// The characters of the list, in its order, with their names; the names are words of the catalogue.
pub(super) const SPECIAL_CHARACTERS: [(char, &str); 18] = [
    ('\u{2014}', n_!("Em dash")),
    ('\u{2013}', n_!("En dash")),
    ('\u{2011}', n_!("Nonbreaking hyphen")),
    ('\u{ad}', n_!("Optional hyphen")),
    ('\u{2003}', n_!("Em space")),
    ('\u{2002}', n_!("En space")),
    ('\u{2009}', n_!("Thin space")),
    ('\u{a0}', n_!("Nonbreaking space")),
    ('\u{2026}', n_!("Ellipsis")),
    ('\u{2018}', n_!("Opening single quotation mark")),
    ('\u{2019}', n_!("Closing single quotation mark")),
    ('\u{201c}', n_!("Opening double quotation mark")),
    ('\u{201d}', n_!("Closing double quotation mark")),
    ('\u{a9}', n_!("Copyright")),
    ('\u{ae}', n_!("Registered")),
    ('\u{2122}', n_!("Trade mark")),
    ('\u{a7}', n_!("Section")),
    ('\u{b6}', nc_!("dialog.symbol", "Paragraph")),
];

/// The height of a row, in points.
const ROW: f32 = 22.0;
/// Where the name and the code start in a row, from its left edge, the code from its right.
const NAME_AT: f32 = 40.0;
const CODE_AT: f32 = 56.0;
/// The box that stands for a character that shows nothing, in points.
const BLANK: egui::Vec2 = vec2(10.0, 14.0);

/// Whether `c` shows nothing of its own, so that a box stands for it where it is drawn: a space and the optional hyphen.
pub(super) fn shows_nothing(c: char) -> bool {
    c.is_whitespace() || c == '\u{ad}'
}

/// A thin box in the middle of `place`.
pub(super) fn blank_box(ui: &Ui, t: &Tokens, place: Rect) {
    let rect = Rect::from_center_size(place.center(), BLANK);
    ui.painter().rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, t.text_dim), StrokeKind::Inside);
}

/// The list, `height` points high. → whether a row was double-clicked to insert it.
pub(super) fn special_list(ui: &mut Ui, t: &Tokens, height: f32, dialog: &mut SymbolDialog, seen: &mut Vec<(String, Rect, bool)>) -> bool {
    let keys_id = Id::unique(LIST_ID);
    list_keys(ui, dialog, (height / ROW) as usize, keys_id);
    let reveal = std::mem::take(&mut dialog.reveal).then_some(dialog.special).flatten();
    let mut insert = false;
    let area = ScrollArea::vertical().id_salt("symbol_special").auto_shrink([false, false]);
    let out = area.min_scrolled_height(height).max_height(height).show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        if let Some(at) = reveal {
            let top = ui.cursor().top() + at as f32 * ROW;
            let row = Rect::from_min_size(pos2(ui.cursor().left(), top), vec2(ROW, ROW));
            ui.scroll_to_rect_animation(row, None, ScrollAnimation::none());
        }
        for (at, &(c, name)) in SPECIAL_CHARACTERS.iter().enumerate() {
            insert |= special_row(ui, t, (at, c, name), keys_id, dialog, seen);
        }
    });
    list_focus(ui, t, dialog, out.inner_rect, keys_id);
    insert
}

/// One row: the character, its name and its code. → whether it was double-clicked.
fn special_row(
    ui: &mut Ui,
    t: &Tokens,
    row: (usize, char, &'static str),
    keys_id: Id,
    dialog: &mut SymbolDialog,
    seen: &mut Vec<(String, Rect, bool)>,
) -> bool {
    let (at, c, name) = row;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let resp = ui.interact(rect, Id::unique(("symbol_special", at)), Sense::CLICK | Sense::DRAG);
    let on = dialog.special == Some(at);
    let (name, code) = (context_text("dialog.symbol", name), hex(u32::from(c)));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, format!("{name} {code}")));
    if on {
        ui.painter().rect_filled(rect, CornerRadius::same(3), t.accent_soft);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    let (font, ink) = (theme::font(size::LABEL), t.text);
    let glyph = Rect::from_min_size(rect.min, vec2(NAME_AT, ROW));
    if shows_nothing(c) {
        blank_box(ui, t, glyph);
    } else {
        ui.painter().text(glyph.center(), Align2::CENTER_CENTER, c, font.clone(), ink);
    }
    ui.painter().text(pos2(rect.left() + NAME_AT, rect.center().y), Align2::LEFT_CENTER, name, font.clone(), ink);
    ui.painter().text(pos2(rect.right() - CODE_AT, rect.center().y), Align2::LEFT_CENTER, &code, font, t.text_dim);
    if ui.clip_rect().intersects(rect) {
        seen.push((format!("symbol.special.{code}"), rect, true));
    }
    if resp.clicked() {
        dialog.choose_special(at);
        ui.memory_mut(|m| m.request_focus_with_filter(keys_id, KEEP));
    }
    is_double_click(&resp)
}

/// The list's place in Tab's order, which takes the keyboard when the tab comes to the front.
fn list_focus(ui: &mut Ui, t: &Tokens, dialog: &mut SymbolDialog, rect: Rect, keys_id: Id) {
    let list = ui.interact(rect, keys_id, Sense::focusable_noninteractive());
    list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListBox, true, tl!("Special Characters")));
    if std::mem::take(&mut dialog.take_keyboard) {
        ui.memory_mut(|m| m.request_focus_with_filter(keys_id, KEEP));
    }
    if ui.memory(|m| m.has_focus(keys_id)) {
        ui.memory_mut(|m| m.set_focus_lock_filter(keys_id, KEEP));
        ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
}

/// Moves the row chosen with Up, Down, Home and End, while the list or nothing has the keyboard and no list is open. `page` is the rows in view.
fn list_keys(ui: &mut Ui, dialog: &mut SymbolDialog, page: usize, keys_id: Id) {
    let focus = ui.memory(|m| m.focused());
    if focus.is_some_and(|id| id != keys_id) || Popup::is_any_open(ui.ctx()) {
        return;
    }
    for key in GRID_KEYS {
        if !ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
            continue;
        }
        if let Some(at) = moved(key, dialog.special, SPECIAL_CHARACTERS.len(), 1, page) {
            dialog.choose_special(at);
            dialog.reveal = true;
        }
    }
}
