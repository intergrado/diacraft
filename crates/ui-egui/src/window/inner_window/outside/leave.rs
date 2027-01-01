//! How a window leaves the program's window and comes back: let go beyond its edge, sent out by a command, dragged back over it, or lost with its screen.

use egui::{Context, Event, Pos2, Rect, Vec2, pos2, vec2};

use super::{Stand, desk::Desk};
use crate::app::DiacraftApp;
use crate::window::inner_window::{FloatAsk, Place, Window};

/// The widest and the highest a window outside the program's is opened, in points: a person makes it as large as the system lets them.
const MOST: f32 = 2400.0;

impl DiacraftApp {
    /// Whether `window` can stand outside the program's window here.
    pub(crate) fn can_leave(&self, window: Window) -> bool {
        window.can_float() && self.may_leave(window).is_ok()
    }

    /// Whether `window`, which can float, can stand outside the program's window here, or why not. A browser has no second window, and where the system tells no places no master could be
    /// dragged from one window to the other.
    pub(in crate::window::inner_window) fn may_leave(&self, window: Window) -> Result<(), String> {
        let ground = self.ui.panes.outside.ground;
        if !ground.windows {
            Err("the program has one window here, and every pane stays in it".to_owned())
        } else if ground.keeps_panes_inside() {
            Err("every pane stays in the program's window here because a separate pane can stop responding on Wayland when the program's window is covered"
                .to_owned())
        } else if window == Window::Shapes && ground.desk.is_none() {
            Err("the Shapes window stays in the program's window here: the desktop tells no program where its windows are, so no master could be dragged to the page"
                .to_owned())
        } else {
            Ok(())
        }
    }

    /// Takes `window` out of the program's window when its title was let go beyond the edge, at `pointer`, with the window's corner at `corner` (points of the program's window).
    /// → whether it left. A window that cannot leave stays as it is.
    pub(crate) fn let_go_beyond_the_edge(&mut self, ctx: &Context, window: Window, pointer: Pos2, corner: Pos2) -> bool {
        if ctx.content_rect().contains(pointer) || !self.can_leave(window) {
            return false;
        }
        let floats = &self.ui.panes.floats;
        let size = floats.wanted(window).map(|place| place.size).or_else(|| floats.docked_size(window));
        self.leave_window(window, FloatAsk { width: size.map(|s| s.x), height: size.map(|s| s.y), x: Some(corner.x), y: Some(corner.y) });
        true
    }

    /// Takes `window` out of the program's window, opening it when it is closed, or moves one that is out. The asker names the corner in points of the program's window, which may
    /// lie beyond its edges, and the size. What is left out is where and as large as it stood outside last, else a place beside the program's window with room for it, else where
    /// it stands.
    pub(crate) fn leave_window(&mut self, window: Window, ask: FloatAsk) {
        if !self.ui.panes.floats.is_floating(window) {
            self.float_window(window, FloatAsk::default());
        }
        let Some(inside) = self.ui.panes.floats.place(window) else { return };
        let ground = self.ui.panes.outside.ground;
        let stood = self.ui.panes.floats.stood_outside(window);
        let size = stood.map_or(inside.size, |stand| stand.size);
        let size = vec2(ask.width.unwrap_or(size.x), ask.height.unwrap_or(size.y)).max(window.least_outside()).min(Vec2::splat(MOST));
        let base = match (stood.filter(|stand| self.ui.panes.outside.screens.reach(stand)).and_then(|stand| stand.corner), ground.desk) {
            (Some(corner), Some(desk)) => desk.to_window(corner),
            (None, Some(desk)) if ask.x.is_none() && ask.y.is_none() => {
                let beside = self.ui.panes.outside.screens.room_beside(desk.rect(ground.size), size * desk.unit);
                beside.map_or(inside.pos, |at| desk.to_window(at))
            }
            _ => inside.pos,
        };
        let at = pos2(ask.x.unwrap_or(base.x), ask.y.unwrap_or(base.y));
        let corner = ground.desk.map(|desk| desk.to_desk(at));
        self.ui.panes.floats.leave(window, Stand::new(corner, size, ground.unit));
    }

    /// Brings `window` back into the program's window, where it floated last.
    pub(super) fn bring_inside(&mut self, window: Window) {
        self.ui.panes.floats.come_in(window);
        self.forget_the_move(window);
    }

    /// Forgets that the system moves `window`: the window that was moved is gone.
    pub(super) fn forget_the_move(&mut self, window: Window) {
        if self.ui.panes.outside.moving.is_some_and(|(moved, _)| moved == window) {
            self.ui.panes.outside.moving = None;
        }
    }

    /// Brings `window` back into the program's window after a person dragged it there and let it go with its corner at `corner`, in points of the program's window.
    fn let_go_inside(&mut self, window: Window, corner: Pos2, size: Vec2) {
        self.bring_inside(window);
        self.ui.panes.floats.set(window, Place::new(corner, size));
    }

    /// Follows a window that the system moves: its title was dragged, and the system keeps the pointer until it is let go. The first word of the pointer after the window has moved
    /// says that it was. Let go over the program's window, the window comes back into it. → whether it did.
    pub(super) fn follow_the_move(&mut self, ctx: &Context, window: Window) -> bool {
        let Some((_, from)) = self.ui.panes.outside.moving.filter(|(moved, _)| *moved == window) else { return false };
        let (Some(desk), Some(home)) = (Desk::of(ctx), self.ui.panes.outside.ground.desk) else { return false };
        let (at, pressed) = ctx.input(|i| {
            let at = i.events.iter().rev().find_map(|event| match event {
                Event::PointerMoved(at) | Event::PointerButton { pos: at, .. } => Some(*at),
                _ => None,
            });
            (at, i.pointer.any_pressed())
        });
        let Some(at) = at else { return false };
        if pressed {
            // Another drag begins: the one before ended with no word of it.
            self.ui.panes.outside.moving = None;
            return false;
        }
        if desk.corner == from {
            return false;
        }
        self.ui.panes.outside.moving = None;
        let pointer = home.to_window(desk.to_desk(at));
        if !Rect::from_min_size(Pos2::ZERO, self.ui.panes.outside.ground.size).contains(pointer) {
            return false;
        }
        self.let_go_inside(window, home.to_window(desk.corner), ctx.content_rect().size());
        true
    }

    /// Notes that the system moves `window`, which is drawn now, because its title was dragged. The move begins at the place that the system says it has: the corner that its stand keeps
    /// may be a dot or two beside it ([`Stand::follow`]), and a window that has not moved yet would seem to have been let go.
    pub(super) fn note_the_move(&mut self, ctx: &Context, window: Window) {
        self.ui.panes.outside.moving = Desk::of(ctx).map(|desk| (window, desk.corner));
    }
}
