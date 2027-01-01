//! One list of the page: the rows in view, each with its picture and name, the row chosen, and the pointer and keys that move and take it.

use egui::{Align2, CornerRadius, Event, EventFilter, Id, Key, Modifiers, Rect, Response, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::keys::{LIST_KEYS, moved, next_starting};
use super::offered::Offered;
use crate::backstage::options_dialog::ROW_H;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::elided;
use crate::window::icons;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{room_of_rows, rows_in_view};

/// The rows a list shows, and its height.
const ROWS: usize = 8;
const HEIGHT: f32 = 8.0 * ROW_H;

/// The keys a list keeps while it has the keyboard.
const KEEP: EventFilter = EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: false };

/// The side of a row's picture, and where its name starts, in points from the row's left.
const PICTURE: f32 = 16.0;
const NAME_AT: f32 = 26.0;

/// A list as it is now.
pub(super) struct ListView<'a> {
    /// The name of the list's own element, and the start of the names of its rows' elements.
    pub(super) element: &'static str,
    pub(super) prefix: &'static str,
    /// The name assistive technology calls the list.
    pub(super) label: &'a str,
    pub(super) rows: &'a [Offered],
    pub(super) chosen: Option<usize>,
    /// Whether the row chosen is scrolled into view.
    pub(super) reveal: bool,
}

/// What the pointer or the keys asked of a list.
#[derive(Default)]
pub(super) struct Asked {
    /// The row chosen now, when it was chosen in this frame.
    pub(super) chosen: Option<usize>,
    /// A double-click or Enter on the row chosen: it is to be taken.
    pub(super) taken: bool,
}

/// The list `view`. **It is one stop of Tab's order**: the rows are clicked and take no focus, and the list does.
pub(super) fn command_list(ui: &mut Ui, t: &Tokens, view: &ListView<'_>, seen: &mut Vec<(String, Rect, bool)>) -> Asked {
    let keys_id = Id::unique(("options_qat_list", view.element));
    let mut asked = Asked::default();
    if ui.memory(|m| m.has_focus(keys_id)) {
        read_keys(ui, view, &mut asked);
    }
    let reveal = asked.chosen.or_else(|| view.chosen.filter(|_| view.reveal));
    let area = ScrollArea::vertical().id_salt(view.element).auto_shrink([false, false]).min_scrolled_height(HEIGHT).max_height(HEIGHT);
    let out = area.show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        if let Some(at) = reveal {
            reveal_row(ui, at);
        }
        let shown = rows_in_view(ui, ROW_H, view.rows.len());
        room_of_rows(ui, ROW_H, shown.start);
        for at in shown.clone() {
            let Some(row) = view.rows.get(at) else { continue };
            let resp = list_row(ui, t, row, asked.chosen.or(view.chosen) == Some(at));
            seen.push((format!("{}{}", view.prefix, row.entry.id), resp.rect, true));
            if resp.clicked() {
                asked.chosen = Some(at);
                ui.memory_mut(|m| m.request_focus_with_filter(keys_id, KEEP));
            }
            // egui counts a double-click that closely follows another click as a third click: either takes the row.
            if resp.double_clicked() || resp.triple_clicked() {
                asked.chosen = Some(at);
                asked.taken = true;
            }
        }
        room_of_rows(ui, ROW_H, view.rows.len().saturating_sub(shown.end));
    });
    seen.push((view.element.to_owned(), out.inner_rect, true));
    list_focus(ui, t, view.label, out.inner_rect, keys_id);
    asked
}

/// The keys of the list that has the keyboard: the arrows, Home, End and the page keys, a letter, and Enter.
fn read_keys(ui: &mut Ui, view: &ListView<'_>, asked: &mut Asked) {
    for key in LIST_KEYS {
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key))
            && let Some(to) = moved(key, asked.chosen.or(view.chosen), view.rows.len(), ROWS)
        {
            asked.chosen = Some(to);
        }
    }
    let typed: Vec<String> = ui.input(|i| {
        i.events
            .iter()
            .filter_map(|event| match event {
                Event::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect()
    });
    if !typed.is_empty() {
        let names: Vec<&str> = view.rows.iter().map(|row| row.name).collect();
        for letter in typed {
            if let Some(to) = next_starting(&names, asked.chosen.or(view.chosen), &letter) {
                asked.chosen = Some(to);
            }
        }
    }
    if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        asked.chosen = asked.chosen.or(view.chosen);
        asked.taken = true;
    }
}

/// One row: its ground, picture and name, and the tip that says where the command stands.
fn list_row(ui: &mut Ui, t: &Tokens, row: &Offered, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), Sense::CLICK);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, row.name));
    let painter = ui.painter_at(rect);
    if on {
        painter.rect_filled(rect, CornerRadius::same(3), t.accent_soft);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    let picture = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(PICTURE, PICTURE));
    paint_picture(&painter, t, row, picture);
    let font = theme::font(size::LABEL);
    let name = elided(ui, row.name, &font, rect.width() - NAME_AT - 4.0);
    painter.text(pos2(rect.left() + NAME_AT, rect.center().y), Align2::LEFT_CENTER, name, font, t.text);
    resp.screen_tip(row.tip.as_str())
}

/// The picture of the command's control; a command with none has the first letter of its name in a frame.
fn paint_picture(painter: &egui::Painter, t: &Tokens, row: &Offered, rect: Rect) {
    if let Some(icon) = row.entry.picture() {
        icons::paint(painter, rect, icon, t, true);
        return;
    }
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, t.text), StrokeKind::Inside);
    let letter: String = row.name.chars().take(1).collect();
    painter.text(rect.center(), Align2::CENTER_CENTER, letter, theme::font(size::BAR), t.text);
}

/// Scrolls so that row `at` of the list is in view.
#[expect(clippy::cast_precision_loss, reason = "a row of a list of some hundred commands")]
fn reveal_row(ui: &mut Ui, at: usize) {
    let top = ui.cursor().top() + at as f32 * ROW_H;
    let row = Rect::from_min_size(pos2(ui.cursor().left(), top), vec2(ROW_H, ROW_H));
    ui.scroll_to_rect_animation(row, None, egui::style::ScrollAnimation::none());
}

/// The focus of the list, over its `rect`: a ring shows it, and the arrows stay with it.
fn list_focus(ui: &mut Ui, t: &Tokens, label: &str, rect: Rect, keys_id: Id) {
    let list = ui.interact(rect, keys_id, Sense::focusable_noninteractive());
    list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListBox, true, label));
    if list.has_focus() {
        // Without this egui would move the focus away with the arrows that move the choice.
        ui.memory_mut(|m| m.set_focus_lock_filter(keys_id, KEEP));
        ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
}
