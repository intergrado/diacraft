//! The rows of the Behavior dialog's tabs: headings, boxes that tick and round choices, each named for the tests and greyed with a tip when it cannot be used.

use std::sync::Arc;

use diacraft_i18n::tl;
use egui::{Color32, CornerRadius, Galley, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::json;

use super::{BehaviorDialog, Seen};
use crate::features::format::Pressed;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{BoxMark, paint_check_box};

/// The height of a box's row, in points, and where its words begin in it.
const ROW_H: f32 = 24.0;
const WORDS_AT: f32 = 26.0;

/// A heading of a group of boxes.
pub(crate) fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
}

/// Says under a list that the shapes selected do not agree on it.
pub(super) fn mixed_note(ui: &mut Ui, t: &Tokens, dialog: &BehaviorDialog, key: &str) {
    if dialog.live(key) && dialog.chosen(key).is_none() {
        differ_note(ui, t);
    }
}

/// The line under a choice that the shapes selected do not agree on.
pub(super) fn differ_note(ui: &mut Ui, t: &Tokens) {
    ui.label(RichText::new(tl!("The shapes selected differ.")).font(theme::font(size::LABEL)).color(t.text_dim));
}

/// The box of `key`, greyed with `why` when given: a press ticks a clear or mixed box and clears a ticked one.
pub(super) fn tick_box(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, (key, label): (&str, &str), why: Option<&str>, seen: &mut Seen) {
    let state = dialog.tick(key);
    if tick_row(ui, t, label, state, why, format!("behavior.box.{key}"), seen)
        && let Some(slot) = dialog.draft_slot(key)
    {
        *slot = json!(state != Pressed::On);
    }
}

/// The round choice `word` of the list `key`, greyed with `why` when given.
pub(super) fn radio(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut BehaviorDialog,
    (key, word, label): (&str, &str, &str),
    why: Option<&str>,
    seen: &mut Seen,
) {
    let on = dialog.chosen(key).as_deref() == Some(word);
    if radio_row(ui, t, label, on, why, format!("behavior.choice.{key}.{word}"), seen)
        && let Some(slot) = dialog.draft_slot(key)
    {
        *slot = json!(word);
    }
}

/// A box with three states, as wide as its column: ticked, clear, or mixed (a dash); greyed with `tip` when it is not live. → whether it was pressed.
pub(crate) fn tick_row(ui: &mut Ui, t: &Tokens, label: &str, state: Pressed, tip: Option<&str>, key: String, seen: &mut Seen) -> bool {
    let enabled = tip.is_none();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let colour = if enabled { t.text } else { t.text_dim };
    let (width, words) = wrapped(ui, label, colour);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, row_height(&words)), sense);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, state == Pressed::On, label));
    let painter = ui.painter_at(rect);
    if enabled && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0));
    let fill = if state == Pressed::On && enabled { t.accent } else { t.input_fill };
    let mark = match state {
        Pressed::On => BoxMark::Tick(if enabled { t.accent_text } else { t.text_dim }),
        Pressed::Part => BoxMark::Dash(Stroke::new(2.0, t.text_dim)),
        Pressed::Off => BoxMark::Clear,
    };
    paint_check_box(&painter, b, fill, t.input_border, mark);
    painter.galley(egui::pos2(rect.left() + WORDS_AT, rect.center().y - words.size().y / 2.0), words, colour);
    seen.push((key, rect, enabled));
    let resp = match tip {
        Some(words) => resp.on_hover_text(words),
        None => resp,
    };
    enabled && resp.clicked()
}

/// A round choice, as wide as its column: marked or not; greyed with `tip` when it is not live. → whether it was pressed.
pub(crate) fn radio_row(ui: &mut Ui, t: &Tokens, label: &str, on: bool, tip: Option<&str>, key: String, seen: &mut Seen) -> bool {
    let enabled = tip.is_none();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let colour = if enabled { t.text } else { t.text_dim };
    let (width, words) = wrapped(ui, label, colour);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, row_height(&words)), sense);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, label));
    let painter = ui.painter_at(rect);
    if enabled && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let centre = egui::pos2(rect.left() + 11.0, rect.center().y);
    painter.circle(centre, 7.0, t.input_fill, Stroke::new(1.0, t.input_border));
    if on {
        painter.circle_filled(centre, 3.5, if enabled { t.accent } else { t.text_dim });
    }
    painter.galley(egui::pos2(rect.left() + WORDS_AT, rect.center().y - words.size().y / 2.0), words, colour);
    seen.push((key, rect, enabled));
    let resp = match tip {
        Some(words) => resp.on_hover_text(words),
        None => resp,
    };
    enabled && resp.clicked()
}

/// The width a row takes and its words, wrapped to it, so that a long caption is never cut.
fn wrapped(ui: &Ui, label: &str, colour: Color32) -> (f32, Arc<Galley>) {
    let width = ui.available_width().max(60.0);
    let words = ui.painter().layout(label.to_owned(), theme::font(size::LABEL), colour, width - WORDS_AT);
    (width, words)
}

/// The height of the row of `words`: one line is the common height.
fn row_height(words: &Galley) -> f32 {
    (words.size().y + 4.0).max(ROW_H)
}
