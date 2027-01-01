//! A press on a tab that moves its drawing along the row, or, by a finger, scrolls the row.
//!
//! A mouse drags a tab at once. A finger that moves scrolls the row, and a finger that has rested long lifts the tab, so that a move from there carries it. The
//! order changes nothing in a drawing and is no undo step.

use egui::style::ScrollAnimation;
use egui::{Context, CornerRadius, Key, Modifiers, Pos2, Rect, Ui, pos2, vec2};
use serde_json::json;

use super::ViewId;
use crate::app::DiacraftApp;
use crate::state::drawings::{DrawingId, Tab, drop_place};
use crate::window::theme::Tokens;

/// How near an end of a full row a lifted tab's pointer rests for the row to scroll, in points.
const EDGE: f32 = 24.0;

/// How fast the row then scrolls, in points a second.
const EDGE_SPEED: f32 = 360.0;

/// A press on a tab that may move its drawing.
pub(crate) struct TabDrag {
    drawing: DrawingId,
    view: ViewId,
    origin: Pos2,
    finger: bool,
    grip: Grip,
}

/// What a pressed tab does with the pointer.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Grip {
    /// A finger moved: the row scrolls with it.
    Scroll,
    /// Held, by a finger that has rested long or by a mouse button: a move from here lifts the tab.
    Held,
    /// The tab follows the pointer.
    Lifted,
}

/// The row as this frame laid it out.
pub(super) struct Places<'a> {
    /// The whole row: a drop outside it leaves the order.
    pub(super) row: Rect,
    /// The part of the row the tabs scroll in.
    pub(super) view: Rect,
    pub(super) tabs: &'a [(Tab, Rect)],
    pub(super) scrolls: bool,
}

impl TabDrag {
    /// Whether a tab of `drawing` follows the pointer now.
    pub(super) fn lifts(&self, drawing: DrawingId) -> bool {
        self.grip == Grip::Lifted && self.drawing == drawing
    }
}

impl DiacraftApp {
    /// A drag of the tab `tab` begins: by a finger it scrolls the row, by a mouse it takes the tab.
    pub(super) fn begin_tab_drag(&mut self, ctx: &Context, tab: Tab, finger: bool) {
        let grip = if finger { Grip::Scroll } else { Grip::Held };
        self.hold(ctx, tab, finger, grip);
    }

    /// A finger has rested on the tab `tab`: a move from here lifts it.
    pub(super) fn hold_tab(&mut self, ctx: &Context, tab: Tab) {
        self.hold(ctx, tab, true, Grip::Held);
    }

    fn hold(&mut self, ctx: &Context, tab: Tab, finger: bool, grip: Grip) {
        let Some(origin) = ctx.input(|i| i.pointer.press_origin().or(i.pointer.interact_pos())) else { return };
        self.drawings.tab_drag = Some(TabDrag { drawing: tab.drawing, view: tab.view, origin, finger, grip });
    }

    /// Escape while a tab is held or lifted: the order stays, and the key is not the drawing's (its selection stays). → whether a drag took the key.
    pub(super) fn tab_drag_escape(&mut self, ctx: &Context) -> bool {
        // A drag whose button is up already, one the row no longer draws among them, takes no key.
        if self.drawings.tab_drag.as_ref().is_none_or(|drag| drag.grip == Grip::Scroll) || !ctx.input(|i| i.pointer.primary_down()) {
            return false;
        }
        if !ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            return false;
        }
        self.drawings.tab_drag = None;
        true
    }

    /// Follows the press through one frame, once the tabs are drawn.
    pub(super) fn follow_tab_drag(&mut self, ui: &mut Ui, t: &Tokens, places: &Places<'_>) {
        let Some(mut drag) = self.drawings.tab_drag.take() else { return };
        let (down, released, at, moved) =
            ui.input(|i| (i.pointer.primary_down(), i.pointer.primary_released(), i.pointer.interact_pos(), i.pointer.delta().x));
        // A release that no frame of the row saw leaves the order.
        let Some(at) = at.filter(|_| down || released) else { return };
        let reach = ui.ctx().options(|o| o.input_options.max_click_dist);
        match drag.grip {
            Grip::Scroll => ui.scroll_with_delta_animation(vec2(moved, 0.0), ScrollAnimation::none()),
            Grip::Held if at.distance(drag.origin) > reach => {
                drag.grip = Grip::Lifted;
                egui::Popup::close_all(ui.ctx());
            }
            // A press of a mouse that moved less than a drag stays a press. A finger that rested has the tab's menu.
            Grip::Held if released && !drag.finger => self.show_view_of_row(drag.view),
            Grip::Held | Grip::Lifted => {}
        }
        if drag.grip == Grip::Lifted {
            self.carry_tab(ui, t, &drag, at, released, places);
        }
        if !released {
            self.drawings.tab_drag = Some(drag);
        }
    }

    /// A lifted tab: marks where it would land, scrolls the row at its ends, and moves the drawing when it is let go on the row.
    fn carry_tab(&mut self, ui: &mut Ui, t: &Tokens, drag: &TabDrag, at: Pos2, released: bool, places: &Places<'_>) {
        let groups = groups(places.tabs);
        let Some(from) = groups.iter().position(|(drawing, _)| *drawing == drag.drawing) else { return };
        let middles: Vec<f32> = groups.iter().map(|(_, room)| room.center().x).collect();
        let to = places.row.contains(at).then(|| drop_place(&middles, from, at.x));
        if released {
            if let Some(to) = to.filter(|to| *to != from) {
                let params = json!({"drawing": drag.drawing.0.get(), "to": to + 1});
                if let Err(error) = self.execute("window.moveDrawing", &params) {
                    self.say_failure(&error);
                }
                ui.ctx().request_repaint();
            }
            return;
        }
        if let Some(to) = to {
            let others: Vec<Rect> = groups.iter().enumerate().filter(|(i, _)| *i != from).map(|(_, (_, room))| *room).collect();
            paint_landing(ui, t, &others, to);
        }
        if places.scrolls && places.row.contains(at) {
            scroll_at_the_ends(ui, places.view, at);
        }
    }
}

/// The room of each drawing's tabs, in the order of the row: the windows of one drawing stand together.
fn groups(tabs: &[(Tab, Rect)]) -> Vec<(DrawingId, Rect)> {
    let mut groups: Vec<(DrawingId, Rect)> = Vec::new();
    for (tab, rect) in tabs {
        match groups.last_mut() {
            Some((drawing, room)) if *drawing == tab.drawing => *room = room.union(*rect),
            _ => groups.push((tab.drawing, *rect)),
        }
    }
    groups
}

/// The line between two drawings' tabs where the one being carried would land: at `to` among `others`.
fn paint_landing(ui: &Ui, t: &Tokens, others: &[Rect], to: usize) {
    let Some(last) = others.last() else { return };
    let x = others.get(to).map_or(last.right() + 1.0, |next| next.left() - 1.0);
    ui.painter().rect_filled(Rect::from_min_max(pos2(x - 1.0, last.top()), pos2(x + 1.0, last.bottom())), CornerRadius::ZERO, t.accent);
}

/// The row scrolls while the pointer of a lifted tab rests at one of its ends.
fn scroll_at_the_ends(ui: &Ui, view: Rect, at: Pos2) {
    let step = EDGE_SPEED * ui.input(|i| i.stable_dt).min(0.1);
    let by = if at.x < view.left() + EDGE {
        step
    } else if at.x > view.right() - EDGE {
        -step
    } else {
        return;
    };
    ui.scroll_with_delta_animation(vec2(by, 0.0), ScrollAnimation::none());
    ui.ctx().request_repaint();
}
