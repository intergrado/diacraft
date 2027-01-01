//! Custom fill and line patterns in an SVG file: the tiles are vector paths through the same walk as the window, inside a clip path of the fill, and no
//! picture; past the cap the fill is the foreground and the export lists the skip. The pages are 4 by 4 inches at 96 pixels to the inch.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_render::SkipKind;
use diacraft_svg::SvgOptions;
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};

use crate::support::*;

/// A document whose page holds a 2 by 2 inch rectangle at (1, 1) filled with `USE("Gx1")` over a red foreground, and the tile `Gx1` (`page` inches square, a blue square of `side` in its
/// middle, on an unseen square as large as the page: two loose shapes, which repeat by the page) with `flags`.
fn patterned(page_side: f64, side: f64, flags: u32) -> Document {
    let at = (page_side - side) / 2.0;
    let tile = MasterBuilder::new()
        .name("Gx1")
        .cell("PageWidth", &page_side.to_string())
        .cell("PageHeight", &page_side.to_string())
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(rect(6, 0.0, 0.0, page_side, page_side).cell("FillPattern", "0").cell("LinePattern", "0"))
        .shape(rect(5, at, at, side, side).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"));
    let shape: ShapeBuilder =
        rect(1, 1.0, 1.0, 2.0, 2.0).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    let mut doc = base().master(1, tile).page(1, page(4.0, 4.0).shape(shape)).build();
    if let Some(master) = doc.masters.get_mut(0) {
        Arc::make_mut(master).pattern_flags = Some(flags);
    }
    doc
}

#[test]
fn a_repeated_tile_is_paths_inside_a_clip_of_the_fill_and_no_picture() {
    let (out, root) = export(&patterned(0.5, 0.2, 4), &SvgOptions::default());
    assert_eq!(out.count(SkipKind::CustomPattern), 0, "{:?}", out.skipped);
    assert!(named(&root, "image").is_empty(), "no raster tile");
    let blue: Vec<&diacraft_opc::xml::El> = named(&root, "path").into_iter().filter(|p| p.attr("fill") == Some("#0000ff")).collect();
    // Four by four tiles cover the fill (and their neighbours may be written, cut away by the clip).
    assert!(blue.len() >= 16, "{} copies", blue.len());
    let clips = named(&root, "clipPath");
    assert!(!clips.is_empty(), "the copies are clipped to the fill");
    // The first copy's square: (1.15, 1.15) to (1.35, 1.35) inches is pixels 110.4 to 129.6 across and 254.4 to 273.6 down.
    assert!(
        blue.iter().any(|p| {
            let (x0, y0, x1, y1) = bbox(attr(p, "d"));
            close(x0, 110.4) && close(x1, 129.6) && close(y0, 254.4) && close(y1, 273.6)
        }),
        "a copy at the shape's corner"
    );
    assert!(named(&root, "path").iter().all(|p| p.attr("fill") != Some("#ff0000")), "the foreground is not painted");
}

#[test]
fn past_the_cap_the_fill_is_its_foreground_and_the_skip_is_listed() {
    let (out, root) = export(&patterned(0.001, 0.0004, 4), &SvgOptions::default());
    assert_eq!(out.count(SkipKind::CustomPattern), 1, "{:?}", out.skipped);
    assert!(named(&root, "path").iter().any(|p| p.attr("fill") == Some("#ff0000")));
    assert!(named(&root, "path").iter().all(|p| p.attr("fill") != Some("#0000ff")));
}

/// The same shape in an SVG file: the marks of the pattern take the colors of the shape that wears them.
#[test]
fn the_marks_take_the_colors_of_the_shape_that_wears_the_pattern() {
    let tile = MasterBuilder::new()
        .name("Gx1")
        .cell("PageWidth", "0.5")
        .cell("PageHeight", "0.5")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(rect(5, 0.05, 0.05, 0.2, 0.2).cell("FillPattern", "1").cell("FillForegnd", "#000000").cell("LinePattern", "0"))
        .shape(rect(6, 0.25, 0.25, 0.2, 0.2).cell("FillPattern", "1").cell("FillForegnd", "#FFFFFF").cell("LinePattern", "0"));
    let shape = rect(1, 1.0, 1.0, 2.0, 2.0)
        .formula("FillPattern", "USE(\"Gx1\")", "254")
        .cell("FillForegnd", "#FFFF00")
        .cell("FillBkgnd", "#00B050")
        .cell("LinePattern", "0");
    let mut doc = base().master(1, tile).page(1, page(4.0, 4.0).shape(shape)).build();
    if let Some(master) = doc.masters.get_mut(0) {
        Arc::make_mut(master).pattern_flags = Some(4);
    }
    let (out, root) = export(&doc, &SvgOptions::default());
    assert_eq!(out.count(SkipKind::CustomPattern), 0, "{:?}", out.skipped);
    let filled = |colour: &str| named(&root, "path").iter().filter(|p| p.attr("fill") == Some(colour)).count();
    assert!(filled("#00b050") > 0, "the black mark takes the second color");
    assert!(filled("#ffff00") > 0, "the white mark takes the first color");
    // (The paper of the file is white, so a white mark that stayed would not count apart from it: the yellow one is the proof.)
    assert_eq!(filled("#000000"), 0, "no mark is left black");
}

/// The stroke widths, in pixels at 96 to the inch, of the paths of a file that are stroked and not filled.
fn stroke_widths(root: &diacraft_opc::xml::El) -> Vec<f64> {
    let mut widths: Vec<f64> = named(root, "path")
        .into_iter()
        .filter(|p| p.attr("stroke").is_some_and(|s| s != "none"))
        .filter_map(|p| p.attr("stroke-width")?.parse().ok())
        .collect();
    widths.sort_by(f64::total_cmp);
    widths.dedup_by(|a, b| (*a - *b).abs() < 0.001);
    widths
}

/// A line of 18 pt that wears, as `cell`, a master of two loose circles with no fill: one of 3 pt and one of 0.25 pt.
fn lined(cell: &str, flags: u32) -> Document {
    let circle = |id: u32, x: f64, d: f64, weight: &str| {
        let half = d / 2.0;
        let rows = vec![("Ellipse", vec![("X", half), ("Y", half), ("A", d), ("B", half), ("C", half), ("D", d)])];
        geometry_of(shape_at(id, x - half, 0.125 - half, d, d), rows)
            .cell("FillPattern", "0")
            .cell("LinePattern", "1")
            .cell("LineColor", "#000000")
            .cell("LineWeight", weight)
    };
    let master = MasterBuilder::new()
        .name("Rings")
        .cell("PageWidth", "0.5")
        .cell("PageHeight", "0.25")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(circle(5, 0.125, 0.2, "0.0416666666666667"))
        .shape(circle(6, 0.375, 0.1, "0.00347222222222222"));
    let line = geometry_of(shape_at(1, 0.5, 2.0, 3.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 3.0), ("Y", 0.0)])])
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineWeight", "0.25")
        .cell("EndArrowSize", "2")
        .formula(cell, "USE(\"Rings\")", "254");
    let mut doc = base().master(1, master).page(1, page(4.0, 4.0).shape(line)).build();
    if let Some(master) = doc.masters.get_mut(0) {
        Arc::make_mut(master).pattern_flags = Some(flags);
    }
    doc
}

/// The strokes of a line pattern and of a line end are written at their own weights: 3 pt is 4 pixels, and 0.25 pt a third of one.
#[test]
fn the_strokes_of_a_line_pattern_and_of_a_line_end_keep_their_weights() {
    for (cell, flags) in [("LinePattern", 17), ("EndArrow", 2)] {
        let (out, root) = export(&lined(cell, flags), &SvgOptions::default());
        assert_eq!(out.count(SkipKind::CustomPattern), 0, "{cell}: {:?}", out.skipped);
        let widths = stroke_widths(&root);
        assert!(widths.iter().any(|w| (w - 4.0).abs() < 0.01), "{cell}: 3 pt: {widths:?}");
        assert!(widths.iter().any(|w| (w - 1.0 / 3.0).abs() < 0.01), "{cell}: 0.25 pt: {widths:?}");
    }
}
