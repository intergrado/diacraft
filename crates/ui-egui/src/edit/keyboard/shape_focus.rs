//! The walk from shape to shape on the drawing: Tab and Shift+Tab move a dotted outline over the shapes of the page,
//! Enter selects the shape under it and Shift+Enter adds it to the selection. The focus is the window's: no undo step, no revision, in no file.
//!
//! The keys are read before egui reads them (`DiacraftApp::keyboard_input`), as egui would move its own focus with Tab. They are the walk's only while the drawing has the keyboard: in
//! every other case Tab and Enter go on as before, so F6 still leads to the panes and Alt or F10 to the ribbon, whatever is selected or has the focus.

use egui::{Context, Event, Id, Key, Painter, Pos2, Rect, Role, Sense, TouchPhase, Ui, Vec2, WidgetInfo, vec2};

use crate::app::DiacraftApp;
use crate::canvas::selection_words;
use crate::edit::overlay::paint::dotted;
use crate::edit::scene::Scene;
use crate::edit::{Cx, Tool};
use crate::window::theme::Tokens;

/// How far outside the shape's box, in points, the outline of the focus runs.
const OUTSET: f32 = 2.0;
/// The room left between a shape brought into view and the edge of the drawing area, in points: enough to show the outline.
const VIEW_ROOM: f32 = 4.0;
/// The most presses of Tab and Enter one frame acts on: more than a key that repeats gives while a slow frame waits, and a bound on what one frame does.
const MAX_PRESSES: usize = 64;

/// The walk over the shapes of the page: where the focus is, and the keys taken for it before egui read them.
#[derive(Default)]
pub(crate) struct FocusWalk {
    focus: Option<ShapeFocus>,
    /// The presses of Tab and Enter of this frame, in the order they came: the key, and whether Shift was held.
    keys: Vec<(Key, bool)>,
    /// The revision at which the focus was last held against the page, and the highest `ID` a click could select there then: a higher one is a new shape, which ends a walk.
    seen: (u64, u32),
    /// Whether a step of the walk happened since this was last asked for.
    stepped: bool,
}

/// The shape that has the focus, and whether a walk is on: true from Tab or Shift+Tab, false after Enter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ShapeFocus {
    pub(crate) page: u32,
    pub(crate) id: u32,
    pub(crate) walking: bool,
}

impl FocusWalk {
    /// The shape with the focus, if one has it.
    pub(crate) fn focus(&self) -> Option<ShapeFocus> {
        self.focus
    }

    /// Whether a step of the walk happened since this was last asked, and forgets it.
    pub(crate) fn take_step(&mut self) -> bool {
        std::mem::take(&mut self.stepped)
    }

    /// Ends the focus and the walk.
    pub(crate) fn end(&mut self) {
        self.focus = None;
        self.keys.clear();
    }
}

impl DiacraftApp {
    /// Reads Tab and Enter for the walk before egui does, and ends the focus on a press of the pointer, or on a change that takes its shape away.
    pub(super) fn shape_focus_input(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        self.ui.edit.focus_walk.keys.clear();
        self.settle_shape_focus();
        if events.iter().any(is_press) {
            self.ui.edit.focus_walk.end();
            return;
        }
        if !events.iter().any(|event| walk_key(event).is_some()) || !self.shape_walk_live(ctx) {
            return;
        }
        let mut focused = self.ui.edit.focus_walk.focus.is_some();
        let keys = &mut self.ui.edit.focus_walk.keys;
        events.retain(|event| {
            let Some((key, shift)) = walk_key(event) else { return true };
            // Enter is the walk's only while a shape has the focus, which a Tab before it in this frame gives.
            if key == Key::Enter && !focused {
                return true;
            }
            focused = true;
            if keys.len() < MAX_PRESSES {
                keys.push((key, shift));
            }
            false
        });
    }

    /// Acts on the keys [`DiacraftApp::shape_focus_input`] took, in the order they came.
    pub(super) fn shape_focus_keys(&mut self) {
        let keys = std::mem::take(&mut self.ui.edit.focus_walk.keys);
        for (key, shift) in keys {
            if key == Key::Enter {
                self.walk_enter(shift);
            } else {
                self.walk_step(shift);
            }
        }
    }

    /// Paints the dotted outline of the focused shape, a selected one too.
    pub(in crate::edit) fn paint_shape_focus(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(corners) = self.focus_corners(cx) else { return };
        painter.extend(dotted(cx, &outline(corners, OUTSET), t));
    }

    /// Names the focused shape to a screen reader: a list item over its box, with its text, else its name, and whether it is selected. It takes no pointer and no keyboard focus.
    pub(in crate::edit) fn shape_focus_accessibility(&self, ui: &Ui, cx: &Cx) {
        let Some(focus) = self.ui.edit.focus_walk.focus else { return };
        let (Some(corners), Some(doc)) = (self.focus_corners(cx), self.session.document()) else { return };
        let name = selection_words::called_of(doc, focus.page, focus.id);
        let selected = self.ui.edit.selection.contains(&focus.id);
        let rect = Rect::from_points(&corners);
        ui.interact(rect, Id::unique("edit-shape-focus"), Sense::hover())
            .widget_info(|| WidgetInfo::selected(Role::ListItem, true, selected, name.clone()));
    }

    /// The focused shape's box on the screen, where the focus is on the page `cx` draws.
    fn focus_corners(&self, cx: &Cx) -> Option<[Pos2; 4]> {
        let focus = self.ui.edit.focus_walk.focus.filter(|focus| focus.page == cx.page)?;
        let item = self.ui.edit.scene.as_ref().filter(|scene| scene.page == cx.page)?.get(focus.id)?;
        let corners = item.corners.map(|p| cx.screen_at(p));
        corners.iter().all(|p| p.x.is_finite() && p.y.is_finite()).then_some(corners)
    }

    /// Whether Tab and Enter are the walk's now: the drawing has the keyboard, with the Pointer Tool and nothing over the page, and the page has a shape a click could select.
    fn shape_walk_live(&mut self, ctx: &Context) -> bool {
        let edit = &self.ui.edit;
        let dragging = edit.gesture.is_some() || edit.tile.is_some() || edit.ruler.is_some();
        if dragging || edit.tool != Tool::Pointer || edit.auto.has_flyout() {
            return false;
        }
        let covered = self.presenting() || self.keyboard_taken(ctx) || self.menu_open(ctx) || self.mini_open(ctx);
        if covered || self.points_shown() || self.keytips_showing() || !self.ui.undo_list.state().is_null() {
            return false;
        }
        !self.walk_order().is_empty()
    }

    /// The shapes the walk goes through, back to front: those of the page on view that a click could select.
    fn walk_order(&mut self) -> Vec<u32> {
        let Some(page) = self.current_page() else { return Vec::new() };
        if !self.ensure_scene(page) {
            return Vec::new();
        }
        self.ui.edit.scene.as_ref().map(Scene::selectable_ids).unwrap_or_default()
    }

    /// Ends the focus when its page is not on view, or its shape is gone or can no longer be selected, and ends the walk when the page has a new shape.
    fn settle_shape_focus(&mut self) {
        let Some(focus) = self.ui.edit.focus_walk.focus else { return };
        if self.current_page() != Some(focus.page) {
            self.ui.edit.focus_walk.end();
            return;
        }
        let revision = self.session.revision();
        let (seen, highest) = self.ui.edit.focus_walk.seen;
        if seen == revision {
            return;
        }
        let order = self.walk_order();
        if !order.contains(&focus.id) {
            self.ui.edit.focus_walk.end();
            return;
        }
        let newest = order.iter().copied().max().unwrap_or(0);
        self.ui.edit.focus_walk.seen = (revision, newest);
        if newest > highest {
            self.ui.edit.focus_walk.focus = Some(ShapeFocus { walking: false, ..focus });
        }
    }

    /// Tab (`back` false) or Shift+Tab: the focus goes to the next shape, or the one before, and the view shows it.
    fn walk_step(&mut self, back: bool) {
        let order = self.walk_order();
        let Some(page) = self.current_page() else { return };
        let from = self.walk_from(page, &order);
        let Some(&id) = step(order.len(), from, back).and_then(|at| order.get(at)) else { return };
        self.ui.edit.focus_walk.focus = Some(ShapeFocus { page, id, walking: true });
        self.ui.edit.focus_walk.seen = (self.session.revision(), order.iter().copied().max().unwrap_or(0));
        self.ui.edit.focus_walk.stepped = true;
        self.bring_focus_into_view(id);
    }

    /// The place in `order` the walk goes on from: the shape with the focus, else the one selected last (a member counts as its group), else none.
    fn walk_from(&self, page: u32, order: &[u32]) -> Option<usize> {
        let place = |id: u32| order.iter().position(|other| *other == id);
        let focused = self.ui.edit.focus_walk.focus.filter(|focus| focus.page == page).and_then(|focus| place(focus.id));
        focused.or_else(|| {
            let last = *self.ui.edit.selection.last()?;
            place(self.ui.edit.scene.as_ref()?.root_of(last)?)
        })
    }

    /// Pans the view as little as brings the shape `id` wholly into the drawing area, at the same zoom.
    fn bring_focus_into_view(&mut self, id: u32) {
        let Some(corners) = self.scene_corners(id) else { return };
        self.with_view(|view, area| {
            let points = corners.map(|p| view.to_screen(area, p));
            if !points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
                return;
            }
            let shape = Rect::from_points(&points);
            if !area.contains_rect(shape) {
                view.pan_by(pan_into(shape, area.shrink(VIEW_ROOM)));
            }
        });
    }

    /// Enter (`add` false) or Shift+Enter: the focused shape becomes the selection, or is added to it. The focus stays and the walk is over.
    fn walk_enter(&mut self, add: bool) {
        let Some(focus) = self.ui.edit.focus_walk.focus else { return };
        let mut ids = if add { self.ui.edit.selection.clone() } else { Vec::new() };
        if !ids.contains(&focus.id) {
            ids.push(focus.id);
        }
        self.set_selection(focus.page, ids);
        self.ui.edit.focus_walk.focus = Some(ShapeFocus { walking: false, ..focus });
    }
}

/// Whether `event` is a press of the pointer: a button going down, or a finger coming down.
fn is_press(event: &Event) -> bool {
    matches!(event, Event::PointerButton { pressed: true, .. } | Event::Touch { phase: TouchPhase::Start, .. })
}

/// The key of `event` the walk reads, Tab or Enter going down with no modifier but Shift, and whether Shift was held.
fn walk_key(event: &Event) -> Option<(Key, bool)> {
    let Event::Key { key: key @ (Key::Tab | Key::Enter), pressed: true, modifiers, .. } = event else { return None };
    let other = modifiers.alt || modifiers.ctrl || modifiers.command || modifiers.mac_cmd;
    (!other).then_some((*key, modifiers.shift))
}

/// The place the walk goes to among `len`: the one after `from`, or before it, round the ends; with none, the first or, going back, the last. `None` when there is nothing to walk.
fn step(len: usize, from: Option<usize>, back: bool) -> Option<usize> {
    let last = len.checked_sub(1)?;
    Some(match (from, back) {
        (Some(at), false) if at < last => at + 1,
        (_, false) => 0,
        (Some(0) | None, true) => last,
        (Some(at), true) => at.min(len) - 1,
    })
}

/// The corners of a shape's box on the screen pushed `by` points out along its sides, closed: the first point again at the end. A box with no width or no height is widened across
/// its other side.
fn outline(corners: [Pos2; 4], by: f32) -> [Pos2; 5] {
    let [c0, c1, c2, c3] = corners;
    let (mut along, mut up) = ((c1 - c0).normalized(), (c3 - c0).normalized());
    if along == Vec2::ZERO {
        along = if up == Vec2::ZERO { Vec2::X } else { up.rot90() };
    }
    if up == Vec2::ZERO {
        up = along.rot90();
    }
    let first = c0 - (along + up) * by;
    [first, c1 + (along - up) * by, c2 + (along + up) * by, c3 + (up - along) * by, first]
}

/// How far the picture moves, in points, so that `shape` lies in `room`: the least distance. A shape wider or taller than the room comes to cover it.
fn pan_into(shape: Rect, room: Rect) -> Vec2 {
    vec2(shift(shape.left(), shape.right(), room.left(), room.right()), shift(shape.top(), shape.bottom(), room.top(), room.bottom()))
}

/// The least move of the span `lo..hi` that puts it inside `from..to`, or makes it cover that span when it is longer.
fn shift(lo: f32, hi: f32, from: f32, to: f32) -> f32 {
    let (to_start, to_end) = (from - lo, to - hi);
    0.0_f32.max(to_start.min(to_end)).min(to_start.max(to_end))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/keyboard/shape_focus/tests.rs"]
mod tests;
