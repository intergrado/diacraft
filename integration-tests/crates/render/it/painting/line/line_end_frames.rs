//! What a line end's master stands by: the pin of its one top shape, or the middle of its page for two or more.

use std::f64::consts::{FRAC_PI_2, PI};

use diacraft_render::SkipKind;
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};

use crate::painting::fill::custom_patterns::with_masters;
use crate::painting::fill::pattern_tile::guide;
use crate::support::*;

/// A triangle of 0.25 by 0.25 inch that points to the right, the middle of its box at (`x`, `y`) and its pin there.
fn triangle(id: u32, x: f64, y: f64) -> ShapeBuilder {
    let rows = [(0.0, 0.0), (0.25, 0.125), (0.0, 0.25), (0.0, 0.0)];
    let kinds = ["MoveTo", "LineTo", "LineTo", "LineTo"];
    let rows = kinds.into_iter().zip(rows).map(|(kind, (x, y))| (kind, vec![("X", x), ("Y", y)])).collect();
    pinned_in_the_middle(geometry_of(shape_at(id, x, y, 0.25, 0.25), rows), 0.25)
}

/// A circle of 0.1 inch with its middle at (`x`, `y`).
fn circle(id: u32, x: f64, y: f64) -> ShapeBuilder {
    let rows = vec![("Ellipse", vec![("X", 0.05), ("Y", 0.05), ("A", 0.1), ("B", 0.05), ("C", 0.05), ("D", 0.1)])];
    pinned_in_the_middle(geometry_of(shape_at(id, x, y, 0.1, 0.1), rows), 0.1)
}

/// `shape`, whose sides are `side`, with its pin in its middle, filled and with no outline.
fn pinned_in_the_middle(shape: ShapeBuilder, side: f64) -> ShapeBuilder {
    let middle = (side / 2.0).to_string();
    shape.cell("LocPinX", &middle).cell("LocPinY", &middle).cell("FillPattern", "1").cell("LinePattern", "0")
}

/// The triangle at (0.125, 0.25) and the circle at (0.4, 0.25) of a page of 0.5 by 0.5 inch.
fn loose() -> Vec<ShapeBuilder> {
    vec![triangle(5, 0.125, 0.25), circle(6, 0.4, 0.25)]
}

/// The same two as one group of 0.45 by 0.25 inch, its pin in its middle.
fn grouped() -> ShapeBuilder {
    shape_at(5, 0.225, 0.25, 0.45, 0.25)
        .cell("LocPinX", "0.225")
        .cell("LocPinY", "0.125")
        .group()
        .child(triangle(6, 0.125, 0.125))
        .child(circle(7, 0.4, 0.125))
}

/// A line of 18 points from (1, 1) to (4, 1) that ends in the master `Dart` of `shapes` at the medium size, not scaled. The master's page is 0.5 by 0.5 inch, or has no size.
fn ending_in(shapes: Vec<ShapeBuilder>, has_a_page: bool) -> Pic {
    let line = geometry_of(shape_at(1, 1.0, 1.0, 3.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 3.0), ("Y", 0.0)])])
        .cell("FillPattern", "0")
        .cell("LineWeight", "0.25")
        .cell("LinePattern", "1")
        .cell("LineCap", "1")
        .cell("LineColor", "#000000")
        .formula("EndArrow", "USE(\"Dart\")", "254")
        .cell("EndArrowSize", "2");
    let mut master = MasterBuilder::new().name("Dart");
    if has_a_page {
        master = master.cell("PageWidth", "0.5").cell("PageHeight", "0.5").cell("PageScale", "1").cell("DrawingScale", "1");
    }
    let master = shapes.into_iter().fold(master, MasterBuilder::shape);
    let pic = draw(&with_masters(page(5.0, 2.0).shape(line), vec![(master, 2)]));
    assert_eq!(pic.r.count(SkipKind::CustomLineEnd), 0, "drawn as its master and not as number 4: {:?}", pic.r.skipped);
    pic
}

/// Asserts at each of `points`, inches from the end of the line and from its middle, whether there is ink.
fn assert_ink(pic: &Pic, points: &[((f64, f64), bool)]) {
    for ((x, y), inked) in points {
        for y in [1.0 + y, 1.0 - y] {
            assert_eq!(pic.is_dark(4.0 + x, y), *inked, "{x} from the end, at {y}: {:?}", pic.at(4.0 + x, y));
        }
    }
}

/// The page is as high as the line is thick, so all is drawn at half its size: a triangle of 0.125 inch, whose tip, the middle of the page, stands at the end of the line, and a circle of 0.05 inch
/// 0.075 inch past it.
#[test]
fn a_line_end_of_loose_shapes_stands_by_the_middle_of_its_page() {
    let points = [
        ((-0.2, 0.1), true),
        ((-0.11, 0.04), true),
        ((-0.11, 0.08), false),
        ((-0.03, 0.0), true),
        ((0.03, 0.0), false),
        ((0.075, 0.015), true),
        ((0.075, 0.04), false),
        ((0.12, 0.0), false),
    ];
    assert_ink(&ending_in(loose(), true), &points);
}

/// The group is as high as the line is thick, so all is drawn at its size: the middle of the group stands at the end of the line, 0.025 inch behind the tip of the triangle.
#[test]
fn a_line_end_of_one_group_stands_by_the_pin_of_the_group() {
    let points = [
        ((-0.2, 0.09), true),
        ((-0.05, 0.02), true),
        ((-0.05, 0.06), false),
        ((0.06, 0.0), false),
        ((0.175, 0.035), true),
        ((0.175, 0.065), false),
        ((0.24, 0.0), false),
    ];
    let group = ending_in(vec![grouped()], true);
    assert_ink(&group, &points);
    // Loose shapes on a page with no size are laid by the box round them, which is the group's.
    assert!(ending_in(loose(), false).r.rgba_premul == group.r.rgba_premul, "the box round loose shapes");
}

/// A right triangle of 0.5 by 0.25 inch with its right angle at the lower left, whose pin in its own frame is (`pin_x`, `pin_y`).
fn right_triangle(pin_x: f64, pin_y: f64) -> ShapeBuilder {
    let rows = [(0.0, 0.0), (0.5, 0.0), (0.0, 0.25), (0.0, 0.0)];
    let kinds = ["MoveTo", "LineTo", "LineTo", "LineTo"];
    let rows = kinds.into_iter().zip(rows).map(|(kind, (x, y))| (kind, vec![("X", x), ("Y", y)])).collect();
    geometry_of(shape_at(5, 1.0, 2.0, 0.5, 0.25), rows)
        .cell("LocPinX", &pin_x.to_string())
        .cell("LocPinY", &pin_y.to_string())
        .cell("FillPattern", "1")
        .cell("LinePattern", "0")
}

/// Asserts that the right triangle stands upright with its lower-left corner (`x`, `y`) from the end of the line.
fn assert_right_triangle(pic: &Pic, (x, y): (f64, f64), what: &str) {
    for ((across, up), inked) in [((0.04, 0.03), true), ((0.04, 0.2), true), ((0.42, 0.02), true), ((0.42, 0.15), false), ((0.2, 0.22), false)] {
        let at = (4.0 + x + across, 1.0 + y + up);
        assert_eq!(pic.is_dark(at.0, at.1), inked, "{what}: {across} across and {up} up: {:?}", pic.at(at.0, at.1));
    }
}

/// The only top shape is laid in its own frame by its pin: as it is, turned by 90 degrees and flipped it gives one picture, wherever it stands on the page. With its pin in the middle of its box
/// that middle stands at the end of the line, and with the pin at its lower-left corner that corner.
#[test]
fn the_only_shape_of_a_line_end_is_laid_in_its_own_frame_by_its_pin() {
    for (pin, corner) in [((0.25, 0.125), (-0.25, -0.125)), ((0.0, 0.0), (0.0, 0.0))] {
        let end = |cells: &[(&str, f64)]| {
            let shape = cells.iter().fold(right_triangle(pin.0, pin.1), |shape, (cell, value)| shape.cell(cell, &value.to_string()));
            ending_in(vec![shape], true)
        };
        let plain = end(&[]);
        assert_right_triangle(&plain, corner, "as it is");
        for (what, cells) in [("turned", &[("Angle", FRAC_PI_2)][..]), ("flipped", &[("FlipX", 1.0)]), ("elsewhere", &[("PinX", 3.0), ("PinY", 0.5)])]
        {
            assert!(end(cells).r.rgba_premul == plain.r.rgba_premul, "{what} with the pin at {pin:?}: another picture");
        }
    }
}

/// The turn of a member of the only group counts, and so does that of one of two top shapes.
#[test]
fn a_member_and_one_of_two_top_shapes_of_a_line_end_keep_their_turns() {
    let member = shape_at(5, 0.225, 0.25, 0.45, 0.25)
        .cell("LocPinX", "0.225")
        .cell("LocPinY", "0.125")
        .group()
        .child(triangle(6, 0.125, 0.125).cell("Angle", &PI.to_string()))
        .child(circle(7, 0.4, 0.125));
    assert_ink(&ending_in(vec![member], true), &[((-0.05, 0.06), true), ((0.01, 0.09), true), ((0.175, 0.035), true)]);
    let one_of_two = vec![triangle(5, 0.125, 0.25).cell("Angle", &PI.to_string()), circle(6, 0.4, 0.25)];
    assert_ink(&ending_in(one_of_two, true), &[((-0.02, 0.035), true), ((-0.11, 0.03), false)]);
}

/// A guide counts as a top shape and is not drawn: a triangle beside one is laid by the page of 0.5 by 0.5 inch, whose middle is its tip, at half its size.
#[test]
fn a_guide_counts_as_a_top_shape_of_a_line_end_and_is_not_drawn() {
    let end = ending_in(vec![guide(9, 0.4, 0.2), triangle(5, 0.125, 0.25)], true);
    assert_ink(
        &end,
        &[((-0.2, 0.1), true), ((-0.11, 0.04), true), ((-0.11, 0.08), false), ((-0.03, 0.0), true), ((0.03, 0.0), false), ((0.075, 0.0), false)],
    );
}
