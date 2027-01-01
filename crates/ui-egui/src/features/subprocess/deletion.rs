//! A page deleted in the window, with the notice of the shapes that still link to it.

use diacraft_engine::Result;
use serde_json::json;

use super::words;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Deletes page `id` (`page.delete`) and says how many shapes still link to it, else how many pages let go of it as their background.
    pub(crate) fn delete_page_and_say(&mut self, id: u32) -> Result<()> {
        let name = self.session().document().and_then(|doc| doc.page(id)).map(|page| page.name.to_string()).unwrap_or_default();
        // Asked before the page goes: the links to it name no page afterwards.
        let asked = self.session.execute("process.subprocesses", &json!({"page": id, "led_from": true}));
        let leading = asked.ok().and_then(|answer| answer["led_from"].as_array().map(Vec::len)).unwrap_or(0);
        let answer = self.execute("page.delete", &json!({ "id": id }))?;
        self.ui.views.remove(&id);
        if leading == 0 {
            self.say_unassigned(&answer);
        } else {
            self.set_notice(&words::deleted(&name, leading));
        }
        Ok(())
    }
}
