//! `window.maxUndos`: the most undo steps that each drawing keeps, one of the person's settings (File, Options, Advanced).

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::UiCommand;
use super::params::{bad, optional_whole};
use crate::app::DiacraftApp;
use crate::host::prefs_host::MOST_UNDOS;

/// The setting's row in the list of commands.
pub(super) const UNDO_LIMIT_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.maxUndos",
    label: "Maximum number of undos",
    menu: &["File", "Options", "Advanced"],
    shortcut: None,
    params: "count: whole number from 0 to 1000, the most undo steps each drawing keeps. It is 1000 at first, and 0 keeps no step: Undo is gray and the drawing still changes. It is one of the person's settings, \
             kept with them, and takes effect at once on every open drawing and on each drawing opened later, it is no step of any drawing, and the memory limit stays as it is",
}];

impl DiacraftApp {
    /// Runs `window.maxUndos` with `params`.
    pub(super) fn run_max_undos(&mut self, params: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.maxUndos";
        let wrong = || bad(ID, format!("`count` must be a whole number from 0 to {MOST_UNDOS}"));
        let count = optional_whole(ID, params, "count").map_err(|_| wrong())?.filter(|count| *count <= MOST_UNDOS).ok_or_else(wrong)?;
        self.set_max_undos(count);
        Ok(())
    }
}
