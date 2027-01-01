//! What the program does with floating windows: a title that is dragged (`panes/dock/title_drag.rs`), a menu choice and the command `window.paneFloat` float or dock a window, and the
//! frame draws it.

use egui::{Context, PointerButton, Rect, Response, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::{Place, Window, show};
use crate::app::DiacraftApp;
use crate::panes::{Pane, Side};
use crate::window::theme::Tokens;
use crate::window::widgets::is_double_click;

/// What a float was asked for: the corner and the size of the window, each as far as the asker said. What is left out is where and as large as the window floated last, or as it
/// was docked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FloatAsk {
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl DiacraftApp {
    /// Draws `window` over the drawing when it floats, or in a window of its own when it stands outside the program's: `content` draws what is in it, in the rectangle it is given.
    /// The place is kept as the person moved or sized it, also while the program's window is too small to show it there.
    pub(crate) fn float_frame(&mut self, ctx: &Context, t: &Tokens, window: Window, mut content: impl FnMut(&mut Self, &mut Ui, Rect)) {
        if self.ui.panes.floats.is_outside(window) {
            self.outside_frame(ctx, t, window, &mut content);
            return;
        }
        let Some(wanted) = self.ui.panes.floats.wanted(window) else { return };
        let (least, screen) = (window.least(), ctx.content_rect());
        let before = wanted.fitted(least, screen);
        let placed = show(ctx, t, window, wanted, |ui, rect| content(self, ui, rect));
        // The window may have been docked while the content was drawn; an edge may have sized it.
        let floats = &mut self.ui.panes.floats;
        if placed != before && floats.is_floating(window) {
            floats.set(window, placed);
        }
        if let Some(wanted) = floats.wanted(window) {
            floats.show_at(window, wanted.fitted(least, screen));
        }
    }

    /// Floats `window`, opening it when it is closed. It takes the place the asker names, else where it floated last, else a step down from the drawing area's corner
    /// at the size it has docked.
    pub(crate) fn float_window(&mut self, window: Window, ask: FloatAsk) {
        let canvas = self.whole_drawing_area();
        let floats = &self.ui.panes.floats;
        let base = floats.kept(window).unwrap_or_else(|| {
            let size = floats.docked_size(window).unwrap_or_else(|| window.default_size(canvas));
            Place::stacked(canvas.map_or(pos2(80.0, 160.0), |c| c.min), size, floats.count())
        });
        let place = Place::new(
            pos2(ask.x.unwrap_or(base.pos.x), ask.y.unwrap_or(base.pos.y)),
            vec2(ask.width.unwrap_or(base.size.x), ask.height.unwrap_or(base.size.y)),
        );
        match window {
            Window::Shapes => {
                self.ui.shapes_collapsed = false;
                self.ui.panes.docks.shapes_hides = false;
            }
            Window::Pane(pane) => {
                // The External Data window that floats before it ever docked is a pane like the others, and docks with them at the right.
                if pane == Pane::ExternalData && !self.ui.panes.is_docked(pane) && self.ui.panes.docks.noted_home(window).is_none() {
                    self.ui.panes.docks.note_home(window, Side::Right);
                }
                self.ui.panes.leave_dock(pane);
            }
        }
        self.ui.panes.floats.set(window, place);
    }

    /// Docks `window` where it docked last: a pane that floats takes a space of its own at the end of the dock, and a pane that is closed opens docked.
    pub(crate) fn dock_window(&mut self, window: Window) {
        match window {
            // The External Data window opens where it docks, which may be below the drawing.
            Window::Pane(Pane::ExternalData) => {
                self.ui.panes.floats.dock(window);
                self.set_external_data_shown(true);
            }
            Window::Pane(pane) => self.ui.panes.open_docked(pane),
            Window::Shapes => {
                self.ui.panes.floats.dock(window);
            }
        }
    }

    /// What the title of `window`, which stands in `whole`, was asked for: a drag of it moves the window from now on, and a double-click docks one that floats.
    pub(crate) fn title_gesture(&mut self, ui: &Ui, title: &Response, window: Window, whole: Rect) {
        if self.ui.panes.floats.is_outside(window) {
            self.title_outside(ui, title, window);
        } else if is_double_click(title) && self.ui.panes.floats.is_floating(window) {
            self.dock_window(window);
        } else if title.drag_started_by(PointerButton::Primary) {
            self.hold_title(ui, window, whole);
        }
    }

    /// `window.paneFloat`: floats a window over the drawing, sends it out of the program's window or brings it back, or docks it. Without `floating` and `outside` a docked window
    /// floats and a floating one docks.
    pub(crate) fn pane_float_command(
        &mut self,
        name: &str,
        floating: Option<bool>,
        outside: Option<bool>,
        ask: FloatAsk,
    ) -> diacraft_engine::Result<()> {
        const ID: &str = "window.paneFloat";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        let window = Window::from_name(name).ok_or_else(|| {
            let words: Vec<&str> = std::iter::once("shapes").chain(Pane::ALL.iter().map(|p| p.word())).collect();
            bad(format!("no window `{}`; the windows are: {}", diacraft_engine::shown(name, 32), words.join(", ")))
        })?;
        if let Window::Pane(pane) = window {
            self.refuse_unready_pane(pane, ID)?;
        }
        if !window.can_float() {
            return Err(bad(format!("the {} pane stays docked", window.title())));
        }
        if outside == Some(true) {
            if floating == Some(false) {
                return Err(bad("a docked window stands inside the program's window: leave `floating` out, or `outside`".to_owned()));
            }
            self.may_leave(window).map_err(bad)?;
        }
        // Who gives a height wants that one, and not the height of the rows.
        if let (Window::Pane(pane), Some(_), true) = (window, ask.height, floating != Some(false)) {
            self.ui.panes.docks.choose_fit(pane, false);
        }
        let was_outside = self.ui.panes.floats.is_outside(window);
        if !floating.unwrap_or(outside.is_some() || !self.ui.panes.floats.is_floating(window)) {
            self.dock_window(window);
        } else if outside.unwrap_or(was_outside) {
            self.leave_window(window, ask);
        } else {
            self.ui.panes.floats.come_in(window);
            self.float_window(window, ask);
        }
        Ok(())
    }

    /// What the window state says of the floating panes: each pane that floats, with its corner and size in points. One that stands outside the program's window says so, with its
    /// corner from that of the program's window, or none where the system does not tell it.
    pub(crate) fn floating_state(&self) -> Value {
        let list: Vec<Value> = self
            .ui
            .panes
            .floats
            .iter()
            .filter(|(window, _)| *window != Window::Shapes)
            .map(|(window, place)| {
                let mut entry = self.outside_state(window);
                if let Some(entry) = entry.as_object_mut() {
                    entry.insert("pane".to_owned(), json!(window.word()));
                    entry.insert("outside".to_owned(), json!(true));
                    return json!(entry);
                }
                let r = place.rect();
                json!({"pane": window.word(), "x": r.left(), "y": r.top(), "width": r.width(), "height": r.height()})
            })
            .collect();
        json!(list)
    }

    /// Where `window` stands outside the program's window: its size, and its corner from that of the program's window, or none where the system does not tell it. Null for one that is
    /// inside.
    pub(crate) fn outside_state(&self, window: Window) -> Value {
        let Some(stand) = self.ui.panes.floats.stand(window) else { return Value::Null };
        let corner = self.corner_from_the_program(&stand);
        json!({"x": corner.map(|c| c.x), "y": corner.map(|c| c.y), "width": stand.size.x, "height": stand.size.y})
    }

    /// The panes that float, drawn over the drawing (the Shapes window draws itself, `shapes_window/float.rs`).
    pub(crate) fn floating_panes(&mut self, ctx: &Context, t: &Tokens) {
        let panes: Vec<Pane> =
            self.ui.panes.floats.iter().filter_map(|(window, _)| if let Window::Pane(pane) = window { Some(pane) } else { None }).collect();
        for pane in panes {
            // A pane that floated out of the dock in this frame was drawn there already: it is drawn floating in the next frame.
            if self.ui.panes.drawn_docked.contains(&pane) {
                ctx.request_repaint();
                continue;
            }
            let window = Window::Pane(pane);
            let before = self.ui.panes.floats.wanted(window).map(|place| place.fitted(window.least(), ctx.content_rect()));
            self.float_frame(ctx, t, window, |app, ui, rect| app.draw_pane(ui, t, pane, rect, 0.0));
            match before {
                _ if self.ui.panes.floats.is_outside(window) => self.fit_outside(ctx, pane),
                Some(before) => self.fit_floating(ctx, pane, before),
                None => {}
            }
        }
        self.screens_were_looked_at();
        self.forget_given_input(ctx);
    }
}
