//! A press on a link to a stencil in a topic: the built-in stencil opens in the Shapes window, which comes into view, and the pane keeps its
//! topic, its place and the keyboard. It is the one link of help that runs something, and it changes nothing in the drawing.

use diacraft_engine::EngineError;
use diacraft_engine::stencil::{StencilSpec, builtin_stencil, bundled_rows};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::window::inner_window::Window;

/// The command that opens a stencil.
const OPEN: &str = "stencil.open";

impl DiacraftApp {
    /// Runs `stencil.open` for `id`, as the More Shapes menu does: a stencil whose file is not there yet is fetched and waited for, and one that is open already
    /// only comes to the front. The Shapes window comes into view with the stencil's title. With no drawing open nothing opens, and the status bar says the words
    /// of the refused command, as it does for every other refusal.
    pub(super) fn help_open_stencil(&mut self, id: &str) {
        if self.session.document().is_none() {
            let refused = EngineError::Disabled { cmd: OPEN.to_owned(), reason: "no document open".to_owned() };
            self.say_failure(&refused);
            return;
        }
        if let Err(e) = self.execute(OPEN, &json!({ "id": id })) {
            // A stencil that is on its way is said as "Loading ..." (`window/notice.rs`).
            self.say_failure(&e);
            if !matches!(e, EngineError::NotLoaded { .. }) {
                return;
            }
        }
        self.ui.shapes_collapsed = false;
        self.unfold(Window::Shapes);
        self.ui.stencils.pane.reveal_title = Some(id.to_owned());
    }
}

/// Whether this build can open the stencil `id`: a built-in or a bundled stencil that shows a master.
pub(super) fn known(id: &str) -> bool {
    builtin_stencil(id).is_some_and(StencilSpec::offered) || bundled_rows::find(id).is_some_and(|row| row.masters > 0)
}
