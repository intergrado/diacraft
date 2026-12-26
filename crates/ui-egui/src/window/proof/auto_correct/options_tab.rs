//! The AutoCorrect tab: the boxes of the rules of capitals, Replace text as you type, the replacement list of a language and Exceptions.

use diacraft_engine::{MAX_REPLACEMENT_CHARS, MAX_TYPED_CHARS};
use diacraft_i18n::{reason, tl};
use egui::{Align2, Key, Modifiers, Ui, pos2, vec2};

use super::format_tab::check_box;
use super::pairs::Pairs;
use super::window::{ROW_H, Seen, button, list_frame, rows_down, words};
use super::{Action, AutoCorrectDialog, BOXES, FIRST_TAB_BOXES};
use crate::window::theme::{self, Tokens, size};

/// The part of the width the typed text takes, the replacement the rest.
const TYPED_PART: f32 = 0.35;

pub(super) fn show(ui: &mut Ui, t: &Tokens, dialog: &mut AutoCorrectDialog, screen_h: f32, seen: &mut Seen, action: &mut Option<Action>) {
    for (n, (key, text)) in BOXES.iter().enumerate().take(FIRST_TAB_BOXES) {
        check_box(ui, t, dialog, n, key, text, seen);
    }
    ui.add_space(6.0);
    language_row(ui, t, dialog, seen, action);
    pair_boxes(ui, t, dialog, seen);
    pair_rows(ui, t, dialog, (screen_h - 440.0).clamp(ROW_H * 3.0, ROW_H * 8.0), seen);
    pair_buttons(ui, dialog, seen);
    if let Some(why) = dialog.lists.get(&dialog.language).and_then(Pairs::problem) {
        let said = ui.add(egui::Label::new(words(&reason(why), t).color(t.notice_text)).wrap());
        seen.push(("autocorrect.list_error".to_owned(), said.rect, true));
    }
    ui.add_space(4.0);
    if button(ui, "autocorrect.exceptions", tl!("Exceptions..."), true, seen).clicked() {
        *action = Some(Action::Exceptions);
    }
}

/// Which language's list is shown.
fn language_row(ui: &mut Ui, t: &Tokens, dialog: &AutoCorrectDialog, seen: &mut Seen, action: &mut Option<Action>) {
    let name = dialog.languages.iter().find(|(tag, _)| *tag == dialog.language).map_or_else(|| dialog.language.clone(), |(_, name)| name.clone());
    ui.horizontal(|ui| {
        ui.label(words(tl!("Language"), t));
        let combo = egui::ComboBox::from_id_salt("autocorrect_language").selected_text(words(&name, t)).height(220.0).show_ui(ui, |ui| {
            for (tag, other) in &dialog.languages {
                if ui.selectable_label(*tag == dialog.language, words(other, t)).clicked() && *tag != dialog.language {
                    *action = Some(Action::Language(tag.clone()));
                }
            }
        });
        combo.response.widget_info(|| egui::WidgetInfo {
            current_text_value: Some(name.clone()),
            ..egui::WidgetInfo::labeled(egui::Role::ComboBox, true, tl!("Language"))
        });
        seen.push(("autocorrect.language".to_owned(), combo.response.rect, true));
    });
}

/// A box of typed text `width` points wide and `limit` characters long, under its caption, which is its name too.
fn text_box(
    ui: &mut Ui,
    t: &Tokens,
    (name, caption): (&str, &str),
    text: &mut String,
    (width, limit): (f32, usize),
    seen: &mut Seen,
) -> egui::Response {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(words(caption, t));
        let edit = ui.add(egui::TextEdit::singleline(text).desired_width(width).char_limit(limit).font(theme::font(size::LABEL)));
        let typed = text.clone();
        edit.widget_info(|| egui::WidgetInfo {
            current_text_value: Some(typed.clone()),
            ..egui::WidgetInfo::labeled(egui::Role::TextInput, true, caption)
        });
        seen.push((name.to_owned(), edit.rect, true));
        edit
    })
    .inner
}

/// Replace and With. Typing in Replace scrolls the list to its row, and Enter in With presses Add.
fn pair_boxes(ui: &mut Ui, t: &Tokens, dialog: &mut AutoCorrectDialog, seen: &mut Seen) {
    let width = ui.available_width() - ui.spacing().item_spacing.x;
    let typed_width = width * TYPED_PART;
    let (replaced, entered) = ui
        .horizontal(|ui| {
            // i18n: The caption of the box of typed text, and the button that puts a new replacement in place of the one that text has.
            let replace = text_box(ui, t, ("autocorrect.replace", tl!("Replace")), &mut dialog.replace, (typed_width, MAX_TYPED_CHARS), seen);
            // i18n: The caption of the box holding what the typed text becomes.
            let with = text_box(ui, t, ("autocorrect.with", tl!("With")), &mut dialog.with, (width - typed_width, MAX_REPLACEMENT_CHARS), seen);
            (replace.changed(), with.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
        })
        .inner;
    if replaced {
        dialog.reveal_typed();
    }
    if entered {
        dialog.add();
    }
}

/// The pairs, the rows on view only. A click on one puts it in the two boxes, and Delete on it takes it out.
fn pair_rows(ui: &mut Ui, t: &Tokens, dialog: &mut AutoCorrectDialog, height: f32, seen: &mut Seen) {
    let reveal = dialog.reveal.take();
    let Some(pairs) = dialog.lists.get(&dialog.language) else { return };
    let rows = pairs.rows();
    let (mut picked, mut gone) = (None, None);
    list_frame(t).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut area = egui::ScrollArea::vertical().id_salt(("autocorrect_pairs", &dialog.language)).max_height(height).min_scrolled_height(height);
        if let Some(at) = reveal {
            let middle = rows_down(at) - (height - ROW_H) / 2.0;
            area = area.vertical_scroll_offset(middle.clamp(0.0, (rows_down(rows.len()) - height).max(0.0)));
        }
        area.auto_shrink([false, false]).show_rows(ui, ROW_H, rows.len(), |ui, range| {
            for n in range {
                let Some((typed, replacement)) = rows.get(n) else { continue };
                let row = pair_row(ui, t, typed, replacement, *typed == dialog.replace);
                seen.push((format!("autocorrect.row.{n}"), row.rect, true));
                if row.clicked() {
                    picked = Some(n);
                    row.request_focus();
                }
                if row.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete)) {
                    gone = Some(typed.clone());
                }
            }
        });
    });
    if let Some(at) = picked {
        dialog.pick(at);
    }
    if let Some(typed) = gone {
        dialog.delete(&typed);
    }
}

/// One pair: the typed text in the first column and its replacement in the second. A line end or a tab of a replacement shows as a pilcrow.
fn pair_row(ui: &mut Ui, t: &Tokens, typed: &str, replacement: &str, chosen: bool) -> egui::Response {
    let row = ui.add(egui::Button::selectable(chosen, "").min_size(vec2(ui.available_width(), ROW_H)));
    let spoken = tl!("{typed} is replaced with {replacement}").replace("{typed}", typed).replace("{replacement}", replacement);
    row.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, spoken.clone()));
    let colour = if chosen { ui.style().interact_selectable(&row, true).text_color() } else { t.text };
    let split = row.rect.left() + row.rect.width() * TYPED_PART;
    let shown = replacement.replace(['\n', '\t'], "\u{b6}");
    for (text, from, to) in [(typed, row.rect.left() + 6.0, split - 4.0), (shown.as_str(), split + 4.0, row.rect.right() - 4.0)] {
        let column = egui::Rect::from_x_y_ranges(from..=to, row.rect.y_range()).intersect(ui.clip_rect());
        let at = pos2(from, row.rect.center().y);
        ui.painter().with_clip_rect(column).text(at, Align2::LEFT_CENTER, text, theme::font(size::LABEL), colour);
    }
    row
}

/// Add, which reads Replace for a typed text in the list, and Delete.
fn pair_buttons(ui: &mut Ui, dialog: &mut AutoCorrectDialog, seen: &mut Seen) {
    let Some(pairs) = dialog.lists.get(&dialog.language) else { return };
    let listed = pairs.position(&dialog.replace).is_ok();
    let can_add = pairs.can_add(&dialog.replace, &dialog.with);
    let can_delete = listed && pairs.problem().is_none();
    ui.horizontal(|ui| {
        let label = if listed { tl!("Replace") } else { tl!("Add") };
        if button(ui, "autocorrect.add", label, can_add, seen).clicked() {
            dialog.add();
            // The list is drawn above: it shows the pair on the next frame.
            ui.ctx().request_repaint();
        }
        if button(ui, "autocorrect.delete", tl!("Delete"), can_delete, seen).clicked() {
            let typed = dialog.replace.clone();
            dialog.delete(&typed);
            ui.ctx().request_repaint();
        }
    });
}
