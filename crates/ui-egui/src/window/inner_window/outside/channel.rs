//! The control channel and the windows outside the program's: which window a request means, and the way of its input there.

use egui::{Context, Event, ViewportId};
use serde_json::{Map, Value};

use super::frame::viewport_of;
use super::given::GivenInput;
use crate::app::DiacraftApp;
use crate::window::inner_window::Window;

impl DiacraftApp {
    /// The window outside the program's that the `window` of a request names, or `None` for the program's window, which a request without it means.
    pub(crate) fn window_named(&self, params: &Map<String, Value>) -> Result<Option<Window>, String> {
        let name = match params.get("window") {
            None | Some(Value::Null) => return Ok(None),
            Some(Value::String(name)) => name,
            Some(_) => return Err("`window` must be text: `shapes` or a pane that stands outside the program's window".to_owned()),
        };
        match Window::from_name(name).filter(|window| self.ui.panes.floats.is_outside(*window)) {
            Some(window) => Ok(Some(window)),
            None => {
                Err(format!("`{}` has no window outside the program's (see `paneFloating` and `shapesOutside`)", diacraft_engine::shown(name, 32)))
            }
        }
    }

    /// Has the input that is queued next go to `window`. The input of one window waits for that of another to be taken.
    pub(crate) fn aim_input(&mut self, window: Option<Window>) -> Result<(), String> {
        if !self.synthetic.is_empty() && self.ui.panes.outside.input_to != window {
            return Err("input for another window waits to be taken; ask again".to_owned());
        }
        self.ui.panes.outside.input_to = window;
        Ok(())
    }

    /// Gives `events`, the control channel's input of this frame, to the window it is for. → what is for the program's window.
    pub(crate) fn share_input(&mut self, ctx: &Context, events: Vec<Event>) -> Vec<Event> {
        match self.ui.panes.outside.input_to {
            Some(window) if !events.is_empty() => {
                ctx.plugin_or_default::<GivenInput>().lock().give(viewport_of(window), events);
                Vec::new()
            }
            _ => events,
        }
    }

    /// Forgets input for a window that this frame did not draw.
    pub(in crate::window::inner_window) fn forget_given_input(&self, ctx: &Context) {
        if self.ui.panes.outside.input_to.is_some() {
            ctx.with_plugin(|given: &mut GivenInput| given.forget());
        }
    }

    /// egui's id of the window that shows `window`, or of the program's.
    pub(crate) fn viewport_named(window: Option<Window>) -> ViewportId {
        window.map_or(ViewportId::ROOT, viewport_of)
    }
}
