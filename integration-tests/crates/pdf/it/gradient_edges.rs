//! A radial gradient from the middle of an edge in a PDF: direction 4 starts at the middle of the top
//! edge and 5 at the middle of the bottom edge. The page is 4 by 4 inches, 72 points to the inch, and the box is 2 by 1 at (1, 1).

use diacraft_doc::RowKey;
use diacraft_testkit::build::ShapeBuilder;
use kurbo::Point;

use crate::support::*;

/// A 2 by 1 inch box at (1, 1) with no line and a black to white gradient of the layout `dir`, on the fill or on the line.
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

#[test]
fn a_radial_gradient_of_4_starts_at_the_top_edge_and_of_5_at_the_bottom_edge() {
    // Device points, y down: the box spans x 72 to 216 and y 144 to 216.
    for (dir, centre) in [(4, Point::new(144.0, 144.0)), (5, Point::new(144.0, 216.0))] {
        for line in [false, true] {
            let what = format!("direction {dir}, line {line}");
            let (_, seen) = export(&one_page(vec![gradient_box(dir, line)]), &plain());
            assert!(!seen.radial_centers.is_empty(), "{what}: a radial shading: {:?}", seen.shadings);
            for got in &seen.radial_centers {
                assert!(close(got.x, centre.x) && close(got.y, centre.y), "{what}: the centre {got:?}, not {centre:?}");
            }
        }
    }
}
