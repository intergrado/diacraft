//! A line's gradient in an SVG file: the stroke refers to a gradient whose transform lays it over the box
//! of the line's path, and a rectangular one is rectangles cut to the outline of the line. The page is 4 by 4 inches at 96 pixels to the inch.

use std::collections::BTreeSet;

use diacraft_doc::RowKey;
use diacraft_svg::SvgOptions;
use diacraft_testkit::build::ShapeBuilder;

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
fn a_radial_line_gradient_is_a_stroke_of_a_gradient_laid_over_the_box() {
    let (_, root) = export(&one_page(vec![square(3)]), &SvgOptions::default());
    let gradients = named(&root, "radialGradient");
    assert_eq!(gradients.len(), 1, "one gradient");
    let got = numbers(attr(gradients[0], "gradientTransform"));
    // The unit square onto the box: 2 inches are 192 pixels, y down.
    let want = [192.0, 0.0, 0.0, -192.0, 96.0, 288.0];
    assert!(got.len() == 6 && got.iter().zip(want).all(|(a, b)| close(*a, b)), "{got:?}");
    let url = format!("url(#{})", attr(gradients[0], "id"));
    assert!(named(&root, "path").iter().any(|p| p.attr("stroke") == Some(url.as_str())), "the stroke refers to it");
}

#[test]
fn a_rectangular_line_gradient_is_rectangles_cut_to_the_line() {
    let (_, root) = export(&one_page(vec![square(10)]), &SvgOptions::default());
    assert!(named(&root, "path").iter().all(|p| !p.attr("stroke").is_some_and(|s| s.starts_with("url"))), "no gradient on a stroke");
    assert!(!named(&root, "clipPath").is_empty(), "cut to the outline");
    let colours: BTreeSet<&str> = named(&root, "path").iter().filter_map(|p| p.attr("fill")).filter(|f| f.starts_with('#')).collect();
    assert!(colours.len() > 10, "the colours between red and blue: {colours:?}");
}
