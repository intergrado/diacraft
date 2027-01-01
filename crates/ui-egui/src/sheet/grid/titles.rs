//! The line of column titles of a table, held above its rows, and the grip at each column's edge that a drag widens it by.

use diacraft_i18n::tl;
use egui::{Align2, CursorIcon, Rect, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use super::super::cell::{self, CELL_PAD};
use super::{Acts, At, ColDrag, Frame, Note, Widths, dragged_width};
use crate::window::theme::{self, size};
use crate::window::widgets::is_double_click;

/// How near a column's right edge a press takes its grip, on each side, in points.
const GRIP_IN: f32 = 5.0;
const GRIP_OUT: f32 = 3.0;

/// The line of column titles of a table: "Row" at the left, held there, and the columns' names scrolling under it, each with its edge to drag.
pub(super) fn paint_titles(ui: &Ui, fr: &Frame<'_>, painter: &egui::Painter, at: &At<'_>, w: &Widths, acts: &mut Acts<'_>) {
    let (t, row, body) = (fr.t, at.row, fr.body);
    painter.rect_filled(row, 0.0, t.panel_header_fill);
    let cols_left = body.left() + w.row;
    // i18n: the title of the column of the rows' numbers and names in a table of the ShapeSheet.
    painter.text(pos2(row.left() + CELL_PAD, row.center().y), Align2::LEFT_CENTER, tl!("Row"), theme::font_strong(size::LABEL), t.text_dim);
    let name = format!("sheet.title.{}.Row", at.info.name);
    acts.out.notes.push(Note { name, rect: Rect::from_min_size(row.min, vec2(w.row, fr.line_h)).intersect(body), enabled: false });
    let columns = Rect::from_min_max(pos2(cols_left, row.top()), body.max);
    let clip = painter.with_clip_rect(columns.intersect(body));
    let mut x = cols_left - fr.hscroll;
    for (i, (title, cw)) in at.info.columns.iter().zip(&w.cols).enumerate() {
        if x + cw > cols_left && x < body.right() {
            let cell_clip = Rect::from_min_size(pos2(x + CELL_PAD, row.top()), vec2((cw - CELL_PAD).max(1.0), fr.line_h));
            let galley = cell::cut(ui, title, t.text_dim, cw - CELL_PAD);
            clip.with_clip_rect(cell_clip.intersect(clip.clip_rect())).galley(
                pos2(x + CELL_PAD, row.center().y - galley.size().y / 2.0),
                galley,
                t.text_dim,
            );
            let r = Rect::from_min_size(pos2(x, row.top()), vec2(*cw, fr.line_h)).intersect(columns);
            acts.out.notes.push(Note { name: format!("sheet.title.{}.{title}", at.info.name), rect: r, enabled: false });
            let grip =
                Rect::from_min_max(pos2(x + cw - GRIP_IN, row.top()), pos2(x + cw + GRIP_OUT, row.bottom())).intersect(columns).intersect(body);
            paint_grip(ui, fr, at, (i, title, *cw), grip, acts);
        }
        x += cw;
    }
}

/// The grip at a column's right edge: a drag changes the width, a double click fits the column to its content again.
fn paint_grip(ui: &Ui, fr: &Frame<'_>, at: &At<'_>, column: (usize, &String, f32), grip: Rect, acts: &mut Acts<'_>) {
    let (i, title, width) = column;
    if grip.width() <= 0.0 {
        return;
    }
    let resp = ui.interact(grip, fr.id.with(("grip", at.si, i)), Sense::click_and_drag());
    resp.widget_info(|| WidgetInfo::labeled(Role::Splitter, true, tl!("Resize column {title}").replace("{title}", title)));
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeColumn);
    }
    let key = (at.info.name.clone(), title.clone());
    if resp.drag_started()
        && let Some(origin) = ui.input(|i| i.pointer.press_origin())
    {
        *acts.drag = Some(ColDrag { section: key.0.clone(), title: key.1.clone(), start: width, press_x: origin.x });
    }
    if resp.dragged()
        && let (Some(drag), Some(now)) =
            (acts.drag.as_ref().filter(|d| d.section == key.0 && d.title == key.1), ui.input(|i| i.pointer.interact_pos()))
    {
        acts.dragged.insert(key.clone(), dragged_width(drag.start, now.x - drag.press_x));
        ui.ctx().request_repaint();
    }
    if resp.drag_stopped() {
        *acts.drag = None;
    }
    if is_double_click(&resp) {
        acts.dragged.remove(&key);
        ui.ctx().request_repaint();
    }
}
