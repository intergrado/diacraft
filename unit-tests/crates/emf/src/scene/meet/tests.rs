use super::*;
use kurbo::BezPath;

use crate::scene::tests::square;

fn met(a: &BezPath, rule: FillRule, b: &BezPath) -> bool {
    let both = meets(a, rule, b, FillRule::NonZero, &mut Budget::default());
    assert_eq!(meets(b, FillRule::NonZero, a, rule, &mut Budget::default()), both, "either way round");
    both
}

/// A strip from `x` to `x + 10` at the top, slanting 100 to the right on its way down.
fn strip(x: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((x, 0.0));
    p.line_to((x + 10.0, 0.0));
    p.line_to((x + 110.0, 100.0));
    p.line_to((x + 100.0, 100.0));
    p.close_path();
    p
}

#[test]
fn edges_that_cross_or_touch_and_a_figure_inside_are_met() {
    let s = square(0.0, 0.0, 100.0, 100.0);
    assert!(met(&s, FillRule::NonZero, &square(90.0, 40.0, 110.0, 60.0)), "sides cross");
    assert!(met(&s, FillRule::NonZero, &square(40.0, 40.0, 60.0, 60.0)), "one lies inside the other");
    assert!(met(&s, FillRule::NonZero, &square(100.0, 0.0, 130.0, 100.0)), "a shared side: the boolean says");
    assert!(met(&s, FillRule::NonZero, &s), "the same figure twice");
    assert!(!met(&s, FillRule::NonZero, &square(110.0, 40.0, 130.0, 60.0)), "apart");
}

#[test]
fn a_figure_in_a_hole_is_not_met_by_either_rule() {
    let mut ring = square(0.0, 0.0, 100.0, 100.0);
    ring.extend(square(20.0, 20.0, 80.0, 80.0));
    let small = square(40.0, 40.0, 60.0, 60.0);
    assert!(!met(&ring, FillRule::EvenOdd, &small), "two ways round in the hole by odd crossings");
    assert!(met(&ring, FillRule::NonZero, &small), "both figures wind the same way, so the non-zero rule fills the middle");
}

#[test]
fn slanted_shapes_whose_boxes_overlap_are_not_met_and_crossing_ones_are() {
    assert!(!met(&strip(0.0), FillRule::NonZero, &strip(30.0)), "side by side");
    assert!(!met(&strip(0.0), FillRule::NonZero, &square(70.0, 10.0, 80.0, 20.0)), "a square beside the diagonal, inside its box");
    assert!(met(&strip(0.0), FillRule::NonZero, &square(45.0, 45.0, 55.0, 55.0)), "on the diagonal");
    assert!(met(&strip(0.0), FillRule::NonZero, &strip(5.0)), "one over the other");
}

#[test]
fn a_curve_counts_by_its_control_points_and_an_open_figure_counts_as_met() {
    let mut bow = BezPath::new();
    bow.move_to((0.0, 0.0));
    bow.curve_to((0.0, 100.0), (100.0, 100.0), (100.0, 0.0));
    bow.close_path();
    assert!(met(&bow, FillRule::NonZero, &square(40.0, 80.0, 60.0, 90.0)), "under the control points, though above the curve");
    assert!(!met(&bow, FillRule::NonZero, &square(40.0, 150.0, 60.0, 160.0)));
    let mut open = BezPath::new();
    open.move_to((0.0, 0.0));
    open.line_to((10.0, 0.0));
    open.line_to((10.0, 10.0));
    assert!(met(&open, FillRule::NonZero, &square(500.0, 500.0, 600.0, 600.0)), "a figure left open");
}

/// [`strip`] with each slanted side in `parts` pieces.
fn finely_cut_strip(x: f64, parts: u32) -> BezPath {
    let at = |from: f64, part: u32| {
        let t = f64::from(part) / f64::from(parts);
        (from + 100.0 * t, 100.0 * t)
    };
    let mut p = BezPath::new();
    p.move_to((x, 0.0));
    p.line_to((x + 10.0, 0.0));
    for part in 1..=parts {
        p.line_to(at(x + 10.0, part));
    }
    for part in (0..=parts).rev() {
        p.line_to(at(x, part));
    }
    p.close_path();
    p
}

#[test]
fn past_the_most_pairs_of_edges_the_boolean_says() {
    let strips =
        |parts| meets(&finely_cut_strip(0.0, parts), FillRule::NonZero, &finely_cut_strip(30.0, parts), FillRule::NonZero, &mut Budget::default());
    assert!(!strips(10), "side by side");
    assert!(strips(100), "too many pairs to look at");
}

#[test]
fn each_edge_pair_and_step_is_a_look_and_a_path_past_the_cut_s_elements_is_not_looked_at() {
    let looks = |a: &BezPath, b: &BezPath| {
        let mut budget = Budget::default();
        let met = meets(a, FillRule::NonZero, b, FillRule::NonZero, &mut budget);
        (met, budget.visits)
    };
    let (a, b) = (square(0.0, 0.0, 10.0, 10.0), square(20.0, 20.0, 30.0, 30.0));
    assert_eq!(looks(&a, &b), (false, 10), "five elements each, and boxes apart");
    assert_eq!(looks(&strip(0.0), &strip(30.0)), (false, 10 + 9 + 8), "three edges of each near the other, and one start placed in four edges");
    let mut long = square(0.0, 0.0, 10.0, 10.0);
    for _ in 0..MAX_CUT_ELEMENTS {
        long.line_to((0.0, 0.0));
    }
    assert_eq!(looks(&long, &b), (true, 0));
}
