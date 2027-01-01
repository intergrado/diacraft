//! The squares of the icon editor: how they are painted, how the pointer and a finger draw on them, and how the keys move a marked point and use the tool.

use diacraft_i18n::{filled, tl};
use egui::{Event, EventFilter, Id, Key, Modifiers, PointerButton, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};

use super::colour_button::colour_words;
use super::picture::{Picture, SIDE};
use super::{Drag, IconEditor, Side, Tool};
use crate::window::theme::{self, Tokens};
use crate::window::widgets::live_region;

/// The last column and row.
const LAST: i32 = SIDE as i32 - 1;

/// The picture's place among the widgets, for the keyboard.
pub(super) fn id() -> Id {
    Id::unique("icon_editor_picture")
}

/// Draws the squares at `cell` points each, takes what the pointer and the keys do to them and returns the widget.
pub(super) fn show(ui: &mut Ui, editor: &mut IconEditor, t: Tokens, cell: f32) -> Response {
    let (_, rect) = ui.allocate_space(vec2(cell * SIDE as f32, cell * SIDE as f32));
    let response = ui.interact(rect, id(), Sense::click_and_drag());
    if !editor.focused_once {
        response.request_focus();
        editor.focused_once = true;
    }
    pointer(ui, &response, editor, cell);
    if response.has_focus() {
        keys(ui, editor);
    }
    let words = described(editor);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Canvas, true, &words));
    // A screen reader says where the mark is and its color after a move.
    live_region(ui.ctx(), "icon_editor.mark", rect.min, if response.has_focus() { &words } else { "" });
    paint(ui, rect, editor, &response, t, cell);
    response
}

/// The place the pointer is at, as column and row, which may lie outside the picture.
fn point(rect: Rect, at: Pos2, cell: f32) -> (i32, i32) {
    let of = |v: f32| (v / cell).floor().clamp(-4_096.0, 4_096.0) as i32;
    (of(at.x - rect.left()), of(at.y - rect.top()))
}

/// Takes the pointer's events in their order, so that a press and a release of one frame draw as well as a slow stroke does.
fn pointer(ui: &Ui, response: &Response, editor: &mut IconEditor, cell: f32) {
    let events = ui.input(|i| i.events.clone());
    for event in &events {
        match *event {
            Event::PointerButton { pos, button, pressed: true, .. } if matches!(button, PointerButton::Primary | PointerButton::Secondary) => {
                if editor.stroke.is_none() && response.rect.contains(pos) && ui.ctx().layer_id_at(pos) == Some(ui.layer_id()) {
                    response.request_focus();
                    press(editor, point(response.rect, pos, cell), button);
                }
            }
            Event::PointerButton { button, pressed: false, .. } if editor.stroke.is_some_and(|stroke| stroke.button == button) => end(editor),
            Event::PointerMoved(pos) => follow(editor, point(response.rect, pos, cell)),
            Event::PointerGone => end(editor),
            _ => {}
        }
    }
    if editor.stroke.is_some() && !ui.input(|i| i.pointer.any_down()) {
        end(editor);
    }
}

/// A button went down on the point `at`: the left one, a finger's too, draws with the left color and the right one with the right color.
fn press(editor: &mut IconEditor, at: (i32, i32), button: PointerButton) {
    let side = if button == PointerButton::Secondary { Side::Right } else { Side::Left };
    editor.mark = (at.0.clamp(0, LAST), at.1.clamp(0, LAST));
    editor.stroke = Some(Drag { button, side, last: at });
    editor.picture.begin();
    match editor.tool {
        Tool::Pencil => editor.picture.set(at.0, at.1, editor.colour(side)),
        Tool::Bucket => editor.picture.fill(at.0, at.1, editor.colour(side)),
    }
}

/// The pointer moved: the pencil draws the line from where it was.
fn follow(editor: &mut IconEditor, at: (i32, i32)) {
    let Some(stroke) = editor.stroke.as_mut() else { return };
    let from = std::mem::replace(&mut stroke.last, at);
    let side = stroke.side;
    if editor.tool == Tool::Pencil && from != at {
        let colour = editor.colour(side);
        editor.picture.line(from, at, colour);
    }
}

/// The stroke is over: it is one step of the editor's undo.
fn end(editor: &mut IconEditor) {
    editor.stroke = None;
    editor.picture.end();
}

/// The arrows move the mark, Space uses the tool with the left color and Shift+Space with the right one.
fn keys(ui: &Ui, editor: &mut IconEditor) {
    let filter = EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: false };
    ui.memory_mut(|m| m.set_focus_lock_filter(id(), filter));
    let moves = [(Key::ArrowLeft, -1, 0), (Key::ArrowRight, 1, 0), (Key::ArrowUp, 0, -1), (Key::ArrowDown, 0, 1)];
    for (key, dx, dy) in moves {
        while ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
            editor.mark = ((editor.mark.0 + dx).clamp(0, LAST), (editor.mark.1 + dy).clamp(0, LAST));
        }
    }
    let right = ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Space));
    let left = !right && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space));
    if right || left {
        let side = if right { Side::Right } else { Side::Left };
        let (x, y) = editor.mark;
        let colour = editor.colour(side);
        editor.picture.begin();
        match editor.tool {
            Tool::Pencil => editor.picture.set(x, y, colour),
            Tool::Bucket => editor.picture.fill(x, y, colour),
        }
        editor.picture.end();
    }
}

/// What assistive technology is told of the picture: the marked point and its color.
fn described(editor: &IconEditor) -> String {
    let (x, y) = editor.mark;
    let (column, row) = ((x + 1).to_string(), (y + 1).to_string());
    filled(
        tl!("Icon, column {column}, row {row}, {color}"),
        &[("column", &column), ("row", &row), ("color", &colour_words(editor.picture.get(x, y)))],
    )
}

/// The squares: a chequer under a clear or half-clear point, fine lines between, and a frame of two tones round the marked point while the picture has the keyboard.
fn paint(ui: &Ui, rect: Rect, editor: &IconEditor, response: &Response, t: Tokens, cell: f32) {
    let painter = ui.painter();
    painter.rect_filled(rect, 0, theme::document_colour(u8::MAX, u8::MAX, u8::MAX));
    let square = |x: usize, y: usize| Rect::from_min_size(rect.min + vec2(x as f32 * cell, y as f32 * cell), vec2(cell, cell));
    for (at, colour) in editor.picture.points().iter().enumerate() {
        let area = square(at % SIDE, at / SIDE);
        if colour.is_none_or(|c| c[3] < u8::MAX) {
            chequer(painter, area, t);
        }
        if let Some([red, green, blue, alpha]) = *colour {
            painter.rect_filled(area, 0, theme::document_colour_alpha(red, green, blue, alpha));
        }
    }
    let line = Stroke::new(1.0, t.tile_border);
    for n in 0..=SIDE {
        let off = n as f32 * cell;
        painter.line_segment([pos2(rect.left() + off, rect.top()), pos2(rect.left() + off, rect.bottom())], line);
        painter.line_segment([pos2(rect.left(), rect.top() + off), pos2(rect.right(), rect.top() + off)], line);
    }
    if response.has_focus() && Picture::holds(editor.mark.0, editor.mark.1) {
        let (x, y) = (usize::try_from(editor.mark.0).unwrap_or(0), usize::try_from(editor.mark.1).unwrap_or(0));
        let area = square(x, y);
        painter.rect_stroke(area, 0, Stroke::new(2.0, t.text), StrokeKind::Outside);
        painter.rect_stroke(area, 0, Stroke::new(1.0, t.tile_fill), StrokeKind::Inside);
    }
}

/// Two gray quarters of a white square.
fn chequer(painter: &egui::Painter, area: Rect, t: Tokens) {
    let half = area.size() / 2.0;
    painter.rect_filled(Rect::from_min_size(area.min, half), 0, t.grid_major);
    painter.rect_filled(Rect::from_min_size(area.min + half, half), 0, t.grid_major);
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/stencils/shapes_window/icon_editor/canvas/kani_proofs.rs"]
mod kani_proofs;
