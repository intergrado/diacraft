//! What a frame did to the drag of a tile.

use egui::{Context, Response};

use crate::app::DiacraftApp;

/// What a frame did to the drag of a tile: it began, it goes on, or the tile was let go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TileStep {
    pub started: bool,
    pub held: bool,
    pub let_go: bool,
}

impl TileStep {
    /// Read off the tile's `response`.
    pub fn of(response: &Response) -> TileStep {
        TileStep { started: response.drag_started(), held: response.dragged(), let_go: response.drag_stopped() }
    }

    /// Whether the frame did anything to the drag.
    pub fn is_any(self) -> bool {
        self != TileStep::default()
    }
}

impl DiacraftApp {
    /// What was noted of the drag of a tile in a Shapes window outside the program's window.
    pub(crate) fn run_tile_step(&mut self, ctx: &Context) {
        if let Some((step, master)) = self.ui.panes.outside.tile_step.take() {
            self.tile_drag(ctx, step, &master);
        }
    }

    /// The steps of a tile's drag whose tile is not drawn, since a rest over a title opened another stencil: read off the pointer.
    pub(crate) fn run_carried_tile(&mut self, ctx: &Context) {
        let Some(master) = self.ui.edit.tile.as_ref().map(|drag| drag.master.clone()) else {
            self.ui.stencils.drops.carried = false;
            return;
        };
        let down = ctx.input(|i| i.pointer.primary_down());
        let step = TileStep { started: false, held: down, let_go: !down };
        if self.ui.panes.outside.here().is_none() {
            self.tile_drag(ctx, step, &master);
        } else {
            self.ui.panes.outside.tile_step = Some((step, master));
        }
    }
}
