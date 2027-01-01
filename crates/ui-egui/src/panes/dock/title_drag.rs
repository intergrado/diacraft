//! A title that is held: the pane under it docks where the pointer is just inside an edge of the drawing area, and floats elsewhere, in every frame of the drag. So it stands
//! in its place, at its size, before it is let go. Escape puts everything back.
//!
//! The title only starts the drag. Each frame reads the pointer before anything is drawn, because the title is drawn in another place as soon as the pane docks or floats.

use egui::{Context, Key, Modifiers, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2, vec2};

use super::{Side, Space, landing};
use crate::app::DiacraftApp;
use crate::commands::shortcuts::consume_exact;
use crate::panes::{HEAD_H, Pane};
use crate::window::inner_window::{FloatAsk, Place, Window};
use crate::window::theme::Tokens;

/// The highest header of a floating window, that of the Shapes window, in points.
const HIGHEST_HEAD: f32 = 36.0;
/// The room of the buttons at the right end of a header, in points.
const BUTTONS_W: f32 = 44.0;

/// A title that is held.
pub(crate) struct TitleDrag {
    window: Window,
    /// Where the pointer holds the window, from its top left corner.
    hold: Vec2,
    /// Where the pointer was last.
    at: Pos2,
    /// The place the window came from, while it has not left it: with the pointer over it nothing changes.
    home: Option<Rect>,
    /// The drawing area without the window that is held, which would push its edge from under the pointer.
    area: Option<Rect>,
    before: Before,
}

/// How the windows stood when the drag began.
struct Before {
    open: Vec<Pane>,
    spaces: Vec<Space>,
    /// Where the held window floated, or the side at which it was docked.
    place: Option<Place>,
    side: Side,
    shapes_hide: bool,
}

impl TitleDrag {
    /// The window whose title is held.
    pub(crate) fn window(&self) -> Window {
        self.window
    }
}

impl DiacraftApp {
    /// The title of `window`, which stands in `whole`, is dragged from here on.
    pub(crate) fn hold_title(&mut self, ui: &Ui, window: Window, whole: Rect) {
        let Some(press) = ui.input(|i| i.pointer.press_origin().or(i.pointer.latest_pos())) else { return };
        let panes = &self.ui.panes;
        let docked = panes.side_of(window);
        let home = docked.map(|side| {
            let dock = panes.docks.frame.docks[side.index()].filter(|_| window != Window::Shapes && !self.is_folded(window));
            dock.map_or(whole, |dock| dock.union(whole))
        });
        let before = Before {
            open: self.open_panes(),
            spaces: panes.spaces.clone(),
            place: panes.floats.wanted(window),
            side: panes.docks.home(window),
            shapes_hide: panes.docks.shapes_hides,
        };
        let area = panes.docks.frame.area;
        self.ui.panes.docks.drag = Some(TitleDrag { window, hold: press - whole.min, at: press, home, area, before });
        ui.ctx().request_repaint();
    }

    /// Before anything of a frame is drawn or takes a key: the window whose title is held goes where the pointer says. Escape takes the drag back.
    pub(crate) fn advance_title_drag(&mut self, ctx: &Context) {
        let Some(mut drag) = self.ui.panes.docks.drag.take() else { return };
        if ctx.input_mut(|i| consume_exact(i, Modifiers::NONE, Key::Escape)) {
            self.take_title_back(&drag);
            return;
        }
        // A program closed the window under the pointer.
        if self.ui.panes.side_of(drag.window).is_none() && !self.ui.panes.floats.is_floating(drag.window) {
            return;
        }
        let (held, at) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos()));
        drag.at = at.unwrap_or(drag.at);
        self.follow_title(&mut drag);
        if held {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            self.ui.panes.docks.drag = Some(drag);
        } else {
            self.end_title_drag(ctx, drag.window, drag.at, drag.at - drag.hold);
            // A window let go floating keeps the dock it had before it was dragged.
            if self.ui.panes.floats.is_floating(drag.window) {
                self.ui.panes.docks.note_home(drag.window, drag.before.side);
            }
        }
    }

    /// Puts the window whose title is held where the pointer says.
    fn follow_title(&mut self, drag: &mut TitleDrag) {
        let window = drag.window;
        let floating = self.ui.panes.floats.is_floating(window);
        if floating || drag.home.is_some() {
            // The last frame drew the drawing without the window, or with it in the place it came from.
            drag.area = self.ui.panes.docks.frame.area;
        }
        if drag.home.is_some_and(|home| home.contains(drag.at)) {
            return;
        }
        let docked = self.ui.panes.side_of(window);
        match drag.area.and_then(|area| landing::side_at(area, drag.at)) {
            // The edge beside its own dock is still the place it came from, and an edge it docked at stays under the pointer.
            Some(side) if docked == Some(side) => return,
            Some(side) => self.dock_window_at(window, side),
            None if window.can_float() => {
                if !floating {
                    self.float_window(window, FloatAsk::default());
                    drag.hold = self.hold_on_head(window, drag.hold);
                }
                self.ui.panes.floats.move_to(window, drag.at - drag.hold);
            }
            // Help does not float: away from an edge it stands where it was.
            None if docked != Some(drag.before.side) => self.take_title_back(drag),
            None => {}
        }
        drag.home = None;
    }

    /// Where the pointer holds `window` now that it floats: a title that ran up the left edge of the pane, or along a dock wider than the window, is held by the header over its body.
    fn hold_on_head(&self, window: Window, hold: Vec2) -> Vec2 {
        held_by_the_header(self.ui.panes.floats.place(window).map_or(0.0, |place| place.size.x), hold)
    }

    /// The title of `window` was let go at `pointer`, after the window was put where the pointer said. `corner` is where its top left corner would be, not held inside the program's window.
    /// Let go beyond the edge of the program's window, it leaves it (`inner_window/outside/leave.rs`).
    pub(crate) fn end_title_drag(&mut self, ctx: &Context, window: Window, pointer: Pos2, corner: Pos2) {
        self.let_go_beyond_the_edge(ctx, window, pointer, corner);
        // Held beyond the edge of the program's window it is shown at the edge, and there it is put. One that has left comes back to there.
        if let Some(wanted) = self.ui.panes.floats.wanted(window) {
            self.ui.panes.floats.move_to(window, wanted.fitted(window.least(), ctx.content_rect()).pos);
        }
        if window == Window::Pane(Pane::ExternalData)
            && let Some(side) = self.ui.panes.side_of(window)
        {
            self.keep_external_data_place(side);
        }
        ctx.request_repaint();
    }

    /// Puts everything back as it stood when `drag` began. Where a program opened or closed a pane meanwhile, only the window that is held goes back.
    fn take_title_back(&mut self, drag: &TitleDrag) {
        let (window, before) = (drag.window, &drag.before);
        if let Some(place) = before.place {
            self.float_window(window, FloatAsk::default());
            self.ui.panes.floats.set(window, place);
        } else {
            self.dock_window_at(window, before.side);
        }
        if self.open_panes() == before.open {
            self.ui.panes.spaces.clone_from(&before.spaces);
        }
        self.ui.panes.docks.note_home(window, before.side);
        self.ui.panes.docks.shapes_hides = before.shapes_hide;
    }

    /// The panes that are open, docked or floating.
    fn open_panes(&self) -> Vec<Pane> {
        Pane::ALL.into_iter().filter(|pane| self.ui.panes.is_open(*pane)).collect()
    }

    /// Outlines `window`, drawn docked in `rect`, while its title is held there, so that a person sees where it lands.
    pub(crate) fn mark_held(&mut self, ui: &Ui, t: &Tokens, window: Window, rect: Rect) {
        let held = self.ui.panes.docks.drag.as_ref().is_some_and(|drag| drag.window == window && drag.home.is_none());
        if held {
            ui.painter().rect_stroke(rect, 0.0, Stroke::new(2.0, t.accent), StrokeKind::Inside);
            self.note("panes.held", rect, true);
        }
    }
}

/// Where the pointer holds a window `wide` points wide, from its top left corner, when it held it at `hold` before: there while that is on the header beside its buttons, else on the
/// header as near to it as it goes.
fn held_by_the_header(wide: f32, hold: Vec2) -> Vec2 {
    let most = (wide - BUTTONS_W).max(HEAD_H);
    if hold.y <= HIGHEST_HEAD && hold.x <= most { hold } else { vec2(hold.x.clamp(HEAD_H, most), HEAD_H / 2.0) }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/dock/title_drag/kani_proofs.rs"]
mod kani_proofs;
