//! A radial gradient from the middle of an edge in an SVG file: direction 4 starts at the middle of the
//! top edge and 5 at the middle of the bottom edge. The page is 4 by 4 inches at 96 pixels to the inch, and the box is 2 by 1 at (1, 1).

use diacraft_doc::RowKey;
use diacraft_svg::SvgOptions;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A 2 by 1 inch box at (1, 1) with a black to white gradient of the layout `dir`, on the fill or on the line.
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
    // Pixels, y down: the box spans x 96 to 288 and y 192 to 288.
    for (dir, want) in [(4, (192.0, 192.0)), (5, (192.0, 288.0))] {
        for line in [false, true] {
            let what = format!("direction {dir}, line {line}");
            let (_, root) = export(&one_page(vec![gradient_box(dir, line)]), &SvgOptions::default());
            let gradients = named(&root, "radialGradient");
            assert_eq!(gradients.len(), 1, "{what}: one gradient");
            let m = numbers(attr(gradients[0], "gradientTransform"));
            assert_eq!(m.len(), 6, "{what}: a matrix {m:?}");
            let (cx, cy) = (numbers(attr(gradients[0], "cx"))[0], numbers(attr(gradients[0], "cy"))[0]);
            let got = (m[0] * cx + m[2] * cy + m[4], m[1] * cx + m[3] * cy + m[5]);
            assert!(close(got.0, want.0) && close(got.1, want.1), "{what}: the centre {got:?}, not {want:?}");
        }
    }
}
