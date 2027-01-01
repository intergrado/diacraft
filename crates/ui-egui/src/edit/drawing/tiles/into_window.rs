//! A master let go over the tile of a window that stands beside the one in front.

use egui::Context;
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::state::drawings::Tab;
use crate::stencils::MasterInfo;

impl DiacraftApp {
    /// The window behind that a master dragged with the pointer would land in now.
    pub(crate) fn master_would_land_in(&self, ctx: &Context) -> Option<Tab> {
        self.ui.edit.tile.as_ref()?;
        self.pointer_at(ctx).and_then(|at| self.tile_behind_at(at))
    }

    /// A master let go at the pointer over the tile of another window: that window comes to the front, and the master is dropped where the pointer is in its drawing, in one step. A master of a
    /// stencil file brings its stencil along to a drawing that does not have it open. → whether it was let go over such a tile.
    pub(super) fn drop_in_window_behind(&mut self, ctx: &Context, master: &MasterInfo) -> bool {
        let Some(tab) = self.pointer_at(ctx).and_then(|at| self.tile_behind_at(at)) else { return false };
        let goes_to_another = self.drawings.front() != Some(tab.drawing);
        let file = self.ui.stencils.files.iter().find(|(id, ..)| goes_to_another && master.stencil.as_ref() == Some(id)).cloned();
        self.show_view_of_row(tab.view);
        // Why the window could not come to the front, or why its drawing takes nothing now, is in the status bar.
        if self.ui.drawing_views.active() != tab.view || self.says_the_drawing_is_locked() {
            return true;
        }
        let mut master = master.clone();
        if let Some((_, path, scope)) = file {
            match scope.run_replay(|| self.open_stencil_file(&path)) {
                Ok(opened) => master.stencil = opened.get("id").and_then(Value::as_str).map(str::to_owned),
                Err(error) => {
                    self.say_failure(&error);
                    return true;
                }
            }
        }
        if let Some((cx, at)) = self.canvas_page_point(ctx) {
            let snaps = !self.pointer_has_alt(ctx);
            if self.drop_by_finger(cx.page, &master, at, snaps.then_some(&cx)) {
                self.give_keyboard_to_drawing(ctx);
            }
        }
        true
    }
}
