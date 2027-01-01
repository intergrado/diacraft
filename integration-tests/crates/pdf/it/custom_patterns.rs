//! Custom fill patterns in a PDF file: the tiles are vector paths inside a clip of the fill, and no picture. The pages are 4 by 4 inches at 72 points
//! to the inch, so paper inch `(x, y)` is point `(72 x, 288 - 72 y)`.

use std::sync::Arc;

use diacraft_render::SkipKind;
use diacraft_testkit::build::MasterBuilder;

use crate::support::*;

/// The tile `Gx1` is a page of half an inch with a blue square in its middle, on an unseen square as large as the page: two loose shapes, which repeat by the page.
fn patterned(flags: u32) -> diacraft_doc::Document {
    let tile = MasterBuilder::new()
        .name("Gx1")
        .cell("PageWidth", "0.5")
        .cell("PageHeight", "0.5")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(rect(6, 0.0, 0.0, 0.5, 0.5).cell("FillPattern", "0").cell("LinePattern", "0"))
        .shape(rect(5, 0.15, 0.15, 0.2, 0.2).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"));
    let shape = rect(1, 1.0, 1.0, 2.0, 2.0).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    let mut doc = base().master(1, tile).page(1, page(4.0, 4.0).shape(shape)).build();
    if let Some(master) = doc.masters.get_mut(0) {
        Arc::make_mut(master).pattern_flags = Some(flags);
    }
    doc
}

#[test]
fn a_repeated_tile_is_vector_paths_clipped_to_the_fill_and_a_centred_one_is_one_path() {
    let (out, seen) = export(&patterned(4), &plain());
    assert_eq!(out.count(SkipKind::CustomPattern), 0, "{:?}", out.skipped);
    assert!(seen.images.is_empty(), "no raster tile");
    let blue = seen.with_colour([0, 0, 255]);
    assert!(blue.len() >= 16, "{} copies", blue.len());
    assert!(!seen.clips.is_empty(), "clipped to the fill");
    // The first copy: (1.15, 1.15) to (1.35, 1.35) inches, points 82.8 to 97.2 across and 190.8 to 205.2 down.
    assert!(blue.iter().any(|p| close(p.bbox.x0, 82.8) && close(p.bbox.x1, 97.2) && close(p.bbox.y0, 190.8) && close(p.bbox.y1, 205.2)));
    assert!(seen.with_colour([255, 0, 0]).is_empty(), "the foreground is not painted");
    let (_, centred) = export(&patterned(4100), &plain());
    let one = centred.with_colour([0, 0, 255]);
    assert_eq!(one.len(), 1);
    // The centre of the fill is (2, 2): the square from 1.9 to 2.1 inches, points 136.8 to 151.2.
    assert!(close(one[0].bbox.x0, 136.8) && close(one[0].bbox.x1, 151.2), "{:?}", one[0].bbox);
}

/// The same shape in a PDF file: the marks of the pattern take the colors of the shape that wears them.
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
    let (out, seen) = export(&doc, &plain());
    assert_eq!(out.count(SkipKind::CustomPattern), 0, "{:?}", out.skipped);
    assert!(!seen.with_colour([0, 176, 80]).is_empty(), "the black mark takes the second color");
    assert!(!seen.with_colour([255, 255, 0]).is_empty(), "the white mark takes the first color");
    // (The paper of the file may be white, so the yellow mark is the proof that the white one was painted in the first color.)
    assert!(seen.with_colour([0, 0, 0]).is_empty(), "no mark is left black");
}

/// A line of 18 pt that wears, as `cell`, a master of two loose circles with no fill: one of 3 pt and one of 0.25 pt.
fn lined(cell: &str, flags: u32) -> diacraft_doc::Document {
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

/// The strokes of a line pattern and of a line end are written at their own weights, in points.
#[test]
fn the_strokes_of_a_line_pattern_and_of_a_line_end_keep_their_weights() {
    for (cell, flags) in [("LinePattern", 17), ("EndArrow", 2)] {
        let (out, seen) = export(&lined(cell, flags), &plain());
        assert_eq!(out.count(SkipKind::CustomPattern), 0, "{cell}: {:?}", out.skipped);
        let widths: Vec<f32> = seen.paths.iter().filter(|p| p.stroked).map(|p| p.width).collect();
        assert!(widths.iter().any(|w| (w - 3.0).abs() < 0.01), "{cell}: 3 pt: {widths:?}");
        assert!(widths.iter().any(|w| (w - 0.25).abs() < 0.01), "{cell}: 0.25 pt: {widths:?}");
    }
}
