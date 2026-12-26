//! The character grid of the Symbol dialog. Only the rows in view are laid out, each drawn as one picture of glyph outlines, so a face of tens
//! of thousands of characters costs what the view holds. The grid is one stop of Tab's order: the arrows, Home, End, Page Up and Page Down move
//! the character chosen.

use diacraft_fonts::Face;
use diacraft_i18n::tl;
use diacraft_render::MAX_SHEET_CELLS;
use egui::style::ScrollAnimation;
use egui::{CornerRadius, EventFilter, Id, Modifiers, Popup, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::dialog::SymbolDialog;
use super::face::FaceData;
use super::keys::{GRID_ID, GRID_KEYS, moved};
use super::sheets::SheetKey;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{is_double_click, room_of_rows, rows_in_view};

/// The side of a character's cell, in points.
pub(super) const CELL: f32 = 30.0;
/// The size of a letter in a cell, in points to the em.
pub(super) const LETTER: f32 = 18.0;
/// The room of the scroll bar, in points.
const BAR: f32 = 14.0;
/// The keys the grid keeps while it has the keyboard.
pub(super) const KEEP: EventFilter = EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: false };

/// The characters of one row of the grid in a dialog `width` points wide.
fn per_row(width: f32) -> usize {
    let cells = ((width - BAR) / CELL).floor().max(0.0) as usize;
    cells.clamp(4, MAX_SHEET_CELLS)
}

/// The grid, `rows` rows high. → whether a character was double-clicked to insert it.
pub(super) fn symbol_grid(
    ui: &mut Ui,
    t: &Tokens,
    width: f32,
    rows: u16,
    dialog: &mut SymbolDialog,
    data: Option<&FaceData>,
    seen: &mut Vec<(String, Rect, bool)>,
) -> bool {
    let room = vec2(width, f32::from(rows) * CELL);
    let Some(data) = data else {
        loading(ui, t, room, seen);
        return false;
    };
    let chars = dialog.cells(data);
    let per_row = per_row(width);
    let keys_id = Id::unique(GRID_ID);
    grid_keys(ui, dialog, &chars, (per_row, usize::from(rows)), keys_id);
    let reveal = std::mem::take(&mut dialog.reveal).then(|| chars.iter().position(|&c| Some(c) == dialog.selected)).flatten();
    let mut insert = false;
    let area = ScrollArea::vertical().id_salt(("symbol_grid", &dialog.family, dialog.subset)).auto_shrink([false, false]);
    let out = area.min_scrolled_height(room.y).max_height(room.y).show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        if let Some(at) = reveal {
            reveal_row(ui, at / per_row);
        }
        let total = chars.len().div_ceil(per_row);
        let shown = rows_in_view(ui, CELL, total);
        room_of_rows(ui, CELL, shown.start);
        for line in shown.clone() {
            let from = line.saturating_mul(per_row);
            let cells = chars.get(from..from.saturating_add(per_row).min(chars.len())).unwrap_or_default();
            insert |= grid_row(ui, t, (per_row, keys_id), cells, data, dialog, seen);
        }
        room_of_rows(ui, CELL, total.saturating_sub(shown.end));
    });
    grid_focus(ui, t, dialog, out.inner_rect, keys_id);
    insert
}

/// The grid's room while the face is being read.
fn loading(ui: &mut Ui, t: &Tokens, room: egui::Vec2, seen: &mut Vec<(String, Rect, bool)>) {
    ui.allocate_ui(room, |ui| {
        ui.set_min_size(room);
        let label = ui.label(RichText::new(tl!("Loading fonts")).font(theme::font(size::LABEL)).color(t.text_dim));
        seen.push(("symbol.loading".to_owned(), label.rect, true));
    });
}

/// The grid's place in Tab's order, which also takes the keyboard when the dialog opens.
fn grid_focus(ui: &mut Ui, t: &Tokens, dialog: &mut SymbolDialog, rect: Rect, keys_id: Id) {
    let grid = ui.interact(rect, keys_id, Sense::focusable_noninteractive());
    grid.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListBox, true, tl!("Characters")));
    if std::mem::take(&mut dialog.take_keyboard) {
        ui.memory_mut(|m| m.request_focus_with_filter(keys_id, KEEP));
    }
    if ui.memory(|m| m.has_focus(keys_id)) {
        ui.memory_mut(|m| m.set_focus_lock_filter(keys_id, KEEP));
        ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
}

/// Moves the character chosen with the keys, while the grid or nothing has the keyboard and no list is open. `shape` is the cells of a row and
/// the rows in view.
fn grid_keys(ui: &mut Ui, dialog: &mut SymbolDialog, chars: &[char], shape: (usize, usize), keys_id: Id) {
    let focus = ui.memory(|m| m.focused());
    if focus.is_some_and(|id| id != keys_id) || Popup::is_any_open(ui.ctx()) {
        return;
    }
    let (per_row, page_rows) = shape;
    for key in GRID_KEYS {
        if !ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
            continue;
        }
        let from = chars.iter().position(|&c| Some(c) == dialog.selected);
        if let Some(&c) = moved(key, from, chars.len(), per_row, page_rows).and_then(|at| chars.get(at)) {
            dialog.choose(c);
            dialog.reveal = true;
        }
    }
}

/// Scrolls so that row `line` of the grid is in view.
fn reveal_row(ui: &mut Ui, line: usize) {
    let top = ui.cursor().top() + line as f32 * CELL;
    let row = Rect::from_min_size(pos2(ui.cursor().left(), top), vec2(CELL, CELL));
    ui.scroll_to_rect_animation(row, None, ScrollAnimation::none());
}

/// One row: a button for each character and the row's picture over them. `shape` is the cells of a full row and the grid's place in Tab's
/// order. → whether a character was double-clicked.
fn grid_row(
    ui: &mut Ui,
    t: &Tokens,
    shape: (usize, Id),
    cells: &[char],
    data: &FaceData,
    dialog: &mut SymbolDialog,
    seen: &mut Vec<(String, Rect, bool)>,
) -> bool {
    let (per_row, keys_id) = shape;
    let (row_width, used_width) = (per_row as f32 * CELL, cells.len() as f32 * CELL);
    let (row, _) = ui.allocate_exact_size(vec2(row_width, CELL), Sense::hover());
    let mut insert = false;
    for (at, &c) in (0u16..).zip(cells) {
        let rect = Rect::from_min_size(row.min + vec2(f32::from(at) * CELL, 0.0), vec2(CELL, CELL));
        let resp = ui.interact(rect, Id::unique(("symbol_cell", c)), Sense::CLICK | Sense::DRAG);
        let on = dialog.selected == Some(c);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, c.to_string()));
        paint_cell(ui, t, rect, on, resp.hovered());
        if ui.clip_rect().intersects(rect) {
            seen.push((format!("symbol.char.{:04X}", u32::from(c)), rect, true));
        }
        resp.clone().screen_tip(format!("U+{:04X}", u32::from(c)));
        if resp.clicked() {
            dialog.choose(c);
            ui.memory_mut(|m| m.request_focus_with_filter(keys_id, KEEP));
        }
        insert |= is_double_click(&resp);
    }
    let picture = Rect::from_min_size(row.min, vec2(used_width, CELL));
    if ui.is_rect_visible(picture) {
        paint_letters(ui, t, picture, (CELL, LETTER), cells, data, dialog);
    }
    insert
}

pub(super) fn paint_cell(ui: &Ui, t: &Tokens, rect: Rect, on: bool, hovered: bool) {
    let fill = if on {
        t.accent_soft
    } else if hovered {
        t.hover
    } else {
        t.input_fill
    };
    let stroke = Stroke::new(1.0, if on { t.accent } else { t.input_border });
    ui.painter().rect(rect.shrink(1.0), CornerRadius::same(3), fill, stroke, StrokeKind::Inside);
}

/// Paints `cells` into `place`, from their picture in the theme's text color: `shape` is the side of a cell and the size of a letter, in
/// points.
pub(super) fn paint_letters(ui: &Ui, t: &Tokens, place: Rect, shape: (f32, f32), cells: &[char], data: &FaceData, dialog: &mut SymbolDialog) {
    let Some(&first) = cells.first() else { return };
    let scale = ui.ctx().pixels_per_point();
    let (cell, letter) = shape;
    let (side, letter) = ((cell * scale).round() as u32, (letter * scale).round() as u32);
    let key = SheetKey { face: data.face_id(), subset: dialog.subset, first, cells: cells.len(), side, letter };
    let drawn = || -> Vec<(char, Face)> { cells.iter().map(|&c| (c, data.face_for(c).cloned().unwrap_or_else(Face::null))).collect() };
    if let Some(picture) = dialog.sheets.get(ui.ctx(), key, drawn) {
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(picture.id(), place, whole, t.text);
    }
}
