//! `window.moveDrawing {drawing, to}`: a drawing takes another place in the row of tabs, with all its windows. A drag of a tab runs it.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use crate::app::DiacraftApp;
use crate::commands::{bad, optional_whole};

/// The command's id.
const ID: &str = "window.moveDrawing";

impl DiacraftApp {
    /// Puts the drawing named in the place `to`, counted from 1; a place past the end is the end. Who is in front stays, and nothing of a drawing changes.
    pub(crate) fn move_drawing_command(&mut self, params: &Map<String, Value>) -> Result<()> {
        let number = optional_whole(ID, params, "drawing")?.ok_or_else(|| bad(ID, "missing `drawing`"))?;
        let to = optional_whole(ID, params, "to")?.ok_or_else(|| bad(ID, "missing `to`"))?;
        let Some(others) = to.checked_sub(1) else { return Err(bad(ID, "`to` is a place from 1")) };
        let id = self
            .drawings
            .open_with(u64::from(number))
            .ok_or_else(|| bad(ID, format!("No drawing {number} is open: the window's state lists them under drawings.")))?;
        self.drawings.order_mut().move_to(id, usize::try_from(others).unwrap_or(usize::MAX));
        Ok(())
    }
}
