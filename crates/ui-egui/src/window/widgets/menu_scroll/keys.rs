//! Home, End, Page Up and Page Down in a list of rows: they take the keyboard's focus with them, as the arrow keys do.

use egui::{Id, Key, Modifiers, Order, Rect, Ui, containers::menu::MenuState, vec2};

use super::edge::Edge;
use super::strips::Strips;

/// The keys, in the order they are asked for.
const KEYS: [Key; 4] = [Key::Home, Key::End, Key::PageUp, Key::PageDown];

/// The place in `rows` that `key` takes the focus to from the place `from`, a page being `page` points; `None` when there is nothing to take it to. A page is at least one row.
pub(super) fn target(rows: &[(Id, Rect)], from: usize, key: Key, page: f32) -> Option<usize> {
    let last = rows.len().checked_sub(1)?;
    let y = rows.get(from)?.1.center().y;
    match key {
        Key::Home => Some(0),
        Key::End => Some(last),
        Key::PageDown => {
            let far = rows.iter().rposition(|(_, r)| r.center().y <= y + page)?;
            Some(far.max(from.saturating_add(1)).min(last))
        }
        Key::PageUp => {
            let far = rows.iter().position(|(_, r)| r.center().y >= y - page)?;
            Some(far.min(from.saturating_sub(1)))
        }
        _ => None,
    }
}

/// Takes the focus to the row one of the keys asks for, when this list is the one that has the keyboard: it holds the focus, or the focus is in no menu and this is the menu
/// opened last. `view` is the list's rectangle. The end of the list that Home or End asks for is left in `strips`. `whole` gives the first drawn row, the whole number of
/// rows and the pitch of a list that lays out only the rows in view; it scrolls to a row that is not drawn and takes it when it is drawn.
pub(super) fn answer(ui: &mut Ui, rows: &[(Id, Rect)], view: Rect, strips: &mut Strips, whole: Option<(usize, usize, f32)>) {
    if rows.is_empty() || ui.ctx().text_edit_focused() {
        return;
    }
    let focused = ui.memory(|m| m.focused());
    let held = focused.and_then(|f| rows.iter().position(|(id, _)| *id == f));
    if held.is_none() {
        let in_a_menu = focused.and_then(|f| ui.ctx().read_response(f)).is_some_and(|r| r.layer_id.order == Order::Foreground);
        if in_a_menu || !MenuState::is_deepest_open_sub_menu(ui.ctx(), ui.layer_id().id) {
            return;
        }
    }
    let Some(key) = ui.input_mut(|i| KEYS.into_iter().find(|&k| i.consume_key(Modifiers::NONE, k))) else { return };
    // With no row focused, the pages are counted from the first row in view.
    let from = held.or_else(|| rows.iter().position(|(_, r)| view.contains(r.center()))).unwrap_or(0);
    let page = view.height();
    if let Some((start, total, pitch)) = whole {
        let from_row = start.saturating_add(from);
        let step = if pitch.is_finite() && pitch > 0.0 {
            let count = (page / pitch).floor();
            if count.is_finite() && count >= 1.0 { count as usize } else { 1 }
        } else {
            1
        };
        let to = match key {
            Key::Home => 0,
            Key::End => total.saturating_sub(1),
            Key::PageDown => from_row.saturating_add(step).min(total.saturating_sub(1)),
            Key::PageUp => from_row.saturating_sub(step),
            _ => return,
        };
        let drawn = to.checked_sub(start).and_then(|at| rows.get(at)).map(|(id, _)| *id);
        if let Some(id) = drawn {
            ui.memory_mut(|m| m.request_focus(id));
        } else if let Some((_, first)) = rows.first() {
            let apart = to.abs_diff(start) as f32;
            let shift = if to >= start { apart } else { -apart };
            ui.scroll_to_rect(first.translate(vec2(0.0, shift * pitch)), None);
            strips.pending_row = Some(to);
        }
        ui.ctx().request_repaint();
        return;
    }
    let Some((id, _)) = target(rows, from, key, page).and_then(|at| rows.get(at)) else { return };
    ui.memory_mut(|m| m.request_focus(*id));
    match key {
        // The ends scroll to the ends, past the headings and lines that take no focus. A list whose rows are only drawn in view finds its end row in the next frame.
        Key::Home => strips.land = Some(Edge::Top),
        Key::End => strips.land = Some(Edge::Bottom),
        _ => {}
    }
    ui.ctx().request_repaint();
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/widgets/menu_scroll/keys/tests.rs"]
mod tests;
