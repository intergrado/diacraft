//! The box round the ghost of a master dragged from the Shapes window, in paper inches, as the ruler marks show it.

use crate::app::DiacraftApp;
use crate::edit::geom::P;

impl DiacraftApp {
    /// The box of the shape the tile being dragged would drop: its middle where the ghost is, its size the drop's, turned as the wall it sits in turns it. `None` off the page, and for a
    /// master whose ghost is not that box: a page-sized one, held as a small square, and a Separator, drawn as the line it would make.
    pub(in crate::edit) fn ghost_box(&self) -> Option<(P, P)> {
        let master = &self.ui.edit.tile.as_ref()?.master;
        let separator = master.stencil.is_none() && matches!(master.id.as_str(), "xfunc.separator" | "xfunc.separator-vertical");
        let dragged = self.ui.edit.tile_landing.as_ref()?;
        let shape = &self.ui.edit.tile_shape.as_ref()?.shape;
        let (page, at, _) = &dragged.landing;
        if separator || shape.page_sized || self.ui.page != Some(*page) {
            return None;
        }
        let (centre, height, angle) = dragged.seat.map_or((*at, shape.height, 0.0), |seat| (seat.centre, seat.height, seat.angle));
        let (sin, cos) = angle.sin_cos();
        let (wide, tall) = ((shape.width * cos).abs() + (height * sin).abs(), (shape.width * sin).abs() + (height * cos).abs());
        Some(((centre.0 - wide / 2.0, centre.1 - tall / 2.0), (centre.0 + wide / 2.0, centre.1 + tall / 2.0)))
    }
}
