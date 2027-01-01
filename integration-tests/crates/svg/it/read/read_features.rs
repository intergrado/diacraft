//! What the reader makes of each part of the SVG language it supports: basic shapes, transforms, styles, gradients, copies, text.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2};

use diacraft_calc::{Budget, EvalOptions, OperandMode, recalc_all_with};
use diacraft_doc::{Owner, ShapeRef, ShapeType, SheetRef};
use diacraft_svg::read::{NoteKind, ReadError, Selection};

use crate::read_support::*;

/// A gradient on a box and what the shape gets: the ends, the places of the two stops, the angle, the stops and whether something is said.
type Fitted = (&'static str, [f64; 2], f64, &'static [(&'static str, f64)], bool);

/// A drawing of 4 by 4 inches with 100 units to the inch.
fn square(body: &str) -> String {
    drawing(4.0, 4.0, body)
}

fn only(s: &Selection) -> diacraft_doc::Shape {
    let shapes = top(s);
    assert_eq!(shapes.len(), 1, "one shape");
    shapes[0].clone()
}

/// Every Geometry section of a shape.
fn sections(shape: &diacraft_doc::Shape) -> usize {
    shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count()
}

#[track_caller]
fn at(ends: &[(f64, f64)], want: (f64, f64)) {
    assert!(ends.iter().any(|p| near(p.0, want.0) && near(p.1, want.1)), "a point at {want:?} among {ends:?}");
}

fn assert_recalculates(s: &Selection) {
    let report = recalc_all_with(&s.document, &Budget::default(), EvalOptions { operands: OperandMode::Live, ..EvalOptions::default() });
    assert!(report.differed.is_empty(), "{:?}", report.differed);
    assert!(report.unsupported.is_empty(), "{:?}", report.unsupported);
}

#[test]
fn a_circle_and_a_turned_ellipse_are_ellipse_rows_with_their_own_turn() {
    let s =
        ok(&square("<circle cx=\"100\" cy=\"100\" r=\"50\"/><ellipse cx=\"250\" cy=\"200\" rx=\"100\" ry=\"50\" transform=\"rotate(30 250 200)\"/>"));
    let shapes = top(&s);
    let circle = &shapes[0].sheet;
    close(num(circle, "Width"), 1.0, "the circle's width");
    close(num(circle, "Height"), 1.0, "the circle's height");
    close(num(circle, "PinX"), 1.0, "PinX");
    close(num(circle, "PinY"), 3.0, "PinY");
    close(num(circle, "Angle"), 0.0, "a circle has no turn");
    assert_eq!(rows(circle).len(), 1);
    assert_eq!(rows(circle)[0].0, "Ellipse");
    let ellipse = &shapes[1].sheet;
    close(num(ellipse, "Width"), 2.0, "the ellipse's width");
    close(num(ellipse, "Height"), 1.0, "the ellipse's height");
    close(num(ellipse, "Angle"), -std::f64::consts::PI / 6.0, "turned clockwise on the screen");
    close(num(ellipse, "PinX"), 2.5, "PinX");
    close(num(ellipse, "PinY"), 2.0, "PinY");
    assert_recalculates(&s);
}

#[test]
fn a_skew_makes_the_ellipse_that_is_its_image() {
    // The unit circle under (x, y) → (x + y, y) has singular values the golden ratio and its inverse.
    let s = ok(&square("<circle cx=\"0\" cy=\"0\" r=\"100\" transform=\"translate(200 200) skewX(45)\"/>"));
    let sheet = &only(&s).sheet;
    let phi = (1.0 + 5f64.sqrt()) / 2.0;
    close(num(sheet, "Width"), 2.0 * phi, "the long axis");
    close(num(sheet, "Height"), 2.0 / phi, "the short axis");
}

#[test]
fn a_rounded_rectangle_keeps_its_corners_as_curves() {
    let s = ok(&square("<rect x=\"0\" y=\"0\" width=\"200\" height=\"100\" rx=\"20\"/>"));
    let shape = only(&s);
    let kinds: Vec<String> = rows(&shape.sheet).into_iter().map(|r| r.0).collect();
    assert_eq!(kinds.iter().filter(|k| *k == "RelCubBezTo").count(), 4, "{kinds:?}");
    close(num(&shape.sheet, "Width"), 2.0, "Width");
}

#[test]
fn lines_polylines_and_polygons_have_their_points_and_their_closing_edge() {
    let s = ok(&square(
        "<line x1=\"0\" y1=\"0\" x2=\"200\" y2=\"0\" stroke=\"black\"/>\
         <polyline points=\"0,100 100,200 200,100\" fill=\"none\" stroke=\"black\"/>\
         <polygon points=\"200,200 300,300 200,300\" fill=\"blue\"/>",
    ));
    let shapes = top(&s);
    let line = &shapes[0].sheet;
    close(num(line, "Width"), 2.0, "a line's width");
    close(num(line, "Height"), 0.0, "a flat line has no height");
    close(num(line, "FillPattern"), 0.0, "a line has no fill");
    at(&page_ends(&[shapes[0]]), (0.0, 4.0));
    at(&page_ends(&[shapes[0]]), (2.0, 4.0));
    assert_eq!(rows(&shapes[1].sheet).len(), 3);
    close(num(&shapes[1].sheet, "FillPattern"), 0.0, "fill none");
    // The polygon closes: its last row returns to its first point.
    let ends = page_ends(&[shapes[2]]);
    assert_eq!(ends.first(), ends.last(), "{ends:?}");
    assert_recalculates(&s);
}

#[test]
fn mixed_transforms_compose_in_order() {
    // translate(100,100) rotate(90) scale(2,1): (50,0) goes to (100,0), then to (0,100), then to (100,200).
    let s = ok(&square("<path d=\"M0 0 L50 0 L50 10\" transform=\"translate(100 100) rotate(90) scale(2 1)\" fill=\"none\" stroke=\"red\"/>"));
    let shape = only(&s);
    let ends = page_ends(&[&shape]);
    at(&ends, (1.0, 3.0));
    at(&ends, (1.0, 2.0));
    at(&ends, (0.9, 2.0));
    close(num(&shape.sheet, "Angle"), -FRAC_PI_2, "turned with its axes");
    close(num(&shape.sheet, "Width"), 1.0, "scaled along its own x");
    close(num(&shape.sheet, "Height"), 0.1, "and not along its y");
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::UnevenLine), "{:?}", s.notes);
}

#[test]
fn a_mirrored_shape_stays_upright_with_its_outline_mirrored() {
    let s = ok(&square("<path d=\"M10 10 L90 10 L90 50 Z\" transform=\"translate(200 0) scale(-1 1)\" fill=\"red\"/>"));
    let shape = only(&s);
    close(num(&shape.sheet, "Angle"), 0.0, "a mirror is no turn");
    let ends = page_ends(&[&shape]);
    at(&ends, (1.9, 3.9));
    at(&ends, (1.1, 3.9));
    at(&ends, (1.1, 3.5));
}

#[test]
fn a_shear_is_baked_into_the_outline() {
    let s = ok(&square("<rect width=\"100\" height=\"100\" transform=\"skewX(45)\" fill=\"red\"/>"));
    let shape = only(&s);
    let ends = page_ends(&[&shape]);
    for want in [(0.0, 4.0), (1.0, 4.0), (2.0, 3.0), (1.0, 3.0)] {
        at(&ends, want);
    }
}

#[test]
fn several_subpaths_are_several_sections_and_a_ring_keeps_its_hole() {
    let s = ok(&square("<path d=\"M0 0 H100 V100 H0 Z M25 25 V75 H75 V25 Z M200 0 L300 0\" fill=\"black\" stroke=\"red\"/>"));
    let shape = only(&s);
    assert_eq!(sections(&shape), 3);
    close(num(&shape.sheet, "Width"), 3.0, "all subpaths are in the frame");
    assert_recalculates(&s);
}

/// Whether the fill of the shape's sections, as the renderer fills them, holds the page point.
fn filled(shape: &diacraft_doc::Shape, point: (f64, f64)) -> bool {
    use diacraft_geom::kurbo::{Point, Size};
    use diacraft_geom::{GeomRow, build_paths, combined_fill, even_odd_contains};
    let (w, h) = (num(&shape.sheet, "Width"), num(&shape.sheet, "Height"));
    let (px, py) = (num(&shape.sheet, "PinX"), num(&shape.sheet, "PinY"));
    let local = Point::new(point.0 - px + w / 2.0, point.1 - py + h / 2.0);
    let mut built = Vec::new();
    for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        let flag = |name: &str| section.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number) == Some(1.0);
        let geom: Vec<GeomRow> = section
            .rows
            .iter()
            .map(|r| {
                let get = |n: &str| r.cells.get(n).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0);
                match r.row_type.as_deref() {
                    Some("RelMoveTo") => GeomRow::RelMoveTo { x: get("X"), y: get("Y") },
                    Some("RelLineTo") => GeomRow::RelLineTo { x: get("X"), y: get("Y") },
                    Some("RelQuadBezTo") => GeomRow::RelQuadBezTo { x: get("X"), y: get("Y"), c_x: get("A"), c_y: get("B") },
                    Some("RelCubBezTo") => {
                        GeomRow::RelCubBezTo { x: get("X"), y: get("Y"), c1_x: get("A"), c1_y: get("B"), c2_x: get("C"), c2_y: get("D") }
                    }
                    other => panic!("a row of another kind: {other:?}"),
                }
            })
            .collect();
        let paths = build_paths(&geom, Size::new(w, h)).expect("builds");
        built.push((paths.fill, diacraft_geom::SectionFlags { no_fill: flag("NoFill"), no_line: flag("NoLine"), no_show: false }));
    }
    even_odd_contains(&combined_fill(built.iter().map(|(p, f)| (p, *f))), local)
}

#[test]
fn many_subpaths_are_packed_into_few_sections_with_the_same_fill() {
    // Twelve rings of squares in a row, each with a hole.
    let ring = |i: usize| {
        let x = i * 30;
        format!("M{x} 0 h20 v20 h-20 z M{} 5 v10 h10 v-10 z", x + 5)
    };
    let d: String = (0..12).map(ring).collect();
    for stroke in ["none", "red"] {
        let s = ok(&square(&format!("<path d=\"{d}\" fill=\"black\" stroke=\"{stroke}\"/>")));
        let shape = only(&s);
        assert!(sections(&shape) <= 2, "{}", sections(&shape));
        // The middle of each ring is not filled, its band is, and the gap between two rings is not.
        for i in 0..12 {
            let x = f64::from(u32::try_from(i * 30).unwrap()) / 100.0;
            assert!(!filled(&shape, (x + 0.1, 3.9)), "the hole of ring {i} ({stroke})");
            assert!(filled(&shape, (x + 0.02, 3.9)), "the band of ring {i} ({stroke})");
            if i < 11 {
                assert!(!filled(&shape, (x + 0.25, 3.9)), "the gap after ring {i} ({stroke})");
            }
        }
    }
}

#[test]
fn open_subpaths_among_many_stay_open_to_the_line() {
    let d: String = (0..10).map(|i| format!("M{} 0 L{} 50 L{} 0 ", i * 20, i * 20 + 5, i * 20 + 10)).collect();
    let s = ok(&square(&format!("<path d=\"{d}\" fill=\"black\" stroke=\"red\"/>")));
    let shape = only(&s);
    assert_eq!(sections(&shape), 2, "one to fill them, one to draw them open");
    let flags: Vec<(f64, f64)> = shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .map(|s| {
            let n = |name: &str| s.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
            (n("NoFill"), n("NoLine"))
        })
        .collect();
    assert_eq!(flags, [(0.0, 1.0), (1.0, 0.0)]);
    assert!(filled(&shape, (0.05, 3.9)), "an open subpath is filled as if closed");
}

#[test]
fn arcs_have_the_bounds_of_their_ellipse() {
    // A half disc of radius 1 inch, from (1, 2) to (3, 2) over the top.
    let s = ok(&square("<path d=\"M100 200 A100 100 0 0 1 300 200 Z\" fill=\"red\"/>"));
    let sheet = &only(&s).sheet;
    close(num(sheet, "PinX"), 2.0, "PinX");
    assert!((num(sheet, "Width") - 2.0).abs() < 1e-3, "{}", num(sheet, "Width"));
    assert!((num(sheet, "Height") - 1.0).abs() < 1e-3, "{}", num(sheet, "Height"));
    assert!((num(sheet, "PinY") - 2.5).abs() < 1e-3, "{}", num(sheet, "PinY"));
}

#[test]
fn styles_come_from_attributes_style_sheets_and_style_attributes_in_that_order() {
    let s = ok(&square(
        "<style>.a { fill: #00f; stroke-width: 4 } #one { fill: #0f0 }</style>\
         <g fill=\"#f00\" stroke=\"#000\" stroke-width=\"1\">\
         <rect id=\"one\" class=\"a\" width=\"10\" height=\"10\"/>\
         <rect class=\"a\" y=\"20\" width=\"10\" height=\"10\" style=\"fill: #ff0\"/>\
         <rect y=\"40\" width=\"10\" height=\"10\" fill=\"currentColor\" color=\"#abc\"/></g>",
    ));
    let group = only(&s);
    let fills: Vec<String> = group.children.iter().map(|c| txt(&c.sheet, "FillForegnd")).collect();
    assert_eq!(fills, ["#00FF00", "#FFFF00", "#AABBCC"]);
    let widths: Vec<f64> = group.children.iter().map(|c| num(&c.sheet, "LineWeight")).collect();
    close(widths[0], 0.04, "the sheet's width beats the group's");
    close(widths[2], 0.01, "inherited");
}

#[test]
fn opacity_becomes_transparency_and_group_opacity_is_noted() {
    let s = ok(&square(
        "<g opacity=\"0.5\"><rect width=\"10\" height=\"10\" fill=\"red\" fill-opacity=\"0.8\"/>\
         <rect x=\"20\" width=\"10\" height=\"10\" fill=\"rgba(0,0,255,0.5)\" stroke=\"black\" stroke-opacity=\"0\"/></g>",
    ));
    let group = only(&s);
    close(num(&group.children.get(0).unwrap().sheet, "FillForegndTrans"), 0.6, "0.8 of a half");
    let second = &group.children.get(1).unwrap().sheet;
    // A colour's own alpha is held in 256 steps, as CSS colours are: a half is 128 of 255.
    close(num(second, "FillForegndTrans"), 1.0 - 128.0 / 255.0 * 0.5, "a half of a half");
    close(num(second, "LinePattern"), 0.0, "an invisible line is none");
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::GroupOpacity));
}

#[test]
fn an_inherited_opacity_is_the_groups_own() {
    let s = ok(&square("<g opacity=\"0.5\"><rect width=\"10\" height=\"10\" fill=\"red\" opacity=\"inherit\"/></g>"));
    let group = only(&s);
    close(num(&group.children.get(0).unwrap().sheet, "FillForegndTrans"), 0.75, "a half of a half");
}

#[test]
fn line_cap_dashes_and_widths_are_the_shapes_cells() {
    let s = ok(&square(
        "<line x2=\"100\" stroke=\"black\" stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"3pt\"/>\
         <line y1=\"20\" x2=\"100\" y2=\"20\" stroke=\"black\" stroke-width=\"2\" stroke-dasharray=\"14 10\"/>\
         <line y1=\"40\" x2=\"100\" y2=\"40\" stroke=\"black\" stroke-width=\"2\" stroke-linecap=\"square\" stroke-dasharray=\"2 4\"/>",
    ));
    let shapes = top(&s);
    close(num(&shapes[0].sheet, "LineCap"), 0.0, "round");
    close(num(&shapes[0].sheet, "LineWeight"), 4.0 / 100.0 * 1.0, "3 pt is 4 user units");
    close(num(&shapes[1].sheet, "LineCap"), 1.0, "butt");
    close(num(&shapes[1].sheet, "LinePattern"), 2.0, "dashes");
    close(num(&shapes[2].sheet, "LineCap"), 2.0, "square");
    close(num(&shapes[2].sheet, "LinePattern"), 23.0, "a mark of one width and a gap of two");
}

#[test]
fn a_vector_effect_keeps_the_width_through_a_scale() {
    let s = ok(&square(
        "<g transform=\"scale(10)\"><line x2=\"10\" stroke=\"black\" vector-effect=\"non-scaling-stroke\"/>\
         <line y1=\"2\" x2=\"10\" y2=\"2\" stroke=\"black\"/></g>",
    ));
    let group = only(&s);
    // 1 user unit of the viewport (0.96 px at 100 units an inch) against 10 of the group's.
    close(num(&group.children.get(0).unwrap().sheet, "LineWeight"), 1.0 / 96.0, "not scaled");
    close(num(&group.children.get(1).unwrap().sheet, "LineWeight"), 0.1, "scaled");
}

fn stops(shape: &diacraft_doc::Shape, section: &str) -> Vec<(String, f64)> {
    shape
        .sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == section)
        .map(|s| {
            s.rows
                .iter()
                .map(|r| {
                    let c = r.cells.get("GradientStopColor").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap();
                    let p = r.cells.get("GradientStopPosition").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
                    (c, p)
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_linear_gradient_keeps_its_direction_and_stops() {
    let gradient = "<linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\
                    <stop offset=\"0\" stop-color=\"#ff0000\"/><stop offset=\"100%\" style=\"stop-color:#0000ff\"/></linearGradient>";
    let s = ok(&square(&format!("<defs>{gradient}</defs><rect width=\"200\" height=\"100\" fill=\"url(#g)\"/>")));
    let shape = only(&s);
    close(num(&shape.sheet, "FillGradientEnabled"), 1.0, "a gradient");
    close(num(&shape.sheet, "FillGradientDir"), 0.0, "linear");
    // Top to bottom is 90 degrees, the angle growing clockwise.
    close(num(&shape.sheet, "FillGradientAngle"), FRAC_PI_2, "top to bottom");
    assert_eq!(stops(&shape, "FillGradient"), [("#FF0000".to_owned(), 0.0), ("#0000FF".to_owned(), 1.0)]);
    assert!(s.notes.is_empty(), "{:?}", s.notes);
}

#[test]
fn a_gradient_stop_current_color_is_the_stops_own() {
    let s = ok(&square(
        "<linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"currentColor\" color=\"blue\"/>\
         <stop offset=\"1\" stop-color=\"#ff0000\"/></linearGradient>\
         <rect width=\"10\" height=\"10\" fill=\"url(#g)\" color=\"#00ff00\"/>",
    ));
    let shape = only(&s);
    assert_eq!(stops(&shape, "FillGradient")[0].0, "#0000FF", "the stop's own color, not the shape's");
}

#[test]
fn a_gradient_in_the_pages_units_is_laid_over_the_shapes_box_and_cut_at_its_ends() {
    // From x = 0 to x = 400 over a rectangle from 100 to 300: the box sees the middle half.
    let s = ok(&square(
        "<linearGradient id=\"g\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"0\" x2=\"400\" y2=\"0\">\
         <stop offset=\"0\" stop-color=\"#000000\"/><stop offset=\"1\" stop-color=\"#ff0000\"/></linearGradient>\
         <rect x=\"100\" width=\"200\" height=\"100\" fill=\"url(#g)\"/>",
    ));
    let shape = only(&s);
    close(num(&shape.sheet, "FillGradientAngle"), 0.0, "left to right");
    assert_eq!(stops(&shape, "FillGradient"), [("#400000".to_owned(), 0.0), ("#BF0000".to_owned(), 1.0)]);
}

#[test]
fn a_hard_colour_change_at_the_edge_keeps_the_colour_inside_each_shape() {
    let s = ok(&square(
        r##"<linearGradient id="g" gradientUnits="userSpaceOnUse" x2="200">
            <stop offset="0" stop-color="red"/><stop offset="0.5" stop-color="red"/>
            <stop offset="0.5" stop-color="blue"/><stop offset="1" stop-color="blue"/>
            </linearGradient>
            <rect width="100" height="100" fill="url(#g)"/>
            <rect x="100" width="100" height="100" fill="url(#g)"/>"##,
    ));
    let shapes = top(&s);
    assert_eq!(shapes.len(), 2);
    for (shape, colour) in shapes.iter().zip(["#FF0000", "#0000FF"]) {
        assert_eq!(stops(shape, "FillGradient"), [(colour.to_owned(), 0.0), (colour.to_owned(), 1.0)]);
    }
}

#[test]
fn a_gradient_across_a_box_turns_with_the_box_and_takes_its_inherited_stops() {
    let s = ok(&square(
        "<linearGradient id=\"base\"><stop offset=\"0\" stop-color=\"white\"/><stop offset=\"0.5\" stop-color=\"#888\"/>\
         <stop offset=\"1\" stop-color=\"black\"/></linearGradient>\
         <linearGradient id=\"d\" href=\"#base\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"/>\
         <rect width=\"100\" height=\"100\" fill=\"url(#d)\"/>",
    ));
    let shape = only(&s);
    // A diagonal of a square in box units is a diagonal on the page, from the top left.
    close(num(&shape.sheet, "FillGradientAngle"), FRAC_PI_4, "down and right");
    let got = stops(&shape, "FillGradient");
    assert_eq!(got.len(), 3);
    close(got[1].1, 0.5, "the middle stop stays in the middle");
}

#[test]
fn a_diagonal_gradient_uses_the_shapes_unit_square_even_on_a_wide_box() {
    let s = ok(&square(
        r#"<linearGradient id="g" x2="100%" y2="100%">
            <stop offset="0" stop-color="red"/><stop offset="1" stop-color="blue"/>
            </linearGradient><rect width="200" height="100" fill="url(#g)"/>"#,
    ));
    let shape = only(&s);
    close(num(&shape.sheet, "FillGradientAngle"), FRAC_PI_4, "the top right and bottom left corners have the same colour");
    assert_eq!(stops(&shape, "FillGradient"), [("#FF0000".to_owned(), 0.0), ("#0000FF".to_owned(), 1.0)]);
    assert!(s.notes.iter().any(|n| n.kind.words().contains("diagonal gradients")));
}

#[test]
fn a_short_diagonal_in_page_units_keeps_the_positions_of_its_stops() {
    let s = ok(&square(
        r#"<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="75" y1="25" x2="125" y2="75">
            <stop offset="0" stop-color="red"/><stop offset="1" stop-color="blue"/>
            </linearGradient><rect width="200" height="100" fill="url(#g)"/>"#,
    ));
    let shape = only(&s);
    // In the unit square the colour changes twice as fast across the width as down the height.
    close(num(&shape.sheet, "FillGradientAngle"), 0.5_f64.atan(), "45 degrees on the page");
    let got = stops(&shape, "FillGradient");
    let half = 0.5 / 5.0_f64.sqrt();
    assert!(got.iter().any(|(c, p)| c == "#FF0000" && near(*p, 0.5 - half)), "{got:?}");
    assert!(got.iter().any(|(c, p)| c == "#0000FF" && near(*p, 0.5 + half)), "{got:?}");
    assert!(s.notes.is_empty(), "{:?}", s.notes);
}

/// The brightness the fill of `shape` has at `u` and `v`, shares of its box from the lower left: the gradient is laid out in the unit box.
/// For a gradient of greys.
fn brightness(shape: &diacraft_doc::Shape, u: f64, v: f64) -> f64 {
    let (sin, cos) = num(&shape.sheet, "FillGradientAngle").sin_cos();
    let place = 0.5 + (u - 0.5) * cos - (v - 0.5) * sin;
    let greys: Vec<(f64, f64)> = stops(shape, "FillGradient")
        .iter()
        .map(|(colour, at)| (*at, f64::from(u8::from_str_radix(&colour[1..3], 16).expect("a red channel"))))
        .collect();
    let after = greys.iter().position(|(at, _)| *at > place).unwrap_or(greys.len());
    match (after.checked_sub(1).and_then(|i| greys.get(i)), greys.get(after)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (place - a.0) / (b.0 - a.0),
        (Some(only), None) | (None, Some(only)) => only.1,
        (None, None) => panic!("no stops"),
    }
}

#[test]
fn a_slanted_gradient_has_the_colours_of_the_picture_and_is_drawn_together_only_where_it_runs_past_the_ends() {
    // The ends of the gradient in shares of the box from the top left, and whether the shape's own gradient holds all of it.
    let cases = [
        ((0.2, 0.9, 0.7, 0.1), true),
        ((0.3, 0.3, 0.6, 0.5), true),
        ((0.0, 0.0, 1.0, 1.0), false),
        ((1.0, 0.0, 0.0, 1.0), false),
        // One end past its corner, and one end alone past the shape's own.
        ((-0.2, 0.0, 1.0, 1.0), false),
        ((0.0, 0.0, 0.5, 0.5), false),
    ];
    for (width, height) in [(200.0, 100.0), (100.0, 200.0), (100.0, 100.0)] {
        for ((x1, y1, x2, y2), held) in cases {
            let s = ok(&square(&format!(
                r##"<linearGradient id="g" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"><stop offset="0" stop-color="#000"/>
                    <stop offset="1" stop-color="#fff"/></linearGradient><rect width="{width}" height="{height}" fill="url(#g)"/>"##
            )));
            let shape = only(&s);
            let (dx, dy): (f64, f64) = (x2 - x1, y2 - y1);
            let check = |u: f64, v: f64| {
                let share = ((u - x1) * dx + (1.0 - v - y1) * dy) / (dx * dx + dy * dy);
                let (got, want) = (brightness(&shape, u, v), share.clamp(0.0, 1.0) * 255.0);
                assert!((got - want).abs() < 1.0, "{width} x {height}, ({x1}, {y1}) to ({x2}, {y2}), at ({u}, {v}): {got}, wanted {want}");
            };
            // The middle and the two corners the gradient runs between have their colours always.
            let (right, up) = (f64::from(u8::from(dx > 0.0)), f64::from(u8::from(dy < 0.0)));
            for (u, v) in [(0.5, 0.5), (right, up), (1.0 - right, 1.0 - up)] {
                check(u, v);
            }
            if held {
                for i in 0..=20 {
                    for j in 0..=20 {
                        check(f64::from(i) / 20.0, f64::from(j) / 20.0);
                    }
                }
            }
            assert_eq!(s.notes.is_empty(), held, "({x1}, {y1}) to ({x2}, {y2}): {:?}", s.notes);
        }
    }
}

#[test]
fn a_gradient_is_fitted_from_corner_to_corner_kept_inside_and_cut_when_longer_than_the_shape() {
    // The ends of the gradient in shares of the box and its two stops, then the angle, the stops and whether something is said.
    let cases: [Fitted; 3] = [
        (r#"x2="1" y2="1""#, [0.0, 1.0], FRAC_PI_4, &[("#FF0000", 0.0), ("#0000FF", 1.0)], true),
        (r#"x2="1" y2="0""#, [0.25, 0.75], 0.0, &[("#FF0000", 0.0), ("#FF0000", 0.25), ("#0000FF", 0.75), ("#0000FF", 1.0)], false),
        (r#"x1="-0.5" x2="1.5" y2="0""#, [0.0, 1.0], 0.0, &[("#BF0040", 0.0), ("#4000BF", 1.0)], false),
    ];
    for (ends, [from, to], angle, want, said) in cases {
        let s = ok(&square(&format!(
            r##"<linearGradient id="g" {ends}><stop offset="{from}" stop-color="red"/>
                <stop offset="{to}" stop-color="blue"/></linearGradient><rect width="200" height="100" fill="url(#g)"/>"##
        )));
        let shape = only(&s);
        close(num(&shape.sheet, "FillGradientAngle"), angle, ends);
        let got = stops(&shape, "FillGradient");
        assert_eq!(got.iter().map(|(colour, _)| colour.as_str()).collect::<Vec<_>>(), want.iter().map(|w| w.0).collect::<Vec<_>>(), "{ends}");
        assert!(got.iter().zip(want).all(|(a, b)| near(a.1, b.1)), "{ends}: {got:?}");
        assert_eq!(!s.notes.is_empty(), said, "{ends}: {:?}", s.notes);
    }
}

#[test]
fn a_colour_that_only_a_corner_shows_is_kept_there() {
    let banded = |edge: &str| {
        ok(&square(&format!(
            r##"<linearGradient id="g" x2="1" y2="1"><stop offset="{edge}" stop-color="red"/><stop offset="{edge}" stop-color="blue"/>
                </linearGradient><rect width="200" height="100" fill="url(#g)"/>"##
        )))
    };
    let colours = |s: &Selection| -> Vec<String> { stops(&only(s), "FillGradient").into_iter().map(|(colour, _)| colour).collect() };
    // The first red eighth is a corner past the start of the shape's gradient, so the change moves to the start. A red quarter reaches into it.
    let corner = banded("0.125");
    assert_eq!(colours(&corner), ["#FF0000", "#0000FF", "#0000FF"]);
    close(stops(&only(&corner), "FillGradient")[1].1, 0.0, "the change is at the start");
    assert_eq!(
        corner.notes.iter().map(|n| (n.kind.words(), n.count)).collect::<Vec<_>>(),
        [("some diagonal gradients have their colours closer together", 1)]
    );
    let quarter = banded("0.25");
    assert_eq!(colours(&quarter), ["#FF0000", "#FF0000", "#0000FF", "#0000FF"]);
    close(stops(&only(&quarter), "FillGradient")[1].1, 0.5 - 0.25 * SQRT_2, "a change within the shape's gradient keeps its place");
    assert!(quarter.notes.is_empty(), "{:?}", quarter.notes);
}

#[test]
fn colours_that_no_part_of_the_shape_shows_do_not_move_a_slanted_gradient() {
    // The box runs from 0.4 to 0.6 of the gradient. Its colours change from 0.48 to 0.52: before and after that one colour is held to the
    // corners, or changes only past them.
    let within = |others: [&str; 2]| {
        ok(&square(&format!(
            r##"<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="-200" y1="-200" x2="300" y2="300">
                <stop offset="0" stop-color="{}"/><stop offset="0.3" stop-color="red"/><stop offset="0.48" stop-color="red"/>
                <stop offset="0.52" stop-color="blue"/><stop offset="0.7" stop-color="blue"/><stop offset="1" stop-color="{}"/>
                </linearGradient><rect width="100" height="100" fill="url(#g)"/>"##,
            others[0], others[1]
        )))
    };
    for others in [["red", "blue"], ["lime", "yellow"]] {
        let s = within(others);
        let got = stops(&only(&s), "FillGradient");
        assert_eq!(got.iter().map(|(colour, _)| colour.as_str()).collect::<Vec<_>>(), ["#FF0000", "#FF0000", "#0000FF", "#0000FF"], "{others:?}");
        close(got[1].1, 0.5 - 0.1 * SQRT_2, "the first change keeps its place");
        close(got[2].1, 0.5 + 0.1 * SQRT_2, "and so does the last");
        assert!(s.notes.is_empty(), "{others:?}: {:?}", s.notes);
    }
}

#[test]
fn a_hard_colour_change_at_the_edge_is_right_whichever_way_the_gradient_runs() {
    // Three stops at the one place: the middle one is never seen. From right to left, the right box is red and the left one blue.
    let s = ok(&square(
        r##"<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="200" x2="0">
            <stop offset="0" stop-color="red"/><stop offset="0.5" stop-color="red"/><stop offset="0.5" stop-color="lime"/>
            <stop offset="0.5" stop-color="blue"/><stop offset="1" stop-color="blue"/></linearGradient>
            <rect width="100" height="100" fill="url(#g)" stroke="url(#g)"/>
            <rect x="100" width="100" height="100" fill="url(#g)" stroke="url(#g)"/>"##,
    ));
    let shapes = top(&s);
    assert_eq!(shapes.len(), 2);
    for (shape, colour) in shapes.iter().zip(["#0000FF", "#FF0000"]) {
        for section in ["FillGradient", "LineGradient"] {
            assert_eq!(stops(shape, section), [(colour.to_owned(), 0.0), (colour.to_owned(), 1.0)], "{section}");
        }
    }
}

#[test]
fn a_gradient_chain_that_hits_its_limit_is_noted() {
    let mut defs = String::new();
    for i in 0..16 {
        defs.push_str(&format!("<linearGradient id=\"g{i}\" href=\"#g{}\"/>", i + 1));
    }
    defs.push_str("<linearGradient id=\"g16\"><stop offset=\"0\" stop-color=\"red\"/><stop offset=\"1\" stop-color=\"blue\"/></linearGradient>");
    let s = ok(&square(&format!("<defs>{defs}</defs><rect width=\"10\" height=\"10\" fill=\"url(#g0)\" stroke=\"black\"/>")));
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::GradientStops), "{:?}", s.notes);
}

#[test]
fn a_radial_gradient_is_approximated_and_noted() {
    let s = ok(&square(
        "<radialGradient id=\"r\"><stop offset=\"0\" stop-color=\"white\"/><stop offset=\"1\" stop-color=\"black\"/></radialGradient>\
         <circle cx=\"100\" cy=\"100\" r=\"50\" fill=\"url(#r)\"/>",
    ));
    let shape = only(&s);
    close(num(&shape.sheet, "FillGradientDir"), 3.0, "from the middle");
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::RadialGradient));
}

#[test]
fn a_user_space_radial_gradient_paints_a_flat_line() {
    let s = ok(&square(
        "<radialGradient id=\"r\" gradientUnits=\"userSpaceOnUse\" cx=\"50\" cy=\"50\" r=\"50\">\
         <stop offset=\"0\" stop-color=\"white\"/><stop offset=\"1\" stop-color=\"black\"/></radialGradient>\
         <line x2=\"100\" y1=\"20\" y2=\"20\" stroke=\"url(#r)\" stroke-width=\"2\"/>",
    ));
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::RadialGradient), "{:?}", s.notes);
    let shape = only(&s);
    close(num(&shape.sheet, "LineGradientEnabled"), 1.0, "a radial gradient on the line");
}

#[test]
fn a_use_copies_an_element_or_a_symbol_into_its_place() {
    let s = ok(&square(
        "<defs><rect id=\"box\" width=\"50\" height=\"50\"/>\
         <symbol id=\"mark\" viewBox=\"0 0 10 10\"><circle cx=\"5\" cy=\"5\" r=\"5\"/><rect width=\"2\" height=\"2\"/></symbol></defs>\
         <use href=\"#box\" x=\"100\" y=\"100\" fill=\"#123456\"/>\
         <use xmlns:xlink=\"http://www.w3.org/1999/xlink\" xlink:href=\"#mark\" x=\"200\" y=\"200\" width=\"100\" height=\"100\"/>",
    ));
    let shapes = top(&s);
    assert_eq!(shapes.len(), 2);
    assert_eq!(txt(&shapes[0].sheet, "FillForegnd"), "#123456", "the use passes its fill on");
    close(num(&shapes[0].sheet, "PinX"), 1.25, "moved");
    assert_eq!(shapes[1].kind, ShapeType::Group);
    close(num(&shapes[1].sheet, "Width"), 1.0, "scaled into the use's size");
    assert_eq!(shapes[1].children.len(), 2);
}

#[test]
fn an_inner_svg_has_its_own_viewport() {
    let s = ok(&square(
        "<svg x=\"100\" y=\"100\" width=\"200\" height=\"200\" viewBox=\"0 0 20 20\"><rect x=\"5\" y=\"5\" width=\"10\" height=\"10\"/></svg>",
    ));
    let group = only(&s);
    close(num(&group.sheet, "Width"), 1.0, "ten of its units are 100 of ours");
    close(num(&group.sheet, "PinX"), 2.0, "in the middle");
}

#[test]
fn a_switch_takes_its_first_supported_child_and_foreign_content_is_passed_over() {
    let s = ok(&square(
        "<switch><foreignObject requiredExtensions=\"http://example.com/x\" width=\"10\" height=\"10\"/>\
         <g><rect width=\"10\" height=\"10\"/></g></switch>\
         <x:shape xmlns:x=\"urn:other\"><x:inner/></x:shape><metadata><rdf/></metadata>",
    ));
    assert_eq!(s.ids.len(), 1);
}

#[test]
fn a_foreign_namespace_element_and_its_attributes_are_ignored() {
    let s = ok("<s:svg xmlns:s=\"http://www.w3.org/2000/svg\" xmlns:ink=\"urn:ink\" width=\"96\" height=\"96\">\
         <ink:namedview><s:rect width=\"5\" height=\"5\"/></ink:namedview>\
         <s:rect ink:label=\"x\" width=\"96\" height=\"48\"/></s:svg>");
    assert_eq!(s.ids.len(), 1, "only the drawing's own rectangle");
    close(s.size.0, 1.0, "96 px");
}

#[test]
fn scripts_events_animations_and_links_are_named_and_not_run() {
    let s = ok(&square(
        "<script>alert(1)</script><a href=\"https://example.com/\"><rect width=\"10\" height=\"10\" onclick=\"x()\">\
         <animate attributeName=\"x\" to=\"5\"/></rect></a>",
    ));
    let kinds: Vec<NoteKind> = s.notes.iter().map(|n| n.kind).collect();
    for want in [NoteKind::ScriptIgnored, NoteKind::AnimationIgnored, NoteKind::LinkIgnored] {
        assert!(kinds.contains(&want), "{want:?} in {kinds:?}");
    }
}

#[test]
fn units_and_sizes_without_a_view_box_are_physical() {
    for (width, inches) in [("2in", 2.0), ("50.8mm", 2.0), ("144pt", 2.0), ("192", 2.0), ("192px", 2.0), ("5.08cm", 2.0), ("12pc", 2.0)] {
        let s = ok(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"1in\"><rect width=\"96\" height=\"96\"/></svg>"));
        close(s.size.0, inches, width);
        close(num(&top(&s)[0].sheet, "Width"), 1.0, "96 px are an inch");
    }
}

#[test]
fn a_view_box_keeps_its_aspect_ratio_unless_told_not_to() {
    let svg = |ratio: &str| {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4in\" height=\"2in\" viewBox=\"0 0 100 100\" {ratio}>\
             <rect width=\"100\" height=\"100\"/></svg>"
        )
    };
    let s = ok(&svg(""));
    close(num(&top(&s)[0].sheet, "Width"), 2.0, "meet");
    close(num(&top(&s)[0].sheet, "PinX"), 2.0, "in the middle");
    let s = ok(&svg("preserveAspectRatio=\"none\""));
    close(num(&top(&s)[0].sheet, "Width"), 4.0, "stretched");
    let s = ok(&svg("preserveAspectRatio=\"xMinYMin meet\""));
    close(num(&top(&s)[0].sheet, "PinX"), 1.0, "at the start");
}

#[test]
fn a_drawing_with_no_size_takes_its_view_box_or_its_content() {
    let s = ok("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 192 96\"><rect width=\"10\" height=\"10\"/></svg>");
    assert_eq!(s.size, (2.0, 1.0));
    let s = ok("<svg><rect x=\"10\" y=\"10\" width=\"182\" height=\"86\"/></svg>");
    assert_eq!(s.size, (2.0, 1.0), "from the top left corner to the content's far corner");
    close(num(&top(&s)[0].sheet, "PinY"), 1.0 - (10.0 + 43.0) / 96.0, "placed from the top");
}

#[test]
fn a_width_with_no_height_and_no_view_box_keeps_the_width_and_takes_the_content_height() {
    let s = ok("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"960\"><rect width=\"96\" height=\"96\"/></svg>");
    close(s.size.0, 10.0, "960 px are 10 inches");
    close(s.size.1, 1.0, "the content's height");
}

#[test]
fn a_height_with_no_width_and_no_view_box_keeps_the_height_and_takes_the_content_width() {
    let s = ok("<svg xmlns=\"http://www.w3.org/2000/svg\" height=\"960\"><rect width=\"96\" height=\"96\"/></svg>");
    close(s.size.1, 10.0, "960 px are 10 inches");
    close(s.size.0, 1.0, "the content's width");
}

#[test]
fn a_height_alone_is_held_to_the_size_limits() {
    for (height, want) in [("0", ReadError::Empty), ("2e6", ReadError::Malformed { element: "svg", what: "an unreadable size" })] {
        let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" height=\"{height}\"><rect width=\"96\" height=\"96\"/></svg>");
        assert_eq!(refused(&svg), want, "height {height}");
    }
}

#[test]
fn a_document_type_with_only_a_public_identifier_reads() {
    let s = ok("<?xml version=\"1.0\"?><!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">\
         <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><rect width=\"5\" height=\"5\"/></svg>");
    assert_eq!(s.ids.len(), 1);
}

#[test]
fn titles_and_descriptions_become_alt_text() {
    let s = ok(&square("<g><title>Pump</title><desc>The feed pump</desc><rect width=\"10\" height=\"10\"/></g>"));
    let page = s.page;
    let alt = diacraft_doc::alt_text::read_in(&s.document, &SheetRef::Shape(ShapeRef::top(Owner::Page(page), 0)));
    assert_eq!(alt.title.text, "Pump");
    assert_eq!(alt.description.text, "The feed pump");
    // A bare group that only names one shape is that shape's name; one with an attribute, two things or a named member stays a group.
    assert_eq!(top(&s)[0].kind, ShapeType::Shape);
    for kept in [
        "<g id=\"a\"><title>Pump</title><rect width=\"10\" height=\"10\"/></g>",
        "<g><title>Pump</title><rect width=\"10\" height=\"10\"/><rect x=\"20\" width=\"10\" height=\"10\"/></g>",
        "<g><title>Pump</title><rect width=\"10\" height=\"10\"><title>Casing</title></rect></g>",
        "<g><rect width=\"10\" height=\"10\"/></g>",
    ] {
        assert_eq!(top(&ok(&square(kept)))[0].kind, ShapeType::Group, "{kept}");
    }
    // A copy of one element is one shape, named by the copy when the element has no name.
    let copied = ok(&square("<defs><rect id=\"r\" width=\"10\" height=\"10\"/></defs><use href=\"#r\"><title>Copy</title></use>"));
    assert_eq!(top(&copied)[0].kind, ShapeType::Shape);
    let alt = diacraft_doc::alt_text::read_in(&copied.document, &SheetRef::Shape(ShapeRef::top(Owner::Page(copied.page), 0)));
    assert_eq!(alt.title.text, "Copy");
}

#[test]
fn what_visibility_hides_is_left_out_whatever_it_is() {
    let s = ok(&square(
        "<image visibility=\"hidden\" href=\"a.png\" width=\"10\" height=\"10\"/>\
         <g visibility=\"hidden\"><foreignObject width=\"10\" height=\"10\"/><blink/></g><rect width=\"10\" height=\"10\"/>",
    ));
    assert_eq!(s.ids.len(), 1, "only the rectangle shows");
}

#[test]
fn text_lines_runs_and_looks_are_one_label() {
    let s = ok(&square(
        "<text x=\"100\" y=\"100\" font-size=\"20\" text-anchor=\"middle\" font-family=\"monospace\">\
         <tspan x=\"100\">First</tspan><tspan x=\"100\" dy=\"25\" font-weight=\"bold\">Second <tspan font-style=\"italic\" fill=\"red\">line</tspan></tspan>\
         </text>",
    ));
    let label = only(&s);
    assert_eq!(text_of(&label), "First\nSecond line");
    let sheet = &label.sheet;
    close(row_num(sheet, "Paragraph", 0, "HorzAlign").unwrap(), 1.0, "centred");
    close(row_num(sheet, "Paragraph", 0, "SpLine").unwrap(), 0.25, "the lines are 25 units apart");
    close(num(sheet, "PinX"), 1.0, "centred on the anchor");
    // The first baseline is three quarters down a line of 0.25 inch.
    close(num(sheet, "PinY") + num(sheet, "Height") / 2.0, 3.0 + 0.75 * 0.25, "the top");
    close(num(sheet, "Height"), 0.5, "two lines");
    assert_eq!(row_txt(sheet, "Character", 0, "Font").as_deref(), Some("Liberation Mono"));
    close(row_num(sheet, "Character", 1, "Style").unwrap(), 1.0, "bold");
    close(row_num(sheet, "Character", 2, "Style").unwrap(), 3.0, "bold italic");
    assert_eq!(row_txt(sheet, "Character", 2, "Color").as_deref(), Some("#FF0000"));
    assert_recalculates(&s);
}

#[test]
fn text_set_apart_is_separate_labels_in_a_group_and_turned_text_turns() {
    let s = ok(&square(
        "<text y=\"50\" font-size=\"10\"><tspan x=\"10\">A</tspan><tspan x=\"200\">B</tspan></text>\
         <text transform=\"translate(200 200) rotate(-90)\" font-size=\"10\">Up</text>",
    ));
    let shapes = top(&s);
    assert_eq!(shapes[0].kind, ShapeType::Group);
    let words: Vec<String> = shapes[0].children.iter().map(|c| text_of(c)).collect();
    assert_eq!(words, ["A", "B"]);
    let up = &shapes[1].sheet;
    close(num(up, "Angle"), FRAC_PI_2, "reads upward");
    // The anchor is at the label's left end, which is now at the bottom.
    let (pin_x, pin_y, w, h) = (num(up, "PinX"), num(up, "PinY"), num(up, "Width"), num(up, "Height"));
    close(pin_y - w / 2.0, 2.0, "starts at the anchor");
    // Turned to read upward, the letters' tops are to the left: the baseline is three quarters of a line right of the box's left edge.
    close(pin_x - h / 2.0 + 0.75 * 1.2 * 0.1, 2.0, "on its baseline");
}

#[test]
fn white_space_in_text_collapses_unless_preserved() {
    let s = ok(&square("<text y=\"50\">\n   Two   spaces\n and a break  </text><text y=\"100\" xml:space=\"preserve\"> kept  </text>"));
    let shapes = top(&s);
    assert_eq!(text_of(shapes[0]), "Two spaces and a break");
    assert_eq!(text_of(shapes[1]), " kept  ");
}

#[test]
fn white_space_values_keep_spaces_only_where_they_should() {
    let text = |space: &str, body: &str| {
        let s = ok(&square(&format!("<text x=\"10\" y=\"20\" font-size=\"10\" white-space=\"{space}\">{body}</text>")));
        text_of(top(&s)[0])
    };
    assert_eq!(text("pre-line", "a   b"), "a b", "pre-line collapses spaces");
    assert_eq!(text("pre-line", "a\nb"), "a b", "a line break becomes a space, which is all the reader can hold");
    for space in ["pre", "pre-wrap", "break-spaces"] {
        assert_eq!(text(space, "a   b"), "a   b", "{space} keeps spaces");
    }
}

#[test]
fn letter_spacing_and_word_spacing_are_both_kept() {
    for style in ["letter-spacing=\"2px\" word-spacing=\"normal\"", "letter-spacing=\"normal\" word-spacing=\"2px\""] {
        let s = ok(&square(&format!("<text x=\"10\" y=\"20\" {style}>abc</text>")));
        assert!(s.notes.iter().any(|n| n.kind == NoteKind::TextSpacing), "{style}: {:?}", s.notes);
    }
}

#[test]
fn spacing_in_em_and_ex_is_kept() {
    for style in ["letter-spacing=\"0.1em\"", "word-spacing=\"0.1em\"", "letter-spacing=\"0.2ex\"", "word-spacing=\"0.2ex\""] {
        let s = ok(&square(&format!("<text x=\"10\" y=\"20\" {style}>abc</text>")));
        assert!(s.notes.iter().any(|n| n.kind == NoteKind::TextSpacing), "{style}: {:?}", s.notes);
    }
}

#[test]
fn invisible_things_make_no_shapes() {
    let s = ok(&square(
        "<rect width=\"10\" height=\"10\" fill=\"none\"/><rect width=\"10\" height=\"10\" visibility=\"hidden\"/>\
         <rect width=\"10\" height=\"10\" display=\"none\"/><g display=\"none\"><rect width=\"10\" height=\"10\"/></g>\
         <rect width=\"10\" height=\"10\" opacity=\"0\"/><rect width=\"0\" height=\"10\"/><g/>\
         <rect x=\"50\" width=\"10\" height=\"10\"/>",
    ));
    assert_eq!(s.ids.len(), 1);
}

#[test]
fn a_nonzero_fill_that_differs_from_even_odd_is_noted() {
    let s = ok(&square("<path d=\"M0 0 H100 V100 H0 Z M20 20 H80 V80 H20 Z\"/>"));
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::FillRule), "{:?}", s.notes);
    let s = ok(&square("<path d=\"M0 0 H100 V100 H0 Z M20 20 H80 V80 H20 Z\" fill-rule=\"evenodd\"/>"));
    assert!(s.notes.is_empty(), "{:?}", s.notes);
}

#[test]
fn a_clip_that_holds_everything_changes_nothing() {
    let s = ok(&square(
        "<clipPath id=\"c\"><rect width=\"400\" height=\"400\"/></clipPath><g clip-path=\"url(#c)\"><rect x=\"10\" width=\"50\" height=\"50\"/></g>",
    ));
    assert_eq!(s.ids.len(), 1);
    assert!(s.notes.is_empty());
}
