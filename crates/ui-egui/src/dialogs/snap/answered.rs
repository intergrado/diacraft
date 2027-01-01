//! `snap.settings` as the window answers it: the drawing's settings, as the engine gives them, and the person's Drawing aids, which no drawing holds.

use diacraft_engine::Result;
use serde_json::{Value, json};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The answer of `snap.settings` with `drawing_aids` beside the drawing's settings: `{"on": .., "in_drawing": false}`. `None` for every other command.
    pub(crate) fn snap_settings_with_the_persons(&mut self, id: &str, params: &Value) -> Option<Result<Value>> {
        if id != "snap.settings" {
            return None;
        }
        let on = self.drawing_aids();
        Some(self.session.execute(id, params).map(|mut answer| {
            if let Some(settings) = answer.as_object_mut() {
                settings.insert("drawing_aids".to_owned(), json!({"on": on, "in_drawing": false}));
            }
            answer
        }))
    }
}
