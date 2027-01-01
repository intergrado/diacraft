//! Autolink After Refresh in the window: whether a refresh links the rows it adds, which the drawing in front says.

use diacraft_engine::Result;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::flag as command_flag;

impl DiacraftApp {
    /// `window.autolinkAfterRefresh {on?}`: sets Autolink After Refresh, or turns it the other way.
    pub(crate) fn autolink_after_refresh_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.autolinkAfterRefresh";
        let on = command_flag(ID, p, "on")?.unwrap_or(!self.autolink_after_refresh());
        self.execute("data.autolink_after_refresh", &json!({"on": on})).map(|_| ())
    }

    /// Whether Autolink After Refresh is ticked: the drawing in front says so, and with no drawing it is ticked.
    pub(crate) fn autolink_after_refresh(&self) -> bool {
        self.session.document().is_none_or(diacraft_engine::autolink_after_refresh)
    }

    /// Whether Autolink After Refresh can be ticked: there is a drawing.
    pub(crate) fn autolink_after_refresh_enabled(&self) -> std::result::Result<(), String> {
        if self.session.document().is_some() { Ok(()) } else { Err("no drawing is open".to_owned()) }
    }

    /// Autolink After Refresh: the refresh also links the rows it adds, on the page on view.
    pub(super) fn add_autolink(&mut self, params: &mut Value) {
        if !self.autolink_after_refresh() {
            return;
        }
        if let Some(page) = self.current_page() {
            params["autolink"] = json!(true);
            params["page"] = json!(page);
        }
    }
}
