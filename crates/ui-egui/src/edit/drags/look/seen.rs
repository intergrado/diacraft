//! What of the shapes in a drag a picture was asked for.

use diacraft_render::{Part, View};
use kurbo::Rect;

use super::Way;
use crate::canvas::picture::{Coverage, MARGIN, PartImage, Want};
use crate::edit::geom::P;

/// What of the shapes in a drag a picture was asked for: at one zoom, and for each way that shapes go the part of the page, at their old places, that the view may show of them.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::edit) struct Seen {
    scale: f64,
    ppp: f32,
    reach: Vec<Coverage>,
}

impl Seen {
    /// What the view of `want` shows of the shapes that have gone `by`, and a margin round it for the way ahead.
    pub(super) fn round(want: &Want, ways: &[Way], by: P) -> Seen {
        let area = want.seen();
        let (x, y) = ((area.x1 - area.x0) * f64::from(MARGIN), (area.y1 - area.y0) * f64::from(MARGIN));
        Seen { scale: want.scale, ppp: want.ppp, reach: ways.iter().map(|way| at_their_places(&area, way, by).widened(x, y)).collect() }
    }

    /// Whether the picture has the pixels of the screen that `want` is on.
    pub(super) fn is_at_the_zoom_of(&self, want: &Want) -> bool {
        (self.scale - want.scale).abs() <= 1.0e-6 * want.scale.abs() && self.ppp == want.ppp
    }

    /// Whether the view of `want` shows more of the shapes gone `by` than was asked for, of a part of `parts` that was cut there.
    pub(super) fn lacks(&self, want: &Want, ways: &[Way], parts: &[Option<PartImage>], by: P) -> bool {
        let area = want.seen();
        let pixel = 1.0 / (self.scale * f64::from(self.ppp)).max(f64::MIN_POSITIVE);
        let shown = |(way, (reach, part)): (&Way, (&Coverage, &Option<PartImage>))| {
            // A part that lies wholly inside what was asked for is whole. One that paints nothing there may paint something beyond.
            let is_cut = part.as_ref().is_none_or(|part| !reach.widened(-2.0 * pixel, -2.0 * pixel).holds(&part.covers, 0.0));
            is_cut && !reach.holds(&at_their_places(&area, way, by), pixel)
        };
        ways.iter().zip(self.reach.iter().zip(parts)).any(shown)
    }

    /// The parts of the picture that is drawn through `view`: one for each way.
    pub(super) fn parts(&self, view: &View, ways: &[Way]) -> Vec<Part> {
        let [scale, _, _, _, left, bottom] = view.to_px.as_coeffs();
        let pixels = |of: &Coverage| Rect::new(of.x0 * scale + left, bottom - of.y1 * scale, of.x1 * scale + left, bottom - of.y0 * scale);
        ways.iter().zip(&self.reach).map(|(way, reach)| Part { group: way.group, shapes: way.shapes.clone(), within: pixels(reach) }).collect()
    }
}

/// What of the shapes of `way`, at the places they had, lies in `area` when they have gone `by`.
fn at_their_places(area: &Coverage, way: &Way, by: P) -> Coverage {
    let (dx, dy) = way.gone(by);
    area.shifted((-dx, -dy))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drags/look/seen/tests.rs"]
mod tests;
