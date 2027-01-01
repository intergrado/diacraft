use kurbo::Arc;

use super::*;

/// The curves of one section of `stroke`, filled where `ring` says so, in inches as they are.
fn curves_of(stroke: BezPath, ring: Option<BezPath>) -> Curve {
    Curve::on_page(&SectionPath { stroke, ring, paths: 0..1, painted: true }, |p| p).unwrap()
}

/// A half circle of radius 1 about (0, 0), from (1, 0) over (0, 1) to (-1, 0), as one run.
fn half_circle() -> BezPath {
    let arc = Arc::new((0.0, 0.0), (1.0, 1.0), 0.0, std::f64::consts::PI, 0.0);
    let mut path = BezPath::new();
    path.move_to((1.0, 0.0));
    arc.path_elements(1.0e-9).skip(1).for_each(|element| path.push(element));
    path
}

/// A run is measured along its own segments: at a hundred-thousandth of an inch the curve is taken and four times that off it is not, and the straight piece to where it began is no part of it unless
/// the run is taken to be closed.
#[test]
fn a_run_is_near_along_its_curve_and_closed_along_its_chord_too() {
    let curves = curves_of(half_circle(), None);
    let top = Point::new(0.0, 1.0);
    assert!(curves.near((top.x, top.y), 1.0e-5, false));
    assert!(!curves.near((top.x, top.y + 4.0e-5), 1.0e-5, false));
    assert!(!curves.near((0.0, 0.0), 1.0e-5, false), "the chord");
    assert!(curves.near((0.0, 0.0), 1.0e-5, true), "the chord, closed");
    assert!(!curves.near((f64::NAN, 0.0), 1.0, false) && !curves.near((0.0, 1.0), f64::INFINITY, false));
}

/// A section that is not filled has no inside. A filled one is met inside its run closed by the straight piece, and a drop goes by that whatever the fill says.
#[test]
fn a_filled_run_is_met_inside_as_the_page_closes_it() {
    let inside = (0.0, 0.5);
    let open = curves_of(half_circle(), None);
    assert!(!open.inside(inside) && !open.takes(inside, 1.0e-5) && open.encloses(inside));
    let filled = curves_of(half_circle(), Some(half_circle()));
    assert!(filled.inside(inside) && filled.takes(inside, 1.0e-5));
    for beyond in [(0.0, -0.1), (0.0, 1.1), (0.9, 0.9), (2.0, 0.0)] {
        assert!(!filled.inside(beyond), "{beyond:?}");
    }
    let (lo, hi) = filled.bounds();
    assert!((lo.0 + 1.0).abs() < 1.0e-6 && lo.1.abs() < 1.0e-6 && (hi.0 - 1.0).abs() < 1.0e-6 && (hi.1 - 1.0).abs() < 1.0e-6, "{lo:?} {hi:?}");
}

/// A shape of one dimension is met inside only the runs that come back to where they began, and a picture whole, whatever its fill says.
#[test]
fn a_body_is_closed_and_a_picture_is_whole() {
    let mut body = curves_of(half_circle(), Some(half_circle()));
    body.only_bodies();
    assert!(!body.inside((0.0, 0.5)), "an open run is no body");
    let mut closed = half_circle();
    closed.line_to((1.0, 0.0));
    let mut body = curves_of(closed.clone(), Some(closed));
    body.only_bodies();
    assert!(body.inside((0.0, 0.5)));
    let mut picture = curves_of(half_circle(), None);
    picture.fill_whole();
    assert!(picture.inside((0.0, 0.5)));
    picture.unfill();
    assert!(!picture.inside((0.0, 0.5)));
}

/// The crossings of the straight piece back to the start are counted by the rule of the path's own: a place level with an end is counted once.
#[test]
fn the_closing_piece_crosses_a_ray_by_the_rule_of_the_path() {
    let line = Line::new((0.0, 0.0), (0.0, 1.0));
    assert!(crosses(line, Point::new(1.0, 0.0)) && crosses(line, Point::new(0.0, 0.5)));
    assert!(!crosses(line, Point::new(1.0, 1.0)), "the upper end is not on it");
    assert!(!crosses(line, Point::new(-1.0, 0.5)), "the ray goes to the left");
    assert!(!crosses(Line::new((0.0, 1.0), (1.0, 1.0)), Point::new(2.0, 1.0)), "a level piece");
}

/// A place level with a corner, with a flat side or with the join of two arcs is inside only between the sides of the shape, whether the ring is closed or ends open: each crossing of the ray is
/// counted for one of its two ends.
#[test]
fn a_place_level_with_a_corner_a_flat_side_or_a_join_is_inside_only_between_the_sides() {
    // Flat at the left, the top and the bottom, and two arcs that join at (2, 0) on the right.
    let mut open = BezPath::new();
    open.move_to((-1.0, -1.0));
    open.line_to((-1.0, 1.0));
    open.line_to((1.0, 1.0));
    open.curve_to((1.55, 1.0), (2.0, 0.55), (2.0, 0.0));
    open.curve_to((2.0, -0.55), (1.55, -1.0), (1.0, -1.0));
    let mut shut = open.clone();
    shut.close_path();
    let mut pictured = curves_of(open.clone(), None);
    pictured.fill_whole();
    for filled in [curves_of(shut.clone(), Some(shut)), curves_of(open.clone(), Some(open)), pictured] {
        for y in [-1.0, 0.0, 1.0] {
            for x in [-3.0, -1.5, 2.5, 3.0] {
                assert!(!filled.inside((x, y)), "({x}, {y}) is beside the shape");
            }
        }
        for inside in [(0.0, 0.0), (1.5, 0.0), (-0.5, 0.999), (0.0, -0.999)] {
            assert!(filled.inside(inside), "{inside:?}");
        }
    }
}

/// Every run of a section is a path of its own: the gap that a move leaves is not met.
#[test]
fn a_move_leaves_a_gap_between_runs() {
    let mut stroke = half_circle();
    stroke.move_to((3.0, 0.0));
    stroke.line_to((4.0, 0.0));
    let curves = curves_of(stroke, None);
    assert!(curves.near((3.5, 0.0), 1.0e-5, false));
    assert!(!curves.near((2.0, 0.0), 1.0e-5, false), "between the runs");
}
