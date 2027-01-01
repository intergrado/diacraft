//! The widgets of the Layout and Routing tab: its two lists, the line jump sizes, the Other group and the preview.

use diacraft_i18n::{context_text, filled, tc, text, tl};
use egui::{Align, Layout, RichText, Ui, vec2};

use super::{
    APPEARANCE, DIRECTION_TIP, JUMP_STYLES, JUMP_TO, MOST_SIZE, OTHER_NOTE, OVERLAP, PLOW_TIP, Routing, Row, SEPARATE, SPLIT_TIP, STYLES, Seen,
    directions, find, jump_size, known,
};
use crate::dialogs::page_setup::routing_preview::paint;
use crate::dialogs::page_setup::routing_spacing::Spacing;
use crate::dialogs::page_setup::{Dialog, heading, label};
use crate::help::ScreenTips as _;
use crate::panes::measure::number_text;
use crate::window::theme::{self, Tokens, size};

/// The widths of the tab's columns and parts, in points.
const LABEL_W: f32 = 112.0;
const ROW_H: f32 = 24.0;
const MIN_CONTROL: f32 = 96.0;
const MAX_CONTROL: f32 = 150.0;
/// The tallest an open list is: tall enough for the nine rows of the jump styles, so that none is rolled out of reach.
const LIST_H: f32 = 300.0;
const BOX_W: f32 = 58.0;
const COLUMN_W: f32 = LABEL_W + 8.0 + MAX_CONTROL;
const COLUMN_GAP: f32 = 14.0;
/// The width from which the tab is two columns (the groups at the left, the preview and the Other group at the right).
const WIDE_MIN: f32 = COLUMN_W + COLUMN_GAP + 190.0;
const PREVIEW_MAX_W: f32 = 300.0;

/// A list of `rows` in a combo box `width` wide: the row of `current` is shown, and the rows are named `{id}.{word}` while the list is open. Whether `current` changed, and the box's response.
fn list(
    ui: &mut Ui,
    (id, words, width): (&str, &str, f32),
    enabled: bool,
    rows: &'static [Row],
    current: &mut &'static str,
    seen: &mut Seen,
) -> (bool, egui::Response) {
    let shown = find(rows, current).map_or("", |r| context_text("dialog.routing", r.label));
    let before = *current;
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt(id).width(width).height(LIST_H).selected_text(RichText::new(shown).font(theme::font(size::LABEL))).show_ui(
            ui,
            |ui| {
                for r in rows {
                    let item =
                        ui.selectable_label(before == r.word, RichText::new(context_text("dialog.routing", r.label)).font(theme::font(size::LABEL)));
                    seen.push((format!("{id}.{}", r.word), item.rect, true));
                    if item.clicked() {
                        *current = r.word;
                    }
                }
            },
        )
    });
    let response = combo.inner.response;
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, words));
    seen.push((id.to_owned(), response.rect, enabled));
    (*current != before, response)
}

/// A row of a group: its caption in a column of its own and then what `content` puts, given the width a control may have.
fn row_of<R>(ui: &mut Ui, t: &Tokens, words: &str, content: impl FnOnce(&mut Ui, f32) -> R) -> R {
    ui.horizontal(|ui| {
        let gap = ui.spacing().item_spacing.x;
        let control = (ui.available_width() - LABEL_W - gap).clamp(MIN_CONTROL, MAX_CONTROL);
        // (An allocated child takes the room it used, so the column's width is asked for.)
        ui.allocate_ui_with_layout(vec2(LABEL_W, ROW_H), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(vec2(LABEL_W, ROW_H));
            label(ui, t, words);
        });
        content(ui, control)
    })
    .inner
}

/// The Routing group: Style, Direction, Separate, Overlap and Appearance.
fn routing_group(ui: &mut Ui, t: &Tokens, r: &mut Routing, seen: &mut Seen) {
    heading(ui, t, tl!("Routing"));
    row_of(ui, t, tl!("Style"), |ui, width| {
        if list(ui, ("pagesetup.routing.style", tl!("Style"), width), true, &STYLES, &mut r.style, seen).0 {
            r.restyled();
        }
    });
    let takes = !directions(r.style).is_empty();
    row_of(ui, t, tc!("dialog.routing", "Direction"), |ui, width| {
        // A style that takes none shows nothing in the box: it is greyed.
        let mut shown = if takes { r.direction } else { "" };
        let (_, response) =
            list(ui, ("pagesetup.routing.direction", tc!("dialog.routing", "Direction"), width), takes, directions(r.style), &mut shown, seen);
        if !takes {
            response.disabled_screen_tip(text(DIRECTION_TIP));
        }
        if takes {
            r.direction = known(directions(r.style), shown, "top_to_bottom");
        }
    });
    row_of(ui, t, tc!("dialog.routing", "Separate"), |ui, width| {
        list(ui, ("pagesetup.routing.separate", tc!("dialog.routing", "Separate"), width), true, &SEPARATE, &mut r.separate, seen);
    });
    row_of(ui, t, tl!("Overlap"), |ui, width| {
        list(ui, ("pagesetup.routing.overlap", tl!("Overlap"), width), true, &OVERLAP, &mut r.overlap, seen);
    });
    row_of(ui, t, tl!("Appearance"), |ui, width| {
        list(ui, ("pagesetup.routing.appearance", tl!("Appearance"), width), true, &APPEARANCE, &mut r.appearance, seen);
    });
}

/// One size row of the Line jumps group: a slider and a box that hold one number from 0 to 10.
fn size_row(ui: &mut Ui, t: &Tokens, words: &str, id: &str, (text, last): (&mut String, &mut f64), seen: &mut Seen) {
    row_of(ui, t, words, |ui, width| {
        let gap = ui.spacing().item_spacing.x;
        let slider_w = (width - BOX_W - gap).max(48.0);
        ui.spacing_mut().slider_width = slider_w;
        let mut value = jump_size(text).unwrap_or(*last);
        let slider = ui.add_sized([slider_w, ROW_H], egui::Slider::new(&mut value, 0.0..=MOST_SIZE).show_value(false).trailing_fill(true));
        slider.widget_info(|| egui::WidgetInfo::slider(true, value, words.to_owned()));
        seen.push((format!("pagesetup.routing.{id}"), slider.rect, true));
        if slider.changed() {
            *text = number_text(value);
            *last = value;
        }
        let edit = ui.add_sized([BOX_W, ROW_H], egui::TextEdit::singleline(text).char_limit(12).font(theme::font(size::LABEL)));
        edit.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::TextInput,
                true,
                filled(tl!("{words}, 0 to {most}"), &[("words", words), ("most", &MOST_SIZE.to_string())]),
            )
        });
        seen.push((format!("pagesetup.routing.{id}.box"), edit.rect, true));
        if let Some(typed) = jump_size(text)
            && edit.changed()
        {
            *last = typed;
        }
    });
}

/// The Line jumps group: Add line jumps to, Line jump style, Vertical size and Horizontal size.
fn jumps_group(ui: &mut Ui, t: &Tokens, r: &mut Routing, seen: &mut Seen) {
    heading(ui, t, tl!("Line jumps"));
    row_of(ui, t, tl!("Add line jumps to"), |ui, width| {
        list(ui, ("pagesetup.routing.jump_to", tl!("Add line jumps to"), width), true, &JUMP_TO, &mut r.jump_to, seen);
    });
    row_of(ui, t, tl!("Line jump style"), |ui, width| {
        list(ui, ("pagesetup.routing.jump_style", tl!("Line jump style"), width), true, &JUMP_STYLES, &mut r.jump_style, seen);
    });
    size_row(ui, t, tl!("Vertical size"), "vertical_size", (&mut r.vertical, &mut r.sliders.0), seen);
    size_row(ui, t, tl!("Horizontal size"), "horizontal_size", (&mut r.horizontal, &mut r.sliders.1), seen);
}

/// The Other group: the two boxes, the line that says DiaCraft does not move shapes away on a drop yet, and Spacing....
fn other_group(ui: &mut Ui, t: &Tokens, r: &mut Routing, seen: &mut Seen) {
    heading(ui, t, tl!("Other"));
    for (id, words, tip, on) in [
        ("plow", tl!("Move other shapes away on drop"), PLOW_TIP, &mut r.plow),
        ("split", tl!("Enable connector splitting"), SPLIT_TIP, &mut r.split),
    ] {
        let boxed = ui.checkbox(on, RichText::new(words).font(theme::font(size::LABEL)).color(t.text)).screen_tip(text(tip));
        seen.push((format!("pagesetup.routing.{id}"), boxed.rect, true));
    }
    ui.add(egui::Label::new(RichText::new(text(OTHER_NOTE)).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    ui.add_space(2.0);
    let spacing = ui.add(egui::Button::new(RichText::new(tl!("Spacing...")).font(theme::font(size::LABEL))).min_size(vec2(96.0, 26.0)));
    seen.push(("pagesetup.routing.spacing".to_owned(), spacing.rect, true));
    if spacing.clicked() {
        r.dialog = Some(Spacing::open(r));
    }
}

/// Where the preview goes, `width` wide at most, under the Routing group or beside it.
fn preview_slot(ui: &mut Ui, width: f32) -> egui::Rect {
    let w = width.clamp(120.0, PREVIEW_MAX_W);
    let h = (w * 0.55).clamp(84.0, 150.0);
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, tl!("Preview of a connector routed round a shape")));
    rect
}

/// Draws the preview in its slot. **It is drawn after the groups**, whatever its place: the controls under it change the draft as they are drawn, and a preview that was drawn first would
/// show the frame before.
fn preview_paint(ui: &mut Ui, t: &Tokens, r: &mut Routing, rect: egui::Rect, seen: &mut Seen) {
    let style = r.route_style();
    let inputs = r.inputs();
    paint(&ui.painter_at(rect), rect, t, r.preview.scene(inputs), style);
    seen.push(("pagesetup.routing.preview".to_owned(), rect, true));
}

/// The tab: two columns when the dialog is wide enough (the Routing group over the Line jumps at the left, the preview over the Other group at the right), one column otherwise.
pub(in crate::dialogs::page_setup) fn tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Seen) {
    let Some(r) = dialog.routing.as_mut() else {
        label(ui, t, tl!("The routing settings of this page could not be read."));
        return;
    };
    let slot = if ui.available_width() >= WIDE_MIN {
        let beside = ui.available_width() - COLUMN_W - COLUMN_GAP;
        let slot = ui
            .horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(COLUMN_W);
                    routing_group(ui, t, r, seen);
                });
                ui.add_space(COLUMN_GAP);
                ui.vertical(|ui| {
                    ui.add_space(18.0);
                    preview_slot(ui, beside)
                })
                .inner
            })
            .inner;
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(COLUMN_W);
                jumps_group(ui, t, r, seen);
            });
            ui.add_space(COLUMN_GAP);
            ui.vertical(|ui| other_group(ui, t, r, seen));
        });
        slot
    } else {
        routing_group(ui, t, r, seen);
        ui.add_space(6.0);
        let width = ui.available_width();
        let slot = preview_slot(ui, width);
        ui.add_space(8.0);
        jumps_group(ui, t, r, seen);
        ui.add_space(8.0);
        other_group(ui, t, r, seen);
        slot
    };
    preview_paint(ui, t, r, slot, seen);
}
