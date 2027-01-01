//! One list of a menu as it is drawn: its rows scrolled, cut at its strips, with the keys and the focus taken to the row in view.

use egui::scroll_area::ScrollAreaOutput;
use egui::{Id, Rect, ScrollArea, Ui, UiBuilder};

use super::edge::Edge;
use super::keys;
use super::strips::{HEIGHT, Shown, Strips};

/// One list as it is drawn this frame.
pub(super) struct Listing {
    id: Id,
    keys: Keys,
    /// Whether the list has a height of its own that the window bounds, and the height its bands took from the view then.
    bounded: bool,
    taken: f32,
    /// Whether the list has bands and arrows: a list that keeps its height has none.
    pub(super) bands: bool,
    pub(super) strips: Strips,
}

/// Who answers Home, End, Page Up and Page Down for a list.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Keys {
    /// The list is the whole of its menu.
    Own,
    /// It stands inside a menu, which answers them for all its rows.
    Menu,
}

impl Listing {
    /// The list `name` of the place `ui` draws in, with what its last frame left.
    pub(super) fn load(ui: &Ui, name: &str, keys: Keys) -> Listing {
        let id = ui.scope_id().with(("menu-list", name));
        Listing { id, keys, bounded: false, taken: 0.0, bands: true, strips: Strips::load(ui.ctx(), id) }
    }

    /// Draws `rows` as tall as `height` at the most, the bands of a list that goes on taken out of that.
    pub(super) fn bounded<R>(mut self, ui: &mut Ui, height: f32, rows: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
        let view = if self.strips.overflow { (height - Strips::room(ui)).max(HEIGHT) } else { height };
        (self.bounded, self.taken) = (true, height - view);
        let area = ScrollArea::vertical().max_height(view).min_scrolled_height(view).auto_shrink([true, true]);
        let mut shown = self.show(ui, area, rows);
        // egui says the room it gave the area before it shrank to the rows: the rectangle said here is the one the rows are seen in.
        shown.inner_rect.max.y = shown.inner_rect.max.y.min(shown.inner_rect.min.y + shown.content_size.y);
        shown
    }

    /// Draws `rows` in `area`, between the bands of a list that goes on.
    pub(super) fn show<R>(mut self, ui: &mut Ui, area: ScrollArea, rows: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
        let above = self.open(ui);
        let shown = self.in_room(ui, above, |list, ui| {
            let area = list.strips.prepare(area);
            area.show(ui, |ui| list.inside(ui, rows))
        });
        self.close(ui, above, &shown);
        shown
    }

    /// The band above the list.
    pub(super) fn open(&mut self, ui: &mut Ui) -> Option<Rect> {
        if self.bands { self.strips.band(ui) } else { None }
    }

    /// Draws the list's scroll area with `draw`. A list that the room under it cuts, rather than a height of its own, gets a place that leaves the room of the lower band free.
    /// The place is a `ui` of its own: `Ui::set_max_height` would take the cursor back to the top of the menu, over what stands above the list.
    pub(super) fn in_room<R>(&mut self, ui: &mut Ui, above: Option<Rect>, draw: impl FnOnce(&mut Listing, &mut Ui) -> R) -> R {
        if !self.bands || self.bounded {
            return draw(self, ui);
        }
        let mut room = ui.available_rect_before_wrap();
        if above.is_some() {
            room.max.y -= HEIGHT + ui.spacing().item_spacing.y;
        }
        // The place is there with and without the bands, so that the widgets of the list keep their ids when the bands come.
        ui.scope_builder(UiBuilder::new().id_salt("menu-list-room").max_rect(room), |ui| draw(self, ui)).inner
    }

    /// The rows of the list, with the keys and the focus taken to the row in view. Call it on the content of the list's scroll area.
    pub(super) fn inside<R>(&mut self, ui: &mut Ui, rows: impl FnOnce(&mut Ui) -> R) -> R {
        self.inside_with(ui, None, rows)
    }

    /// [`Listing::inside`] for a list of whole rows `pitch` points apart whose drawn rows begin at `start`.
    pub(super) fn inside_rows<R>(&mut self, ui: &mut Ui, start: usize, total: usize, pitch: f32, rows: impl FnOnce(&mut Ui) -> R) -> R {
        self.inside_with(ui, Some((start, total, pitch)), rows)
    }

    fn inside_with<R>(&mut self, ui: &mut Ui, whole: Option<(usize, usize, f32)>, rows: impl FnOnce(&mut Ui) -> R) -> R {
        let view = ui.clip_rect();
        let layer = ui.layer_id();
        let before = ui.ctx().viewport(|v| v.this_pass.widgets.get_layer(layer).count());
        let out = rows(ui);
        // The rows of this list that the keyboard can stand on, from the top.
        let mine: Vec<(Id, Rect)> = ui.ctx().viewport(|v| {
            v.this_pass.widgets.get_layer(layer).skip(before).filter(|w| w.enabled && w.sense.is_focusable()).map(|w| (w.id, w.rect)).collect()
        });
        if let Some(edge) = self.strips.land.take() {
            let end = if edge == Edge::Top { mine.first() } else { mine.last() };
            if let Some((id, _)) = end {
                ui.memory_mut(|m| m.request_focus(*id));
            }
        }
        if let Some((start, _, _)) = whole
            && let Some(target) = self.strips.pending_row
            && let Some(at) = target.checked_sub(start)
            && let Some((id, _)) = mine.get(at)
        {
            ui.memory_mut(|m| m.request_focus(*id));
            self.strips.pending_row = None;
        }
        if self.keys == Keys::Own {
            keys::answer(ui, &mine, view, &mut self.strips, whole);
        }
        if self.strips.pending_row.is_none() {
            follow_focus(ui, &mine);
        }
        out
    }

    /// The band below the list, then the arrows and what the next frame needs.
    pub(super) fn close<R>(self, ui: &mut Ui, above: Option<Rect>, shown: &ScrollAreaOutput<R>) {
        if !self.bands {
            return;
        }
        let below = self.strips.band(ui);
        let (view, content, offset) = (shown.inner_rect, shown.content_size.y, shown.state.unclamped_offset().y);
        self.strips.finish(ui, self.id, Shown { view, bands: [above, below], content, offset, taken: self.taken });
    }
}

/// Scrolls the scroll area `ui` is in to the row of `rows` that has the keyboard's focus, when the focus has come to it since the last time: the minimum scroll that brings it into
/// view. Call it after the rows are drawn, so that every row has its place of this frame.
fn follow_focus(ui: &mut Ui, rows: &[(Id, Rect)]) {
    let Some(focused) = ui.memory(|m| m.focused()) else { return };
    let key = ui.scope_id().with("focus-followed");
    if ui.data(|d| d.get_temp::<Id>(key)) == Some(focused) {
        return;
    }
    let Some((_, place)) = rows.iter().find(|(id, _)| *id == focused) else { return };
    ui.data_mut(|d| d.insert_temp(key, focused));
    ui.scroll_to_rect(*place, None);
}
