//! The two drop-down lists of the Symbol dialog: **Font**, with a box that narrows it by name, and **Subset**.

use diacraft_i18n::tl;
use egui::{
    Align2, Id, Key, Modifiers, Popup, PopupCloseBehavior, Rect, Response, RichText, ScrollArea, Sense, Shape, Stroke, TextEdit, Ui, pos2, vec2,
};

use super::SETS;
use super::dialog::SymbolDialog;
use super::face::FaceData;
use super::subset::Subset;
use crate::insert::links::{ROW_H, list_row};
use crate::window::theme::{self, Tokens, size};

/// The width of an open list, in points.
const LIST_WIDTH: f32 = 240.0;
/// The most height of the rows of an open list, in points.
const LIST_HEIGHT: f32 = 240.0;
/// Under this width of the dialog the two lists stand one over the other.
const NARROW: f32 = 420.0;
/// The space between the two lists side by side.
const GAP: f32 = 12.0;

/// A row of the list of subsets.
#[derive(Clone, Copy)]
enum Row {
    Heading(&'static str),
    Entry(Subset),
    Loading,
}

/// The two lists over the grid, side by side, or stacked in a narrow dialog.
pub(super) fn pick_lists(
    ui: &mut Ui,
    t: &Tokens,
    width: f32,
    dialog: &mut SymbolDialog,
    families: Option<&[String]>,
    data: Option<&FaceData>,
    seen: &mut Vec<(String, Rect, bool)>,
) {
    let narrow = width < NARROW;
    let each = if narrow { width } else { (width - GAP) / 2.0 };
    let mut both = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        font_list(ui, t, each, dialog, families, seen);
        subset_list(ui, t, each, dialog, data, seen);
    };
    if narrow {
        ui.vertical(&mut both);
    } else {
        ui.horizontal(&mut both);
    }
}

/// A button that shows what is chosen and opens a list, `width` points wide with its caption.
fn drop_button(ui: &mut Ui, t: &Tokens, width: f32, caption: &str, value: &str, key: &str, seen: &mut Vec<(String, Rect, bool)>) -> Response {
    const CAPTION: f32 = 52.0;
    let button = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let text = |words: &str| RichText::new(words).font(theme::font(size::LABEL));
            ui.add_sized(vec2(CAPTION, 24.0), egui::Label::new(text(caption).color(t.text_dim)).truncate());
            let wide = (width - CAPTION - 4.0).max(60.0);
            // The blank at the right is the room of the triangle painted over the button.
            let button = egui::Button::new(text(value).color(t.text)).right_text("     ").truncate().min_size(vec2(wide, 24.0));
            let button = ui.add_sized(vec2(wide, 24.0), button);
            let at = pos2(button.rect.right() - 10.0, button.rect.center().y);
            ui.painter().add(Shape::convex_polygon(vec![at + vec2(-4.0, -2.0), at + vec2(4.0, -2.0), at + vec2(0.0, 3.0)], t.text, Stroke::NONE));
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("{caption} {value}")));
            button
        })
        .inner;
    seen.push((key.to_owned(), button.rect, true));
    button
}

/// The frames of an open list in which it takes the keyboard and scrolls to the row chosen.
fn opening(ui: &Ui, dialog: &mut SymbolDialog) -> (bool, bool) {
    let now = ui.ctx().cumulative_pass_nr();
    let opened = now.saturating_sub(std::mem::replace(&mut dialog.list_seen, now)) > 2;
    if opened {
        dialog.list_opened = now;
    }
    (opened, now.saturating_sub(dialog.list_opened) <= 2)
}

/// The list of fonts.
fn font_list(ui: &mut Ui, t: &Tokens, width: f32, dialog: &mut SymbolDialog, families: Option<&[String]>, seen: &mut Vec<(String, Rect, bool)>) {
    let id = Id::unique("symbol_font_popup");
    let button = drop_button(ui, t, width, tl!("Font"), &dialog.family, "symbol.font", seen);
    if button.clicked() && !Popup::is_id_open(ui.ctx(), id) {
        dialog.filter.clear();
        dialog.list_seen = 0;
    }
    let popup = Popup::from_toggle_button_response(&button).id(id).close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    let picked = popup.show(|ui| font_rows(ui, t, dialog, families, seen)).and_then(|shown| shown.inner);
    if let Some(name) = picked {
        dialog.set_family(&name);
        Popup::close_id(ui.ctx(), id);
    }
}

/// The inside of the open list of fonts. → the family picked.
fn font_rows(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut SymbolDialog,
    families: Option<&[String]>,
    seen: &mut Vec<(String, Rect, bool)>,
) -> Option<String> {
    let (opened, fresh) = opening(ui, dialog);
    ui.set_width(LIST_WIDTH);
    let edit = TextEdit::singleline(&mut dialog.filter).hint_text(tl!("Find a font")).desired_width(LIST_WIDTH - 8.0);
    let edit = ui.add(edit.font(theme::font(size::LABEL)));
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Find a font")));
    seen.push(("symbol.font.filter".to_owned(), edit.rect, true));
    if opened {
        edit.request_focus();
    }
    // Taken here, so that the Enter that picks a font is not the dialog's Insert.
    let enter = edit.lost_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    let Some(all) = families else {
        ui.label(RichText::new(tl!("Loading fonts")).font(theme::font(size::LABEL)).color(t.text_dim));
        return None;
    };
    let needle = dialog.filter.trim().to_lowercase();
    let shown: Vec<&String> = all.iter().filter(|name| needle.is_empty() || name.to_lowercase().contains(&needle)).collect();
    if shown.is_empty() {
        ui.label(RichText::new(tl!("No font has that in its name")).font(theme::font(size::LABEL)).color(t.text_dim));
        return None;
    }
    let mut picked = enter.then(|| shown.first().map(|name| (*name).clone())).flatten();
    let current = shown.iter().position(|name| name.to_lowercase() == dialog.family.to_lowercase());
    list_area(ui, "symbol_font_list", shown.len(), fresh.then_some(current).flatten(), |ui, at| {
        let Some(name) = shown.get(at) else { return };
        if list_row(ui, t, name, current == Some(at), format!("symbol.font.item.{name}"), seen) {
            picked = Some((*name).clone());
        }
    });
    picked
}

/// The rows of a list, those in view alone; `reveal` is a row to scroll to.
fn list_area(ui: &mut Ui, salt: &str, rows: usize, reveal: Option<usize>, mut row: impl FnMut(&mut Ui, usize)) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let height = (rows as f32 * ROW_H).clamp(ROW_H, LIST_HEIGHT);
    let mut area = ScrollArea::vertical().id_salt(salt).min_scrolled_height(height).max_height(height).auto_shrink([false, false]);
    if let Some(at) = reveal {
        let offset = at.saturating_sub(3) as f32 * ROW_H;
        area = area.vertical_scroll_offset(offset);
    }
    area.show_rows(ui, ROW_H, rows, |ui, range| {
        for at in range {
            row(ui, at);
        }
    });
}

/// The list of subsets: the six sets under **Sets**, then the blocks the face has a character in under **Unicode blocks**.
fn subset_list(ui: &mut Ui, t: &Tokens, width: f32, dialog: &mut SymbolDialog, data: Option<&FaceData>, seen: &mut Vec<(String, Rect, bool)>) {
    let id = Id::unique("symbol_subset_popup");
    let button = drop_button(ui, t, width, tl!("Subset"), dialog.subset.shown(), "symbol.subset", seen);
    if button.clicked() && !Popup::is_id_open(ui.ctx(), id) {
        dialog.list_seen = 0;
    }
    let popup = Popup::from_toggle_button_response(&button).id(id).close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    let picked = popup.show(|ui| subset_rows(ui, t, dialog, data, seen)).and_then(|shown| shown.inner);
    if let Some(subset) = picked {
        dialog.show(subset);
        Popup::close_id(ui.ctx(), id);
    }
}

/// The inside of the open list of subsets. → the subset picked.
fn subset_rows(ui: &mut Ui, t: &Tokens, dialog: &mut SymbolDialog, data: Option<&FaceData>, seen: &mut Vec<(String, Rect, bool)>) -> Option<Subset> {
    let (_, fresh) = opening(ui, dialog);
    ui.set_width(LIST_WIDTH);
    let mut rows = vec![Row::Heading(tl!("Sets"))];
    rows.extend((0..SETS.len()).map(|at| Row::Entry(Subset::Set(at))));
    rows.push(Row::Heading(tl!("Unicode blocks")));
    match data {
        Some(data) => rows.extend(data.blocks().map(|at| Row::Entry(Subset::Block(at)))),
        None => rows.push(Row::Loading),
    }
    let current = rows.iter().position(|row| matches!(row, Row::Entry(subset) if *subset == dialog.subset));
    let mut picked = None;
    list_area(ui, "symbol_subset_list", rows.len(), fresh.then_some(current).flatten(), |ui, at| match rows.get(at) {
        Some(Row::Heading(words)) => caption_row(ui, t, words),
        Some(Row::Entry(subset)) => {
            if list_row(ui, t, subset.shown(), *subset == dialog.subset, subset.element(), seen) {
                picked = Some(*subset);
            }
        }
        Some(Row::Loading) => caption_row(ui, t, tl!("Loading fonts")),
        None => {}
    });
    picked
}

/// A row of a list that cannot be chosen: a heading, as tall as the rows it stands among.
fn caption_row(ui: &mut Ui, t: &Tokens, words: &str) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
    let at = pos2(rect.left() + 2.0, rect.center().y);
    ui.painter().text(at, Align2::LEFT_CENTER, words, theme::font(size::LABEL), t.text_dim);
}
