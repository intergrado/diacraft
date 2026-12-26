//! The record of the controls a frame draws, by name, which tests and the control channel read.

use egui::{Context, Rect};

use super::{DiacraftApp, Element};
use crate::window::widgets::menu_scroll;

/// The most controls a frame remembers by name for `ui.elements`.
const MAX_ELEMENTS: usize = 4096;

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
            self.drawn.push(Element { name: name.into(), rect, enabled });
        }
    }

    /// Where this frame has drawn the control `name` so far.
    pub(crate) fn drawn_element(&self, name: &str) -> Option<Rect> {
        self.drawn.iter().find(|e| e.name == name).map(|e| e.rect)
    }

    /// Whether this frame has drawn a control whose name starts with `prefix` so far.
    pub(crate) fn drew_under(&self, prefix: &str) -> bool {
        self.drawn.iter().any(|e| e.name.starts_with(prefix))
    }

    /// Ends the frame's record: the strips of the menus that go on are added to it, so that a test and the control channel can find them as any other control.
    pub(super) fn keep_elements(&mut self, ctx: &Context) {
        for (edge, rect) in menu_scroll::drawn_strips(ctx) {
            self.note(edge.element(), rect, true);
        }
        self.last_elements = std::mem::take(&mut self.drawn);
    }
}
