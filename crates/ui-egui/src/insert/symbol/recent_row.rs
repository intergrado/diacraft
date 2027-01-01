//! The row **Recently used symbols** under the code box of the Symbol dialog: up to sixteen cells, a press choosing, a double-click inserting.

use diacraft_i18n::tl;
use egui::{Id, Rect, RichText, Sense, Ui, vec2};

use super::dialog::SymbolDialog;
use super::face::FaceData;
use super::grid::{CELL, KEEP, LETTER, paint_cell, paint_letters};
use super::keys::GRID_ID;
use super::special::{blank_box, shows_nothing};
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::is_double_click;

/// The height of the row and its caption, in points: what it adds to the card.
pub(super) const RECENT_ROOM: f32 = 52.0;

/// The row, when a symbol was used before. → whether a character was double-clicked to insert it.
pub(super) fn recent_row(ui: &mut Ui, t: &Tokens, dialog: &mut SymbolDialog, data: Option<&FaceData>, seen: &mut Vec<(String, Rect, bool)>) -> bool {
    if dialog.recent.is_empty() {
        return false;
    }
    ui.add_space(8.0);
    let words = tl!("Recently used symbols:");
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    let used = dialog.recent.clone();
    let mut insert = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        for (at, &c) in used.iter().enumerate() {
            insert |= recent_cell(ui, t, (at, c), dialog, data, seen);
        }
    });
    insert
}

/// One cell. → whether it was double-clicked.
fn recent_cell(
    ui: &mut Ui,
    t: &Tokens,
    cell: (usize, char),
    dialog: &mut SymbolDialog,
    data: Option<&FaceData>,
    seen: &mut Vec<(String, Rect, bool)>,
) -> bool {
    let (at, c) = cell;
    let (rect, resp) = ui.allocate_exact_size(vec2(CELL, CELL), Sense::click());
    let on = dialog.selected == Some(c);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, c.to_string()));
    paint_cell(ui, t, rect, on, resp.hovered() || resp.has_focus());
    if shows_nothing(c) {
        blank_box(ui, t, rect);
    } else if let Some(data) = data {
        paint_letters(ui, t, rect, (CELL, LETTER), &[c], data, dialog);
    }
    seen.push((format!("symbol.recent.{at}"), rect, true));
    resp.clone().screen_tip(format!("U+{:04X}", u32::from(c)));
    if resp.clicked() {
        dialog.choose_recent(c, data);
        // The grid takes the keyboard, as after a press in it.
        ui.memory_mut(|m| m.request_focus_with_filter(Id::unique(GRID_ID), KEEP));
    }
    is_double_click(&resp)
}
