//! What the text strip's own order buttons do: the order of the shape whose text is open. Its colour
//! buttons are split buttons like the ribbon's (`split_colour.rs`).

use egui::Context;
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::ribbon::mini_strip;
use crate::ribbon::spec::Ctl;

impl DiacraftApp {
    /// Runs Bring Forward or Send Backward of the text strip while a text is open, which keep the box open with the same words selected. → whether
    /// `ctl` was one of them with a text open.
    pub(crate) fn mini_order_run(&mut self, ctx: &Context, ctl: &Ctl) -> bool {
        if !matches!(ctl.id, mini_strip::BRING_FORWARD | mini_strip::SEND_BACKWARD) {
            return false;
        }
        let (Some(command), Some(open)) = (ctl.command, self.open_text_selection()) else { return false };
        self.commit_pending_text();
        self.run_ribbon_params(ctx, command, &serde_json::from_str(ctl.args).unwrap_or(Value::Null));
        self.reopen_text(open.page, open.id, open.range);
        true
    }
}
