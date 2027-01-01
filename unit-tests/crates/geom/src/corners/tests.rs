use kurbo::{ParamCurveNearest as _, Shape as _};

use super::*;

/// A closed outline 4 wide and 2 high whose right side is half a circle that both long sides run on into: only the two corners at the left turn.
const TONGUE: &str = "M0,0 L3,0 C 3.5523,0 4,0.4477 4,1 C4,1.5523 3.5523,2 3,2 L0,2 Z";

fn path(text: &str) -> BezPath {
    BezPath::from_svg(text).expect("the test's own path")
}

/// The distance from `at` to the outline.
fn off(outline: &BezPath, at: (f64, f64)) -> f64 {
    let at = Point::new(at.0, at.1);
    outline.segments().map(|segment| segment.nearest(at, 1.0e-12).distance_sq.sqrt()).fold(f64::INFINITY, f64::min)
}

/// The curves of the path, in order.
fn curves(outline: &BezPath) -> Vec<PathEl> {
    outline.elements().iter().copied().filter(|el| matches!(el, PathEl::CurveTo(..) | PathEl::QuadTo(..))).collect()
}

#[test]
fn a_corner_between_two_lines_is_rounded_in_an_outline_that_holds_a_curve() {
    let rounded = round(&path(TONGUE), 0.5);
    // Both corners at the left are cut half an inch along each side, and the arc between touches both sides.
    for (corner, along, up) in [((0.0, 0.0), (0.5, 0.0), (0.0, 0.5)), ((0.0, 2.0), (0.5, 2.0), (0.0, 1.5))] {
        assert!(off(&rounded, corner) > 0.2, "{corner:?} is cut away");
        assert!(off(&rounded, along) < 1.0e-9 && off(&rounded, up) < 1.0e-9, "{corner:?}");
    }
    // Four quarter circles: the two corners and the half circle, whose own pieces are kept as they were.
    let (drawn, own) = (curves(&rounded), curves(&path(TONGUE)));
    assert_eq!(drawn.len(), 4);
    assert!(own.iter().all(|piece| drawn.contains(piece)), "{drawn:?}");
}

#[test]
fn such_a_corner_is_the_corner_of_an_outline_of_lines_alone() {
    let straight = curves(&round(&path("M0,0 L3,0 L3,2 L0,2 Z"), 0.5));
    let mixed = curves(&round(&path(TONGUE), 0.5));
    // The corners at the lower left and the upper left are the first and the last of both.
    assert_eq!((straight.first(), straight.last()), (mixed.first(), mixed.last()));
}

#[test]
fn the_ends_of_an_open_path_with_a_curve_stay() {
    // Right, up round a bend that turns by degrees, and left.
    let rounded = round(&path("M0,0 L2,0 L2,2 C2,2.5 1.5,3 1,3 L0,3"), 0.25);
    let ends = (rounded.elements().first().copied(), rounded.elements().last().copied());
    assert_eq!(ends, (Some(PathEl::MoveTo(Point::ZERO)), Some(PathEl::LineTo(Point::new(0.0, 3.0)))));
    assert_eq!(curves(&rounded).len(), 2, "the corner at (2, 0) and the bend");
    assert!(off(&rounded, (2.0, 0.0)) > 0.1 && off(&rounded, (1.75, 0.0)) < 1.0e-9 && off(&rounded, (2.0, 0.25)) < 1.0e-9);
}

#[test]
fn a_path_that_ends_where_it_began_has_a_corner_there() {
    // The tongue again, begun at its lower left corner and brought back by a line, not by a close.
    let back = round(&path("M0,0 L3,0 C 3.5523,0 4,0.4477 4,1 C4,1.5523 3.5523,2 3,2 L0,2 L0,0"), 0.5);
    let closed = round(&path(TONGUE), 0.5);
    assert_eq!(back.elements(), closed.elements());
    // A line back that is shorter than what an outline is closed by is no side of it.
    let nearly = round(&path("M0,0 L3,0 C 3.5523,0 4,0.4477 4,1 C4,1.5523 3.5523,2 3,2 L0,2 L0,0.000001 Z"), 0.5);
    assert!(off(&nearly, (0.0, 0.0)) > 0.2, "{nearly:?}");
}

#[test]
fn a_point_said_twice_beside_a_curve_is_no_side() {
    let twice = round(&path("M0,0 L3,0 L3,0 C 3.5523,0 4,0.4477 4,1 C4,1.5523 3.5523,2 3,2 L0,2 L0,2 Z"), 0.5);
    assert_eq!(twice.elements(), round(&path(TONGUE), 0.5).elements());
}

#[test]
fn a_radius_past_half_of_a_side_is_cut_down_beside_a_curve_as_in_a_rectangle() {
    // The left side is 2 long: both its corners take one inch of it, and meet in its middle.
    let rounded = round(&path(TONGUE), 100.0);
    assert!(off(&rounded, (0.0, 1.0)) < 1.0e-9 && off(&rounded, (1.0, 0.0)) < 1.0e-9 && off(&rounded, (1.0, 2.0)) < 1.0e-9);
    assert!((rounded.area() - (2.0 * 2.0 + std::f64::consts::PI)).abs() < 1.0e-2, "a rectangle between two half circles: {}", rounded.area());
}

#[test]
fn an_outline_with_no_corner_is_drawn_as_it_was_built() {
    let circle = kurbo::Circle::new((1.0, 1.0), 1.0).to_path(1.0e-3);
    let wave = path("M0,0 C 0.5,0.5 0.5,0.5 1,0 C 1.5,-0.5 1.5,-0.5 2,0 L3,1");
    let quadratic = path("M0,0 Q1,1 2,0");
    for outline in [circle, wave, quadratic] {
        assert_eq!(round(&outline, 0.2).elements(), outline.elements());
    }
}

#[test]
fn each_subpath_is_rounded_by_itself() {
    let both = round(&path(&format!("{TONGUE} M5,0 L7,0 L7,2 L5,2 Z")), 0.5);
    let mut alone = round(&path(TONGUE), 0.5);
    alone.extend(round(&path("M5,0 L7,0 L7,2 L5,2 Z"), 0.5));
    assert_eq!(both.elements(), alone.elements());
}

#[test]
fn an_outline_with_a_point_that_is_no_number_is_left_as_it_is() {
    let mut odd = path("M0,0 L2,0 L2,2");
    odd.curve_to((f64::NAN, 0.0), (1.0, f64::INFINITY), (0.0, 2.0));
    odd.close_path();
    let rounded = round(&odd, 0.2);
    assert_eq!(rounded.elements().len(), odd.elements().len());
    assert_eq!(rounded.elements().get(1), Some(&PathEl::LineTo(Point::new(2.0, 0.0))));
}
