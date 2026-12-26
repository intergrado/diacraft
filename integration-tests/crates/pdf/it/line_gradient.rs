//! A line's gradient in a PDF: the stroke is painted with a pattern whose matrix lays it over the box of
//! the line's path, and a rectangular one is rectangles cut to the outline of the line. The page is 4 by 4 inches, 72 points to the inch.

use std::collections::BTreeSet;

use diacraft_doc::RowKey;
use diacraft_testkit::build::ShapeBuilder;
use kurbo::Point;

use crate::support::*;

/// A 2 by 2 inch square at (1, 1) with no fill, a line 0.2 inch heavy and a red to blue gradient of the layout `dir` on it.
fn square(dir: u8) -> ShapeBuilder {
    let stop = |sb: ShapeBuilder, ix: u32, colour: &str, at: &str| {
        sb.row_cell("LineGradient", None, RowKey::Ix(ix), "GradientStopColor", colour).row_cell(
            "LineGradient",
            None,
            RowKey::Ix(ix),
            "GradientStopPosition",
            at,
        )
    };
    let sb = rect(1, 1.0, 1.0, 2.0, 2.0)
        .cell("FillPattern", "0")
        .cell("LineWeight", "0.2")
        .cell("LineGradientEnabled", "1")
        .cell("LineGradientDir", &dir.to_string());
    stop(stop(sb, 0, "#FF0000", "0"), 1, "#0000FF", "1")
}

#[test]
fn a_radial_line_gradient_is_a_pattern_with_the_matrix_of_the_box() {
    let (_, seen) = export(&one_page(vec![square(3)]), &plain());
    assert!(seen.paths.iter().any(|p| p.stroked && p.rgba.is_none()), "a stroke painted with a pattern: {:?}", seen.paths);
    assert!(!seen.shadings.is_empty(), "a shading");
    for matrix in &seen.shadings {
        let [a, b, c, d, ..] = matrix.as_coeffs();
        let middle = *matrix * Point::new(0.5, 0.5);
        // The unit square onto the box: 2 inches are 144 points, and its middle (2, 2) inches is at (144, 144) either way up.
        assert!(close(a.abs(), 144.0) && close(d.abs(), 144.0) && close(b, 0.0) && close(c, 0.0), "{:?}", matrix.as_coeffs());
        assert!(close(middle.x, 144.0) && close(middle.y, 144.0), "{middle:?}");
    }
}

#[test]
fn a_rectangular_line_gradient_is_rectangles_cut_to_the_line() {
    let (_, seen) = export(&one_page(vec![square(10)]), &plain());
    assert!(seen.paths.iter().all(|p| !p.stroked || p.rgba.is_some()), "no pattern on a stroke");
    assert!(!seen.clips.is_empty(), "cut to the outline");
    let colours: BTreeSet<[u8; 4]> = seen.paths.iter().filter(|p| !p.stroked).filter_map(|p| p.rgba).collect();
    assert!(colours.len() > 10, "the colours between red and blue: {colours:?}");
}
