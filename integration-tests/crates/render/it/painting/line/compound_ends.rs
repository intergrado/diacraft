//! The ends and the corners of compound lines.

use std::f64::consts::FRAC_1_SQRT_2;

use diacraft_doc::RowKey;
use diacraft_render::{Limits, Renderer, SkipKind, View};
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A line of `kind` from (1, 2) to (3, 2) on paper, 12 pt heavy unless another weight is named.
fn compound_line(kind: u32, weight: f64, cap: u32, pattern: u32, x: f64) -> ShapeBuilder {
    geometry_of(shape_at(1, x, 2.0, 2.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 2.0), ("Y", 0.0)])])
        .cell("FillPattern", "0")
        .cell("LineWeight", &weight.to_string())
        .cell("LinePattern", &pattern.to_string())
        .cell("LineCap", &cap.to_string())
        .cell("LineColor", "#000000")
        .cell("CompoundType", &kind.to_string())
}

/// A right angle from (1, 1) to (3, 1) and up to (3, 3), compound type 1, solid and with `cap`.
fn compound_elbow(weight: f64, cap: u32) -> ShapeBuilder {
    let rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 2.0), ("Y", 0.0)]), ("LineTo", vec![("X", 2.0), ("Y", 2.0)])];
    geometry_of(shape_at(1, 1.0, 1.0, 2.0, 2.0), rows)
        .cell("FillPattern", "0")
        .cell("LineWeight", &weight.to_string())
        .cell("LinePattern", "1")
        .cell("LineCap", &cap.to_string())
        .cell("LineColor", "#000000")
        .cell("CompoundType", "1")
}

#[test]
fn round_ends_of_compound_types_close_the_line_and_leave_its_gap_open() {
    let weight = 12.0 / 72.0;
    for kind in 1..=4 {
        let pic = draw(&one_page(vec![compound_line(kind, weight, 0, 1, 1.0)]));
        let (end, axis) = (3.0, 2.0);
        assert!(
            pic.is_dark(end + 0.25 * weight, axis),
            "type {kind}: a quarter of the weight past the end is ink: {:?}",
            pic.at(end + 0.25 * weight, axis)
        );
        assert!(
            pic.is_white(end + 0.5 * weight + 0.02, axis),
            "type {kind}: nothing past half the weight: {:?}",
            pic.at(end + 0.5 * weight + 0.02, axis)
        );
        let gap = match kind {
            1 => 0.0,
            2 => -0.2 * weight,
            3 => 0.2 * weight,
            _ => 0.25 * weight,
        };
        assert!(pic.is_white(end - 0.05, axis + gap), "type {kind}: the gap just inside the end is empty: {:?}", pic.at(end - 0.05, axis + gap));
    }
}

#[test]
fn a_see_through_compound_line_with_round_caps_has_one_alpha_all_over() {
    let weight = 12.0 / 72.0;
    let (start, end, axis) = (1.003, 3.003, 2.0);
    let doc = one_page(vec![compound_line(1, weight, 0, 1, start).cell("LineColorTrans", "0.5")]);
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits::unlimited_time());
    renderer.set_paper(None);
    let view = View::fit_page(&doc, 1, PPI).expect("the page has a size");
    let r = renderer.render(&doc, 1, &view);
    let pic = Pic { r, ppi: PPI, page_h: f64::from(view.height) / PPI };
    let darkest = pic.r.rgba_premul.as_chunks::<4>().0.iter().map(|p| p[3]).max().unwrap_or(0);
    assert!((126..=129).contains(&darkest), "half clear black has one alpha: {darkest}");
    let quarter = pic.at(end + 0.25 * weight, axis);
    assert!((126..=129).contains(&quarter[3]), "the closed end has the line's alpha: {quarter:?}");
    assert_eq!(quarter[3], darkest, "no part is darker than another: {darkest} at ({}, {})", end + 0.25 * weight, axis);
    for (x, y) in [
        (2.5, axis + weight / 3.0),
        (2.5, axis - weight / 3.0),
        (end, axis + weight / 3.0),
        (end, axis - weight / 3.0),
        (end + 0.02, axis + weight / 3.0),
    ] {
        let p = pic.at(x, y);
        assert_eq!(p[3], darkest, "one alpha at ({x}, {y}): {p:?}");
    }
}

#[test]
fn a_compound_line_with_a_round_cap_rounds_the_outer_corner_of_its_outer_band() {
    let weight = 0.6;
    let pic = draw(&one_page(vec![compound_elbow(weight, 0)]));
    let (cx, cy) = (3.0, 1.0);
    let sharp = (cx + weight / 2.0, cy - weight / 2.0);
    assert!(pic.is_white(sharp.0, sharp.1), "the outer corner point of the sharp line is empty: {:?}", pic.at(sharp.0, sharp.1));
    let middle = (cx + weight / 3.0 * FRAC_1_SQRT_2, cy - weight / 3.0 * FRAC_1_SQRT_2);
    assert!(pic.is_dark(middle.0, middle.1), "the outer band's arc at 45 degrees is ink: {:?}", pic.at(middle.0, middle.1));
    let inner = (cx + 0.12 * FRAC_1_SQRT_2, cy - 0.12 * FRAC_1_SQRT_2);
    assert!(pic.is_dark(inner.0, inner.1), "the outer band's round inner edge reaches 45 degrees: {:?}", pic.at(inner.0, inner.1));
    let gap = (cx + weight / 12.0 * FRAC_1_SQRT_2, cy - weight / 12.0 * FRAC_1_SQRT_2);
    assert!(pic.is_white(gap.0, gap.1), "the gap is empty at 45 degrees on its middle radius: {:?}", pic.at(gap.0, gap.1));
}

#[test]
fn a_path_of_ten_thousand_corners_is_charged_for_its_round_corners_and_ends() {
    let points: String = (0..10_002).map(|i| format!(",{},{}", f64::from(i) / 10_002.0, if i % 2 == 0 { 0.2 } else { 0.8 })).collect();
    let shape = |cap: &str| {
        geometry_of(shape_at(1, 0.5, 1.5, 3.0, 1.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.5)])])
            .row_type("Geometry", Some(0), RowKey::Ix(1), "PolylineTo")
            .row_cell("Geometry", Some(0), RowKey::Ix(1), "X", "3")
            .row_cell("Geometry", Some(0), RowKey::Ix(1), "Y", "0.5")
            .row_cell("Geometry", Some(0), RowKey::Ix(1), "A", &format!("POLYLINE(0,0{points})"))
            .cell("FillPattern", "0")
            .cell("LineWeight", "0.02")
            .cell("LineCap", cap)
            .cell("LinePattern", "1")
            .cell("LineColor", "#000000")
            .cell("CompoundType", "1")
    };
    let work = |cap: &str, max_work: u64| {
        let mut renderer = Renderer::new();
        renderer.set_limits(Limits { max_work, ..Limits::unlimited_time() });
        let pic = draw_with(&mut renderer, &one_page(vec![shape(cap)]));
        (pic, renderer.work_done())
    };
    let (_, flat) = work("1", u64::MAX);
    let budget = flat.saturating_add(10_000);
    let (cut, spent) = work("0", budget);
    assert!(spent <= budget, "{spent} of {budget}");
    assert!(cut.r.count(SkipKind::WorkLimit) > 0, "the arcs and the two half discs are counted: {:?}", cut.r.skipped);
    assert_eq!(cut.ink_pixels(), 0, "the line is left out");
}
