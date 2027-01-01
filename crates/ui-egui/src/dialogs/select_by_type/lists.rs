//! The three lists of the dialog, each under the radio button of its mode: side by side when the dialog is wide enough and one under the
//! other when it is not. The lists of the modes not chosen are gray.

use diacraft_engine::draw::{SelectKind, SelectMode, SelectRole};
use diacraft_i18n::{context_text, nc_, tl};
use egui::{CornerRadius, Id, RichText, Sense, Stroke, StrokeKind, Ui, vec2};

use super::{ROW_H, SelectByTypeDialog, layer_list};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{BoxMark, follow_keyboard, paint_check_box};

/// The least width, in points, at which the three lists stand side by side.
const BESIDE_FROM: f32 = 470.0;

/// A check row of a list: what it says, whether it is ticked, what it is called by the window state and the tests, and the id its focus is kept by.
pub(super) struct Row<'a> {
    pub(super) label: &'a str,
    pub(super) on: bool,
    pub(super) key: String,
    pub(super) id: Id,
}

/// The three modes with their lists. `room` is the height the dialog has for them. Lists that stand one under another are scrolled by the
/// dialog alone, so the layer list has no height of its own.
pub(super) fn lists(ui: &mut Ui, t: &Tokens, dialog: &mut SelectByTypeDialog, room: f32, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let width = ui.available_width();
    if width < BESIDE_FROM {
        ui.vertical(|ui| {
            for mode in SelectMode::ALL {
                section(ui, t, dialog, mode, None, seen);
                ui.add_space(4.0);
            }
        });
        return;
    }
    let column = (width - 24.0) / 3.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        for mode in SelectMode::ALL {
            ui.vertical(|ui| {
                ui.set_width(column);
                section(ui, t, dialog, mode, Some(room), seen);
            });
        }
    });
}

/// The radio button of a mode and its list, gray while another mode is chosen. `room` is the height the layer list has, its radio button and
/// search box included: `None` for a list that is not scrolled on its own.
fn section(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &mut SelectByTypeDialog,
    mode: SelectMode,
    room: Option<f32>,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    mode_radio(ui, t, dialog, mode, seen);
    let live = dialog.mode == mode;
    ui.add_enabled_ui(live, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        match mode {
            SelectMode::Type => kinds_list(ui, t, dialog, seen),
            SelectMode::Role => roles_list(ui, t, dialog, seen),
            SelectMode::Layer => layer_list::show(ui, t, dialog, room, seen),
        }
    });
}

fn mode_radio(ui: &mut Ui, t: &Tokens, dialog: &mut SelectByTypeDialog, mode: SelectMode, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let words = match mode {
        SelectMode::Type => tl!("Shape type"),
        SelectMode::Role => tl!("Shape role"),
        SelectMode::Layer => tl!("Layer"),
    };
    let radio = ui.radio(dialog.mode == mode, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
    seen.push((format!("select_type.mode.{}", mode.word()), radio.rect, true));
    if radio.clicked() {
        dialog.mode = mode;
    }
}

fn kinds_list(ui: &mut Ui, t: &Tokens, dialog: &mut SelectByTypeDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    for (kind, on) in SelectKind::ALL.into_iter().zip(&mut dialog.kinds) {
        let key = format!("select_type.type.{}", kind.word());
        let row = Row { label: context_text("dialog.select", kind_caption(kind)), on: *on, id: Id::unique(("select_type", &key)), key };
        if check_row(ui, t, row, seen) {
            *on = !*on;
        }
    }
}

fn roles_list(ui: &mut Ui, t: &Tokens, dialog: &mut SelectByTypeDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    for (role, on) in SelectRole::ALL.into_iter().zip(&mut dialog.roles) {
        let key = format!("select_type.role.{}", role.word());
        let row = Row { label: context_text("dialog.select", role_caption(role)), on: *on, id: Id::unique(("select_type", &key)), key };
        if check_row(ui, t, row, seen) {
            *on = !*on;
        }
    }
}

/// A type's caption, as a row of the catalogs.
fn kind_caption(kind: SelectKind) -> &'static str {
    match kind {
        SelectKind::Shape => nc_!("dialog.select", "Shapes"),
        SelectKind::Group => nc_!("dialog.select", "Groups"),
        SelectKind::Guide => nc_!("dialog.select", "Guides"),
        SelectKind::Ole => nc_!("dialog.select", "OLE objects"),
        SelectKind::Metafile => nc_!("dialog.select", "Metafiles"),
        SelectKind::Bitmap => nc_!("dialog.select", "Bitmaps"),
        SelectKind::Ink => nc_!("dialog.select", "Ink objects"),
    }
}

/// A role's caption, as a row of the catalogs.
fn role_caption(role: SelectRole) -> &'static str {
    match role {
        SelectRole::Connector => nc_!("dialog.select", "Connectors"),
        SelectRole::Container => nc_!("dialog.select", "Containers"),
        SelectRole::Callout => nc_!("dialog.select", "Callouts"),
    }
}

/// A check box row, as wide as the list, gray when its list is. → whether it was pressed. A caption wider than the row is cut at its edge.
pub(super) fn check_row(ui: &mut Ui, t: &Tokens, row: Row<'_>, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let live = ui.is_enabled();
    let (_, rect) = ui.allocate_space(vec2(ui.available_width().max(60.0), ROW_H));
    let resp = ui.interact(rect, row.id, Sense::click());
    follow_keyboard(&resp);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, live, row.on, row.label));
    let painter = ui.painter_at(rect);
    if resp.hovered() && live {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0));
    let mark = if row.on { BoxMark::Tick(t.accent_text) } else { BoxMark::Clear };
    paint_check_box(&painter, b, if row.on { t.accent } else { t.input_fill }, t.input_border, mark);
    painter.text(egui::pos2(rect.left() + 26.0, rect.center().y), egui::Align2::LEFT_CENTER, row.label, theme::font(size::LABEL), t.text);
    seen.push((row.key, rect, live));
    resp.clicked()
}
