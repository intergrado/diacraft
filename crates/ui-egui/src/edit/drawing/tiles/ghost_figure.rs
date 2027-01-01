//! Where the figure of a dragged master's ghost stands on the screen: in its box, turned as the ghost is turned.

use egui::{Pos2, Rect, pos2};

use crate::edit::geom::P;
use crate::stencils::Figure;

/// Where a point of `figure` (its longer side 1, y up) stands in `rect`, the figure's box stretched over it.
pub(super) fn placed_in(figure: &Figure, rect: Rect) -> impl Fn(&P) -> Pos2 + use<> {
    let (across, up) = figure.aspect;
    move |p: &P| {
        let along = |value: f64, side: f64| if side > 1.0e-9 { (value / side) as f32 } else { 0.5 };
        pos2(rect.left() + along(p.0, across) * rect.width(), rect.bottom() - along(p.1, up) * rect.height())
    }
}

/// Turns a point of the screen about `centre` by `angle` radians, counterclockwise as the page's angles run (the screen's y runs down). No turn moves no point.
pub(super) fn turned_about(centre: Pos2, angle: f64) -> impl Fn(Pos2) -> Pos2 {
    let by = egui::emath::Rot2::from_angle(-angle as f32);
    move |p| if angle == 0.0 { p } else { centre + by * (p - centre) }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/edit/drawing/tiles/ghost_figure/kani_proofs.rs"]
mod kani_proofs;
