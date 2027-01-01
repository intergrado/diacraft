//! The layers of the dialog: the entry `{No Layer}` and a check row for each layer of the page, in a list that lays out the rows in view
//! alone, with a box that searches a long one.

use diacraft_i18n::{context_text, filled, nc_, tl};
use egui::{Id, RichText, Ui};

use super::lists::{Row, check_row};
use super::{ROW_H, SelectByTypeDialog};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{room_of_rows, rows_in_view};

/// The most layers a list shows with no search box.
const SEARCH_FROM: usize = 8;

/// The height of the radio button and the search box above the rows, in points.
const HEAD: f32 = 56.0;

/// The list. `room` is the height the dialog has for this mode, its radio button and search box included: `None` for a list that the
/// dialog scrolls with the rest.
pub(super) fn show(ui: &mut Ui, t: &Tokens, dialog: &mut SelectByTypeDialog, room: Option<f32>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let searched = dialog.layers.len() > SEARCH_FROM;
    if searched {
        search_box(ui, dialog, seen);
    }
    let no_layer = format!("{{{}}}", context_text("dialog.select", nc_!("dialog.select", "No Layer")));
    let wanted = if searched { dialog.search.to_lowercase() } else { String::new() };
    // The entry `{No Layer}` first (`None`), then the layers, those the search leaves.
    let mut shown: Vec<Option<usize>> = Vec::new();
    if no_layer.to_lowercase().contains(&wanted) {
        shown.push(None);
    }
    shown.extend(dialog.layers.iter().enumerate().filter(|(_, l)| l.folded.contains(&wanted)).map(|(at, _)| Some(at)));
    match room {
        Some(room) => {
            let height = (room - if searched { HEAD } else { HEAD - ROW_H }).max(2.0 * (ROW_H + 2.0));
            egui::ScrollArea::vertical().id_salt("select_type_layers").max_height(height).auto_shrink([false, true]).show(ui, |ui| {
                rows_of(ui, t, dialog, &shown, &no_layer, seen);
            });
        }
        None => rows_of(ui, t, dialog, &shown, &no_layer, seen),
    }
    if dialog.layers.is_empty() {
        ui.label(RichText::new(tl!("The page has no layers.")).font(theme::font(size::LABEL)).color(t.text_dim));
    }
}

/// The rows of `shown` that are in view, with the room of the rows that are not.
fn rows_of(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut SelectByTypeDialog,
    shown: &[Option<usize>],
    no_layer: &str,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let rows = rows_in_view(ui, ROW_H + 2.0, shown.len());
    room_of_rows(ui, ROW_H + 2.0, rows.start);
    for entry in shown.iter().skip(rows.start).take(rows.len()) {
        entry_row(ui, t, dialog, *entry, no_layer, seen);
    }
    room_of_rows(ui, ROW_H + 2.0, shown.len().saturating_sub(rows.end));
}

fn search_box(ui: &mut Ui, dialog: &mut SelectByTypeDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let edit = egui::TextEdit::singleline(&mut dialog.search)
        .hint_text(tl!("Search layers"))
        .char_limit(255)
        .desired_width(f32::INFINITY)
        .font(theme::font(size::LABEL));
    let response = ui.add(edit).accessible_name(tl!("Search layers"));
    seen.push(("select_type.search".to_owned(), response.rect, ui.is_enabled()));
}

/// A row for `{No Layer}` (`None`) or for the layer at a place of the list.
fn entry_row(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut SelectByTypeDialog,
    entry: Option<usize>,
    no_layer: &str,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    let Some(at) = entry else {
        let key = "select_type.no_layer".to_owned();
        let row = Row { label: no_layer, on: dialog.no_layer, id: Id::unique(&key), key };
        if check_row(ui, t, row, seen) {
            dialog.no_layer = !dialog.no_layer;
        }
        return;
    };
    let Some(layer) = dialog.layers.get_mut(at) else { return };
    let caption = if layer.locked { filled(tl!("{layer} (locked)"), &[("layer", &layer.name)]) } else { layer.name.clone() };
    let row = Row { label: &caption, on: layer.on, key: format!("select_type.layer.{}", layer.ix), id: Id::unique(("select_type_layer", at)) };
    if check_row(ui, t, row, seen) {
        layer.on = !layer.on;
    }
}
