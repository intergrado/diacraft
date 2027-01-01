//! The record of the controls a frame draws, by name, which tests and the control channel read.

use egui::{Context, Rect};

use super::DiacraftApp;
use crate::window::inner_window::Window;
use crate::window::widgets::menu_scroll;

/// The most controls a frame remembers by name for `ui.elements`.
const MAX_ELEMENTS: usize = 4096;

/// A control the last frame drew: where it is and whether it can be used. `ui.elements` lists them, so that a test or an
/// agent can find a control by name and click it.
#[derive(Clone, Debug)]
pub struct Element {
    pub name: String,
    pub rect: Rect,
    pub enabled: bool,
    /// The pane in a window of its own outside the program's window that the control is in, by its word: `rect` is in the points of that window. `None` for the program's window.
    pub window: Option<&'static str>,
}

impl DiacraftApp {
    /// The controls the last frame drew, by name.
    pub fn elements(&self) -> &[Element] {
        &self.last_elements
    }

    /// The control the last frame drew under `name`.
    pub fn element(&self, name: &str) -> Option<&Element> {
        self.last_elements.iter().find(|e| e.name == name)
    }

    /// Remembers that this frame drew a control, for [`DiacraftApp::elements`].
    pub(crate) fn note(&mut self, name: impl Into<String>, rect: Rect, enabled: bool) {
        if self.drawn.len() < MAX_ELEMENTS {
            let window = self.ui.panes.outside.here().map(Window::word);
            self.drawn.push(Element { name: name.into(), rect, enabled, window });
        }
    }

    /// How many controls this frame has drawn so far.
    pub(crate) fn drawn_so_far(&self) -> usize {
        self.drawn.len()
    }

    /// Forgets the controls that this frame drew after the first `count`: they are drawn again.
    pub(crate) fn forget_drawn_after(&mut self, count: usize) {
        self.drawn.truncate(count);
    }

    /// Runs `f`, and forgets the controls it drew: what is painted of a window that is not in front is no control.
    pub(crate) fn unnoted<T>(&mut self, f: impl FnOnce(&mut DiacraftApp) -> T) -> T {
        let drawn = self.drawn.len();
        let made = f(self);
        self.drawn.truncate(drawn);
        made
    }

    /// Where this frame has drawn the control `name` so far.
    pub(crate) fn drawn_element(&self, name: &str) -> Option<Rect> {
        self.drawn.iter().find(|e| e.name == name).map(|e| e.rect)
    }

    /// Whether this frame has drawn a control whose name starts with `prefix` so far.
    pub(crate) fn drew_under(&self, prefix: &str) -> bool {
        self.drawn.iter().any(|e| e.name.starts_with(prefix))
    }

    /// Adds the strips of the menus that go on, in the window whose pass runs, to the frame's record, so that a test and the control channel can find them as any other control.
    pub(crate) fn note_strips(&mut self, ctx: &Context) {
        for (edge, rect) in menu_scroll::drawn_strips(ctx) {
            self.note(edge.element(), rect, true);
        }
    }

    /// Ends the frame's record.
    pub(super) fn keep_elements(&mut self, ctx: &Context) {
        self.note_strips(ctx);
        self.last_elements = std::mem::take(&mut self.drawn);
    }
}
