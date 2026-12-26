//! The rows of the stencils' masters, which the page fetches once the window has drawn ([`rows`]).
//!
//! They are fetched whether or not a person needs them yet, so that they are there first. Until they are, a file, a paste, a recovered drawing and a command
//! that looks for a shape wait for them as for a stencil's file (`stencil_host.rs`, `stencils/stencil_wait.rs`), and a search for shapes says what it still lacks.

use diacraft_engine::stencil::store::{LoadState, Why, rows};
use egui::Context;

use crate::Asset;
use crate::app::DiacraftApp;
use crate::host::asset_host::Fetch;

impl DiacraftApp {
    /// What a frame does for the rows: from the second one on they are asked for, until they are here or could not be had. Then all that was listed without them is listed again.
    pub(super) fn poll_master_rows(&mut self, ctx: &Context) {
        if rows::state() != LoadState::Loading {
            return;
        }
        if self.frames < 2 {
            // The first frame comes before anything a person does not see.
            ctx.request_repaint();
            return;
        }
        match self.assets.get(ctx, Asset::StencilMasters) {
            Fetch::Waiting => return,
            Fetch::Ready(bytes) => {
                if let Err(refused) = rows::provide(bytes.as_slice()) {
                    log::warn!("diacraft: {refused}");
                }
            }
            Fetch::Failed(words) => {
                log::warn!("diacraft: {words}");
                rows::fail(Why::NotFetched);
            }
        }
        // The engine keeps what it read; rows that failed are asked for again from the start.
        self.assets.taken(Asset::StencilMasters);
        self.ui.stencil_files.arrivals = self.ui.stencil_files.arrivals.wrapping_add(1);
        self.ui.stencils.forget_opened();
        self.help_forget_shapes();
        self.autoconnect_file_arrived();
        ctx.request_repaint();
    }
}
