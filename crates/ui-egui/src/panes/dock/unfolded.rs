//! A folded pane that stands open: over the drawing beside its strip, where it moves nothing. The pointer that rests on the strip opens it, and so do a click, a tap, F6 and a
//! command that shows the pane. It folds again a moment after the pointer has left it (`hiding.rs`).

use diacraft_i18n::{context_text, tl};
use egui::{Area, Context, CursorIcon, Event, Id, Key, LayerId, Order, Rect, Sense, Shadow, Stroke, StrokeKind, Ui, UiBuilder, pos2};

use super::docks::StripPart;
use super::hiding::Seen;
use super::{Side, below_sizes, room};
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::stencils::metrics;
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;
use crate::window::widgets;

/// How thick the edge is that a drag moves to make the open pane larger, and the least thickness it is given, in points.
const EDGE: f32 = 5.0;
const LEAST: f32 = 120.0;

impl DiacraftApp {
    /// Opens `pane` where it docks or floated last, and over the drawing when it is folded there.
    pub(crate) fn show_pane(&mut self, pane: Pane) {
        self.ui.panes.open(pane);
        self.unfold(Window::Pane(pane));
    }

    /// Opens `window` over the drawing when it is docked and folded, on top of its space: a program, a key or a menu showed it. It stays until the pointer has been in it and left, or
    /// something beside it is pressed.
    pub(crate) fn unfold(&mut self, window: Window) {
        if !self.is_folded(window) {
            return;
        }
        if let Window::Pane(pane) = window {
            self.ui.panes.raise(pane);
        }
        self.ui.panes.docks.hiding.bring(window, true);
    }

    /// Opens `window`, whose part of the strip was pressed: by a finger or a key it stays, by the pointer it goes as it does when the pointer rested there. A key gives it the keyboard.
    pub(super) fn unfold_by_a_press(&mut self, ctx: &Context, window: Window) {
        let (key, finger) = ctx.input(|i| {
            (
                i.key_pressed(Key::Enter) || i.key_pressed(Key::Space),
                i.any_touches() || i.events.iter().any(|event| matches!(event, Event::Touch { .. })),
            )
        });
        self.ui.panes.docks.hiding.bring(window, key || finger);
        if key {
            self.ui.panes.docks.takes_keyboard = Some(window);
        }
        ctx.request_repaint();
    }

    /// F6 comes to `window`, which is folded: it opens and takes the keyboard.
    pub(crate) fn unfold_for_the_keyboard(&mut self, ctx: &Context, window: Window) {
        self.unfold(window);
        self.ui.panes.docks.takes_keyboard = Some(window);
        ctx.request_repaint();
    }

    /// The folded window that stands open, drawn over the drawing when everything under it is, and the time after which it opens or folds.
    pub(crate) fn unfolded_window(&mut self, ctx: &Context, t: &Tokens) {
        let now = self.clock.now();
        let hiding = &self.ui.panes.docks.hiding;
        // It was closed, floated, docked elsewhere or told to stay since the last frame.
        if hiding.window().is_some_and(|window| !self.is_folded(window) || self.strip_part_of(window).is_none()) {
            self.ui.panes.docks.hiding.fold();
        }
        let rests = self.part_under_the_pointer(ctx);
        let opens = self.ui.panes.docks.hiding.rest(rests, now);
        if let Some(part) = self.ui.panes.docks.hiding.window().and_then(|window| self.strip_part_of(window)) {
            let area = self.draw_unfolded(ctx, t, part);
            self.ui.panes.docks.hiding.drawn_in(area);
            let seen = self.seen_of_unfolded(ctx, part, area);
            let folds = self.ui.panes.docks.hiding.watch(seen, now);
            if self.ui.panes.docks.hiding.window().is_none() {
                ctx.request_repaint();
            }
            if let Some(wait) = folds {
                ctx.request_repaint_after(wait);
            }
        }
        if let Some(wait) = opens {
            ctx.request_repaint_after(wait);
        }
    }

    /// Whether `window`, the one on top of its space, stands open, with this tab in front or another.
    pub(super) fn is_unfolded(&self, window: Window) -> bool {
        self.ui.panes.docks.hiding.window().and_then(|open| self.on_top_with(open)) == Some(window)
    }

    /// The window on top of the space `window` is in, which is the window itself for the Shapes window. `None` for a pane that is not docked.
    fn on_top_with(&self, window: Window) -> Option<Window> {
        match window {
            Window::Shapes => Some(window),
            Window::Pane(pane) => self.ui.panes.space_of(pane)?.on_top().map(Window::Pane),
        }
    }

    /// The part of a strip that stands for `window`: for a pane, the one of its space, whichever of its tabs is on top.
    fn strip_part_of(&self, window: Window) -> Option<StripPart> {
        let on_top = self.on_top_with(window)?;
        self.ui.panes.docks.frame.strips.iter().find(|part| part.window == on_top).copied()
    }

    /// The folded window whose part of a strip the pointer rests on: nothing lies over the strip there, no button is down, and no menu or dialog is open.
    fn part_under_the_pointer(&self, ctx: &Context) -> Option<Window> {
        let strips = &self.ui.panes.docks.frame.strips;
        if strips.is_empty() || self.menu_open(ctx) || self.is_modal_open() || ctx.input(|i| i.pointer.any_down() || i.any_touches()) {
            return None;
        }
        let part = strips.iter().find(|part| ctx.read_response(part.id).is_some_and(|resp| resp.contains_pointer()))?;
        Some(part.window)
    }

    /// What this frame saw of the open window, which stands in `area` beside its `part` of the strip.
    fn seen_of_unfolded(&mut self, ctx: &Context, part: StripPart, area: Rect) -> Seen {
        let (pointer, pressed, began) = ctx.input(|i| {
            let pressed = i.pointer.any_pressed().then(|| i.pointer.interact_pos()).flatten();
            (i.pointer.hover_pos(), pressed, i.pointer.press_origin().filter(|_| i.pointer.any_down()))
        });
        let holds = |at| area.contains(at) || part.rect.contains(at);
        // A button that went down beside it, as in a drag on the page, holds nothing of it.
        let down = began.is_some_and(holds);
        let focused = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id));
        // A box with a value that was not sent has the keyboard as well, and so have a grid and a topic, which are no widgets with the focus.
        let keys = focused.is_some_and(|resp| resp.layer_id == layer())
            || match part.window {
                Window::Pane(Pane::ExternalData) => self.external_data_keys_held(),
                Window::Pane(Pane::Help) => self.help_keys_held(),
                Window::Pane(_) => self.pane_keys_held(),
                Window::Shapes => false,
            };
        let menu = self.menu_open(ctx);
        let drags = self.ui.touch.finger_on_a_tile() || self.ui.panes.docks.drag.is_some();
        let typed = part.window == Window::Pane(Pane::Comments) && self.comment_is_typed();
        Seen {
            inside: pointer.is_some_and(holds),
            keys,
            busy: menu || down || drags || typed || self.is_modal_open(),
            pressed_beside: !menu && (pressed.is_some_and(|at| !holds(at)) || self.ui.touch.finger_on_the_drawing()),
        }
    }

    /// Where the open window of `part` stands: beside its strip, over the drawing, as long as the strip. It never lies over the ribbon or the status bar.
    fn unfolded_area(&self, ctx: &Context, part: StripPart) -> Rect {
        let docks = &self.ui.panes.docks;
        let side = part.side;
        let outer = docks.frame.outer.unwrap_or(ctx.content_rect());
        let strip_at = |side: Side| docks.frame.strips.iter().filter(|other| other.side == side).map(|other| other.rect).reduce(Rect::union);
        let strip = strip_at(side).unwrap_or(part.rect);
        // The strip that faces it stays free, so that the pointer can go to it.
        let free = match side {
            Side::Left => strip_at(Side::Right).map_or(outer.right(), |facing| facing.left()) - strip.right(),
            Side::Right => strip.left() - strip_at(Side::Left).map_or(outer.left(), |facing| facing.right()),
            Side::Top => strip_at(Side::Bottom).map_or(outer.bottom(), |facing| facing.top()) - strip.bottom(),
            Side::Bottom => strip.top() - strip_at(Side::Top).map_or(outer.top(), |facing| facing.bottom()),
        };
        let thick = self.thickness_of(ctx, part, outer).max(LEAST).min(free.max(0.0));
        match side {
            Side::Left => Rect::from_min_max(strip.right_top(), pos2(strip.right() + thick, strip.bottom())),
            Side::Right => Rect::from_min_max(pos2(strip.left() - thick, strip.top()), strip.left_bottom()),
            Side::Top => Rect::from_min_max(strip.left_bottom(), pos2(strip.right(), strip.bottom() + thick)),
            Side::Bottom => Rect::from_min_max(pos2(strip.left(), strip.top() - thick), strip.right_top()),
        }
    }

    /// How thick the open window of `part` is: as a person made it, or as it was docked, else as it would open in `outer`, the room of the docks.
    fn thickness_of(&self, ctx: &Context, part: StripPart, outer: Rect) -> f32 {
        let docks = &self.ui.panes.docks;
        let (side, at) = (part.side, part.side.index());
        if let Window::Pane(_) = part.window {
            let usual = if side.is_upright() { room::DEFAULT_W } else { below_sizes(outer.height()).0 };
            return docks.wanted[at].or(docks.frame.thick[at]).unwrap_or(usual);
        }
        if !side.is_upright() {
            return docks.shapes_wanted[at].unwrap_or(metrics::heights(outer.height()).0);
        }
        // The docked window has the gap at the edge of the program's window in its size.
        let m = metrics::at(ctx.pixels_per_point());
        docks.shapes_wanted[at].map_or(m.starting_width(ctx.content_rect().width()), |wide| wide - m.left)
    }

    /// Draws the open window of `part`, with its frame. → where it stands.
    fn draw_unfolded(&mut self, ctx: &Context, t: &Tokens, part: StripPart) -> Rect {
        let rect = self.unfolded_area(ctx, part);
        let fresh = !ctx.memory(|m| m.areas().visible_last_frame(&layer()));
        Area::new(layer().id).order(layer().order).fixed_pos(rect.min).constrain(false).fade_in(false).show(ctx, |ui| {
            // The frame takes the pointer where the content does not, so that nothing under it is clicked or dragged.
            let (_, back) = ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
            widgets::name_button(&back, true, &tl!("{title} window").replace("{title}", context_text("ribbon", part.window.title())));
            let shadow = Shadow { offset: [0, 2], blur: 10, spread: 0, color: t.page_shadow };
            ui.painter().add(shadow.as_shape(rect, 0.0));
            ui.painter().rect(rect, 0.0, t.panel_fill, Stroke::new(1.0, t.separator), StrokeKind::Outside);
            let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
            child.set_clip_rect(rect);
            match part.window {
                Window::Shapes => self.shapes_unfolded(&mut child, t, rect),
                Window::Pane(pane) => {
                    if let Some(space) = self.ui.panes.space_of(pane).cloned() {
                        self.ui.panes.drawn_docked.push(pane);
                        self.draw_space(&mut child, t, &space, rect);
                    }
                }
            }
            self.size_unfolded(ui, part, rect);
        });
        if fresh {
            ctx.move_to_top(layer());
            ctx.request_repaint();
        }
        self.note("panes.unfolded", rect, true);
        rect
    }

    /// The edge of the open window that lies over the drawing: a drag makes the window larger or smaller, and it has that size the next time.
    fn size_unfolded(&mut self, ui: &Ui, part: StripPart, rect: Rect) {
        let side = part.side;
        let edge = match side {
            Side::Left => rect.with_min_x(rect.right() - EDGE),
            Side::Right => rect.with_max_x(rect.left() + EDGE),
            Side::Top => rect.with_min_y(rect.bottom() - EDGE),
            Side::Bottom => rect.with_max_y(rect.top() + EDGE),
        };
        let resp = ui.interact(edge, ui.scope_id().with("panes_unfolded_edge"), Sense::drag());
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(if side.is_upright() { CursorIcon::ResizeHorizontal } else { CursorIcon::ResizeVertical });
        }
        let Some(at) = resp.interact_pointer_pos().filter(|_| resp.dragged()) else { return };
        let thick = match side {
            Side::Left => at.x - rect.left(),
            Side::Right => rect.right() - at.x,
            Side::Top => at.y - rect.top(),
            Side::Bottom => rect.bottom() - at.y,
        };
        let docks = &mut self.ui.panes.docks;
        match part.window {
            Window::Shapes => {
                let gap = if side.is_upright() { metrics::at(ui.ctx().pixels_per_point()).left } else { 0.0 };
                docks.shapes_wanted[side.index()] = Some(thick.max(LEAST) + gap);
            }
            Window::Pane(_) => docks.wanted[side.index()] = Some(thick.max(LEAST)),
        }
        ui.ctx().request_repaint();
    }
}

/// The layer of the open window: over the drawing, and under menus and dialogs.
fn layer() -> LayerId {
    LayerId::new(Order::Middle, Id::unique("panes_unfolded"))
}
