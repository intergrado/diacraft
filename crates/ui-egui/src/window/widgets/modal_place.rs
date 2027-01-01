//! Where a dialog stands: in the middle of the room beside the Help pane, else in the middle of the window.
//!
//! Every dialog is made here, and noted, so that a dialog that comes up stands over the ones that are up (`modal_stack.rs`). `help_over_dialog` notes the
//! room in the frame's memory before the dialogs are drawn, and a dialog's area is anchored in the middle of the window and moved by the way from the window's
//! middle to the room's. The scrim still covers the whole window.

use egui::{Align2, Area, Context, Id, Modal, Rect, ScrollArea, Vec2};

use super::modal_stack::note_dialog;

/// The narrowest room beside the pane a dialog is put in, in points.
const ROOM_AT_LEAST: f32 = 420.0;

/// A dialog in the middle of the room beside the Help pane, or of the window.
pub(crate) fn modal(ctx: &Context, id: Id) -> Modal {
    Modal::new(id).area(modal_area(ctx, id, Align2::CENTER_CENTER, Vec2::ZERO))
}

/// The area of a dialog held at `align` of its room, `offset` away from there. A dialog wider than the room takes the whole window.
pub(crate) fn modal_area(ctx: &Context, id: Id, align: Align2, offset: Vec2) -> Area {
    note_dialog(ctx, Modal::default_area(id).layer());
    let drawn = ctx.memory(|m| m.area_rect(id)).map_or(0.0, |rect| rect.width());
    let way = align.pos_in_rect(&room_for(ctx, drawn)) - align.pos_in_rect(&ctx.content_rect());
    Modal::default_area(id).anchor(align, offset + way)
}

/// A dialog in the middle of the window, whatever stands beside it: the splash at the start of the window.
pub(crate) fn modal_in_window(ctx: &Context, id: Id) -> Modal {
    note_dialog(ctx, Modal::default_area(id).layer());
    Modal::new(id)
}

/// The part of a dialog that scrolls, at most `room` high. It takes that height at once and shrinks to what it holds: left to the room its card had in the
/// frame before, 400 points in the first, a card with more in it would grow by a few lines a frame, off the middle of its room until it stands still.
pub(crate) fn card_scroll(room: f32) -> ScrollArea {
    ScrollArea::vertical().min_scrolled_height(room).max_height(room)
}

/// The room a dialog stands in and takes its width from: beside the Help pane, or the whole window.
pub(crate) fn dialog_room(ctx: &Context) -> Rect {
    ctx.data(|d| d.get_temp::<Rect>(room_id())).unwrap_or_else(|| ctx.content_rect())
}

/// The room a dialog `width` wide stands in: the whole window when the dialog is wider than the room beside the pane.
pub(crate) fn room_for(ctx: &Context, width: f32) -> Rect {
    let room = dialog_room(ctx);
    if width > room.width() { ctx.content_rect() } else { room }
}

/// Notes the room of this frame's dialogs, `pane` being where the Help pane is on view. A room that moved asks for one more frame: a dialog's area is placed
/// by the size it had in the last one.
pub(crate) fn note_dialog_room(ctx: &Context, pane: Option<Rect>) {
    let window = ctx.content_rect();
    let room = pane.map_or(window, |pane| room_beside(window, pane));
    if room != dialog_room(ctx) {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(room_id(), room));
}

/// The wider of the two sides of `pane` in `window`, over the window's whole height, when it is at least [`ROOM_AT_LEAST`] wide, else the whole window.
fn room_beside(window: Rect, pane: Rect) -> Rect {
    let left = Rect::from_x_y_ranges(window.left()..=pane.left().max(window.left()), window.y_range());
    let right = Rect::from_x_y_ranges(pane.right().min(window.right())..=window.right(), window.y_range());
    let wider = if right.width() > left.width() { right } else { left };
    if wider.width() >= ROOM_AT_LEAST { wider } else { window }
}

/// Where the frame's memory holds the room.
fn room_id() -> Id {
    Id::unique("modal_room")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/widgets/modal_place/tests.rs"]
mod tests;
