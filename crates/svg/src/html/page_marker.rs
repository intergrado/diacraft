//! The mark of a shape that leads to a page of its own: a link that stands beside the shape's drawing, with its figure.

use std::fmt::Write as _;

use diacraft_report::html::escape;
use kurbo::{Affine, Rect};

use crate::num::coord;

/// The side of the square of a marker, in paper inches.
const SIDE: f64 = 0.15;
/// How far the square stands from the edges of the shape's box, and right of a box that is too small to hold it, in paper inches.
const GAP: f64 = 0.05;
/// A box narrower than this or lower than [`LEAST_HIGH`], in paper inches, has its marker right of it.
const LEAST_WIDE: f64 = 0.5;
const LEAST_HIGH: f64 = 0.3;

/// The colours of the figure: the page's paper, a grey outline and the blue of the page's links.
const FILL: &str = "#ffffff";
const OUTLINE: &str = "#767676";
const ARROW: &str = "#0b57d0";

/// The link of one shape to the page it leads to. The page's name is held once for the file, not by each marker.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PageMarker {
    /// The `ID` of the page it leads to.
    target: u32,
    /// The shape's box on paper, in inches, y up.
    around: Rect,
}

impl PageMarker {
    pub(super) fn new(target: u32, around: Rect) -> PageMarker {
        PageMarker { target, around }
    }

    /// The `ID` of the page it leads to.
    pub(crate) fn target(&self) -> u32 {
        self.target
    }

    /// The marker's square on paper: in the lower right corner of the box, or right of a box that is too small to hold it.
    fn square(&self) -> Rect {
        let around = self.around;
        let left = if around.width() < LEAST_WIDE || around.height() < LEAST_HIGH { around.x1 + GAP } else { around.x1 - GAP - SIDE };
        let bottom = around.y0 + GAP;
        Rect::new(left, bottom, left + SIDE, bottom + SIDE)
    }

    /// The link to the page called `name`, with its title and its figure in output units; `to_px` takes paper inches (y up) there. `None` for a box that is not finite.
    pub(crate) fn element(&self, name: &str, to_px: Affine) -> Option<String> {
        if !self.around.is_finite() {
            return None;
        }
        let square = to_px.transform_rect_bbox(self.square());
        if !(square.is_finite() && square.width() > 0.0) {
            return None;
        }
        let said = escape(&format!("Open page \"{name}\""));
        let mut element = format!("<a href=\"#page-{}\" aria-label=\"{said}\">\n<title>{said}</title>\n", self.target);
        draw_figure(&mut element, square);
        element.push_str("</a>\n");
        Some(element)
    }
}

/// A rounded square with an arrow that points down and right to a short line.
fn draw_figure(out: &mut String, square: Rect) {
    let side = square.width();
    let x = |part: f64| coord(square.x0 + side * part);
    let y = |part: f64| coord(square.y0 + side * part);
    // Writing to a String does not fail.
    let _ = writeln!(
        out,
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{FILL}\" stroke=\"{OUTLINE}\" stroke-width=\"{}\"/>",
        x(0.0),
        y(0.0),
        coord(side),
        coord(side),
        coord(side * 0.2),
        coord(side / 14.0),
    );
    let arrow = format!(
        "M{} {}L{} {}M{} {}L{} {}L{} {}M{} {}L{} {}",
        x(0.26),
        y(0.24),
        x(0.62),
        y(0.6),
        x(0.62),
        y(0.32),
        x(0.62),
        y(0.6),
        x(0.34),
        y(0.6),
        x(0.34),
        y(0.77),
        x(0.78),
        y(0.77),
    );
    let _ = writeln!(
        out,
        "<path d=\"{arrow}\" fill=\"none\" stroke=\"{ARROW}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
        coord(side * 0.11)
    );
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/html/page_marker/tests.rs"]
mod tests;
