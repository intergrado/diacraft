//! A second drawing in a test's window, behind the `test-support` feature: no control of the window opens one beside the first.

use std::num::NonZeroU32;

use diacraft_engine::Session;
use serde_json::Value;

use super::DrawingId;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Opens `session` in a drawing beside the others and in front. → its number in the window's state. For tests.
    pub fn open_beside(&mut self, session: Session) -> Result<u32, String> {
        self.add_drawing(session).map(|id| id.0.get())
    }

    /// Puts `session` in the set behind the drawing in front, whatever is on the screen. → the id of its view, which `window.showView` takes. For tests.
    pub fn open_behind(&mut self, session: Session) -> Option<u32> {
        let front = self.drawings.front()?;
        let id = self.park_new(session)?;
        self.drawings.order_mut().add(id);
        self.drawings.order_mut().bring_to_front(front);
        self.drawings.parked(id)?.ui.drawing_views.ids().next()
    }

    /// Runs the command `id` on the drawing with the number `drawing` while it stays behind, as a program does. For tests.
    pub fn execute_behind(&mut self, drawing: u32, id: &str, params: &Value) -> Result<Value, String> {
        let drawing = NonZeroU32::new(drawing).map(DrawingId).ok_or_else(|| "no such drawing".to_owned())?;
        match self.in_drawing(drawing, |app| app.execute(id, params)) {
            Some(made) => made.map_err(|e| e.to_string()),
            None => Err("that drawing is not open".to_owned()),
        }
    }

    /// The session of the open drawing that the window's state lists under `number`, in front or behind. For tests.
    pub fn session_numbered(&self, number: u64) -> Option<&Session> {
        let id = self.drawings.open_with(number)?;
        Some(self.drawings.parked(id).map_or(&self.session, |parked| &parked.session))
    }
}
