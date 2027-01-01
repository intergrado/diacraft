//! A radial gradient from the middle of an edge: direction 4 starts at the middle of the top edge and 5
//! at the middle of the bottom edge, for a fill's gradient and for a line's. The box is 2 by 1 inches at (1, 1), black at the gradient's
//! start and white at its end.

use diacraft_doc::RowKey;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A 2 by 1 inch box at (1, 1) with a black to white gradient of the layout `dir`, on the fill (with no line) or on the line 0.2 inch heavy
/// (with no fill).
fn gradient_box(dir: u8, line: bool) -> ShapeBuilder {
    let (enabled, direction, section) =
        if line { ("LineGradientEnabled", "LineGradientDir", "LineGradient") } else { ("FillGradientEnabled", "FillGradientDir", "FillGradient") };
    let stop = |sb: ShapeBuilder, ix: u32, colour: &str, at: &str| {
        sb.row_cell(section, None, RowKey::Ix(ix), "GradientStopColor", colour).row_cell(section, None, RowKey::Ix(ix), "GradientStopPosition", at)
    };
    let sb = rect(1, 1.0, 1.0, 2.0, 1.0).cell(enabled, "1").cell(direction, &dir.to_string());
    let sb = if line { sb.cell("FillPattern", "0").cell("LineWeight", "0.2") } else { sb.cell("LinePattern", "0") };
    stop(stop(sb, 0, "#000000", "0"), 1, "#FFFFFF", "1")
}

/// The grey at the middle of the top edge and at the middle of the bottom edge, a little inside the fill or on the line.
fn edges(dir: u8, line: bool) -> (u8, u8) {
    let pic = draw(&one_page(vec![gradient_box(dir, line)]));
    let (top, bottom) = if line { (2.0, 1.0) } else { (1.97, 1.03) };
    let (top, bottom) = (pic.at(2.0, top), pic.at(2.0, bottom));
    assert!(top[3] == 255 && bottom[3] == 255, "direction {dir}, line {line}: painted at both edges: {top:?} {bottom:?}");
    (top[0], bottom[0])
}

#[test]
fn a_radial_gradient_of_4_starts_at_the_top_edge() {
    for line in [false, true] {
        let (top, bottom) = edges(4, line);
        assert!(top < 60 && bottom > 190, "line {line}: dark at the top ({top}), light at the bottom ({bottom})");
    }
}

#[test]
fn a_radial_gradient_of_5_starts_at_the_bottom_edge() {
    for line in [false, true] {
        let (top, bottom) = edges(5, line);
        assert!(bottom < 60 && top > 190, "line {line}: dark at the bottom ({bottom}), light at the top ({top})");
    }
}
