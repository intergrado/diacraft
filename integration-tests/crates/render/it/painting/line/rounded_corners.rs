//! The corners that `Rounding` rounds in an outline of lines and curves, seen on the page.

use diacraft_render::View;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A row of a path: a line, or an elliptical arc that goes through a point.
type Row = (&'static str, Vec<(&'static str, f64)>);

fn to(x: f64, y: f64) -> Row {
    ("LineTo", vec![("X", x), ("Y", y)])
}

/// The arc of an ellipse with axes along the sides of the shape, `ratio` times as wide as it is high.
fn arc(end: (f64, f64), via: (f64, f64), ratio: f64) -> Row {
    ("EllipticalArcTo", vec![("X", end.0), ("Y", end.1), ("A", via.0), ("B", via.1), ("C", 0.0), ("D", ratio)])
}

/// A red shape with no line, 2 by 1.5 inches from (1, 1), with this outline and `Rounding` of 0.12 inch.
fn figure(start: (f64, f64), rows: Vec<Row>) -> ShapeBuilder {
    let mut all = vec![("MoveTo", vec![("X", start.0), ("Y", start.1)])];
    all.extend(rows);
    geometry_of(shape_at(1, 1.0, 1.0, 2.0, 1.5), all)
        .cell("FillForegnd", "#FF0000")
        .cell("FillPattern", "1")
        .cell("LinePattern", "0")
        .cell("Rounding", "0.12")
}

/// Whether the shape's corner at this place in its frame is cut away: white where the corner was, red where the arc of 0.12 inch passes. `inward` points from the corner into the shape.
fn is_round(pic: &Pic, corner: (f64, f64), inward: (f64, f64)) -> bool {
    let at = |far: f64| (1.0 + corner.0 + inward.0 * far, 1.0 + corner.1 + inward.1 * far);
    // The arc of a right angle stands 0.0497 inch off its corner, 0.035 along each side.
    let (outside, inside) = (at(0.02), at(0.055));
    pic.is_white(outside.0, outside.1) && pic.is_red(inside.0, inside.1)
}

/// A sheet of paper with a wave along its lower edge.
fn document() -> ShapeBuilder {
    let wave = [arc((1.0, 0.1875), (1.5, 0.0), 1.0), arc((0.0, 0.1875), (0.5, 0.375), 1.0)];
    figure((0.0, 0.1875), [to(0.0, 1.5), to(2.0, 1.5), to(2.0, 0.1875)].into_iter().chain(wave).collect())
}

/// A box whose right side is half an ellipse.
fn delay() -> ShapeBuilder {
    figure((0.0, 0.0), vec![to(1.25, 0.0), arc((1.25, 1.5), (2.0, 0.75), 1.0), to(0.0, 1.5), to(0.0, 0.0)])
}

#[test]
fn the_corners_of_a_document_and_of_a_delay_between_two_lines_are_round() {
    let pic = draw(&one_page(vec![document()]));
    assert!(is_round(&pic, (0.0, 1.5), (1.0, -1.0)), "the upper left corner of the sheet");
    assert!(is_round(&pic, (2.0, 1.5), (-1.0, -1.0)), "the upper right corner of the sheet");
    let pic = draw(&one_page(vec![delay()]));
    assert!(is_round(&pic, (0.0, 0.0), (1.0, 1.0)), "the lower left corner of the delay");
    assert!(is_round(&pic, (0.0, 1.5), (1.0, -1.0)), "the upper left corner of the delay");
}

/// The same picture at 400 pixels to the inch, for a corner whose round is a hundredth of an inch deep.
fn fine(shape: ShapeBuilder) -> Pic {
    let doc = one_page(vec![shape]);
    let mut renderer = untimed();
    let view = View::fit_page(&doc, 1, 400.0).expect("the page has a size");
    let r = renderer.render(&doc, 1, &view);
    let page_h = f64::from(view.height) / 400.0;
    Pic { r, ppi: 400.0, page_h }
}

/// Whether the round of the shape's corner stands `depth` inches off the corner in the direction of `degrees`: white at three quarters of the way, red at five quarters.
fn is_cut(pic: &Pic, corner: (f64, f64), degrees: f64, depth: f64) -> bool {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = |far: f64| (1.0 + corner.0 + cos * far, 1.0 + corner.1 + sin * far);
    let (outside, inside) = (at(depth * 0.75), at(depth * 1.25));
    pic.is_white(outside.0, outside.1) && pic.is_red(inside.0, inside.1)
}

/// Two horns of a box whose right side is a hollow half ellipse and whose left side bulges as much.
fn external_data() -> ShapeBuilder {
    let rows = vec![to(2.0, 1.5), arc((2.0, 0.0), (1.8, 0.75), 0.2 / 0.75), to(0.2, 0.0), arc((0.2, 1.5), (0.0, 0.75), 0.2 / 0.75)];
    figure((0.2, 1.5), rows)
}

/// A cylinder: its sides run on into the ellipses of its foot and its lid.
fn database() -> ShapeBuilder {
    let rows = vec![to(0.0, 0.2), arc((2.0, 0.2), (1.0, 0.0), 5.0), to(2.0, 1.3), arc((0.0, 1.3), (1.0, 1.5), 5.0)];
    figure((0.0, 1.3), rows)
}

#[test]
fn the_corners_of_a_document_beside_its_wave_are_round() {
    let pic = fine(document());
    // Each arc of the wave has a radius of 0.7604. The circle in the right corner lies within its arc and touches the side: its middle is 0.6404 from the middle of the arc and 0.12 from the side. The
    // one in the left corner lies outside its arc.
    assert!(is_cut(&pic, (2.0, 0.1875), 154.4, 0.013), "the lower right corner");
    assert!(is_cut(&pic, (0.0, 0.1875), 61.5, 0.1317), "the lower left corner");
    assert!(is_round(&pic, (0.0, 1.5), (1.0, -1.0)) && is_round(&pic, (2.0, 1.5), (-1.0, -1.0)), "the corners at the top");
    // The wave itself is where it was.
    assert!(pic.is_red(2.5, 1.01) && pic.is_white(2.5, 0.99) && pic.is_red(1.5, 1.38) && pic.is_white(1.5, 1.365));
}

#[test]
fn the_horns_of_external_data_are_round_and_the_other_side_runs_on() {
    let (round, sharp) = (fine(external_data()), fine(external_data().cell("Rounding", "0")));
    // Both horns end at x = 3 on the page; with a round of 0.12 inch they end well before it.
    let reach = |pic: &Pic| [2.497, 1.003].map(|y| (0..200).filter(|i| pic.is_red(2.8 + f64::from(*i) / 1000.0, y)).count());
    assert!(reach(&sharp).iter().zip(reach(&round)).all(|(sharp, round)| *sharp > round + 100), "{:?} and {:?}", reach(&sharp), reach(&round));
    let same = |x: f64, y: f64| round.at(x, y) == sharp.at(x, y);
    assert!((0..=30).all(|i| same(1.01 + f64::from(i) * 0.02, 2.49) && same(1.01 + f64::from(i) * 0.02, 1.01)), "the side that bulges has no corner");
}

#[test]
fn a_database_has_no_corner_to_round() {
    let (round, sharp) = (draw(&one_page(vec![database()])), draw(&one_page(vec![database().cell("Rounding", "0")])));
    assert!(round.r.rgba_premul == sharp.r.rgba_premul);
    assert!(round.is_red(2.0, 1.75));
}

#[test]
fn the_line_of_a_document_follows_its_round_corners() {
    let lined = document().cell("LinePattern", "1").cell("LineWeight", "0.02").cell("LineColor", "#000000").cell("FillPattern", "0");
    let pic = fine(lined);
    // The line passes the round of the lower left corner, and leaves the corner itself.
    let (sin, cos) = 61.5_f64.to_radians().sin_cos();
    let dark = |far: f64| pic.is_dark(1.0 + cos * far, 1.1875 + sin * far);
    assert!((12..15).any(|i| dark(f64::from(i) / 100.0)) && !(1..11).any(|i| dark(f64::from(i) / 100.0)));
}
