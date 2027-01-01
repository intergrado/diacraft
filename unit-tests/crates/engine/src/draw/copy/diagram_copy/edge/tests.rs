use diacraft_geom::{Nurbs, NurbsPoint};

use super::*;

/// The constructor points of many `NURBSTo` rows together are held to the points one connector gives.
#[test]
fn control_points_are_held_to_one_connectors_points() {
    let nurbs = Nurbs {
        last_knot: 1.0,
        degree: 3.0,
        x_is_share: false,
        y_is_share: false,
        points: vec![NurbsPoint { x: 1.0, y: 1.0, knot: 0.0, weight: 1.0 }; MAX_POINTS],
    };
    let row = GeomRow::NurbsTo { x: 2.0, y: 2.0, second_last_knot: 0.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0, nurbs: Some(nurbs) };
    let rows = vec![GeomRow::MoveTo { x: 0.0, y: 0.0 }, row.clone(), row.clone(), row];
    let (out, left_out) = control_points(&rows, Size::new(1.0, 1.0));
    assert!(out.len() <= MAX_POINTS, "{} points", out.len());
    assert!(left_out, "the points past the cap are said");
    assert_eq!(out.first(), Some(&(0.0, 0.0)));
}

#[test]
fn the_label_is_taken_to_the_nearest_point_with_its_side() {
    let path = [(100.0, 25.0), (200.0, 25.0), (200.0, 225.0), (300.0, 225.0)];
    // Half way along, 10 px to the left of travel (down), which is to the right on the page.
    let (f, d, _) = nearest(&path, (210.0, 125.0)).unwrap();
    assert!((f - 0.5).abs() < 1e-12 && (d - 10.0).abs() < 1e-12, "{f} {d}");
    // Along +x, above the path is to the left.
    let (f, d, _) = nearest(&[(0.0, 0.0), (200.0, 0.0)], (50.0, -10.0)).unwrap();
    assert!((f - 0.25).abs() < 1e-12 && (d - 10.0).abs() < 1e-12, "{f} {d}");
    // A point past the end holds the fraction within 0 to 1.
    assert_eq!(nearest(&path, (900.0, 225.0)).unwrap().0, 1.0);
    assert_eq!(nearest(&[], (0.0, 0.0)), None);
    let (f, d, offset) = nearest(&[(5.0, 5.0), (5.0, 5.0)], (8.0, 9.0)).unwrap();
    assert_eq!((f, d, offset), (0.5, 0.0, (3.0, 4.0)));
}

#[test]
fn a_label_that_stands_off_an_end_or_a_corner_has_no_side_and_the_whole_way_as_its_offset() {
    let path = [(100.0, 25.0), (200.0, 25.0), (200.0, 225.0), (300.0, 225.0)];
    // Past the end, and before the begin.
    assert_eq!(nearest(&path, (330.0, 215.0)).unwrap(), (1.0, 0.0, (30.0, -10.0)));
    assert_eq!(nearest(&path, (70.0, 25.0)).unwrap(), (0.0, 0.0, (-30.0, 0.0)));
    // Outside a corner: both legs are as near, and neither has the side.
    assert_eq!(nearest(&path, (210.0, 15.0)).unwrap(), (0.25, 0.0, (10.0, -10.0)));
    // Square to the leg that ends at a corner, and not to the one that begins there, which a reader may take.
    assert_eq!(nearest(&path, (200.0, 15.0)).unwrap(), (0.25, 0.0, (0.0, -10.0)));
}

#[test]
fn a_label_square_to_its_leg_keeps_its_side_and_no_offset() {
    let path = [(100.0, 25.0), (200.0, 25.0), (200.0, 225.0), (300.0, 225.0)];
    // Inside a leg, at the path's end and at its begin: left of the way of travel is up for a leg to the right.
    assert_eq!(nearest(&path, (150.0, 5.0)).unwrap(), (0.125, 20.0, (0.0, 0.0)));
    assert_eq!(nearest(&path, (300.0, 205.0)).unwrap(), (1.0, 20.0, (0.0, 0.0)));
    assert_eq!(nearest(&path, (100.0, 45.0)).unwrap(), (0.0, -20.0, (0.0, 0.0)));
    // A point of a line that goes on straight is no corner; one where it turns back has a side on each leg and takes neither.
    let straight = [(0.0, 0.0), (100.0, 0.0), (200.0, 0.0)];
    assert_eq!(nearest(&straight, (100.0, -10.0)).unwrap(), (0.5, 10.0, (0.0, 0.0)));
    let back = [(0.0, 0.0), (100.0, 0.0), (50.0, 0.0)];
    assert_eq!(nearest(&back, (100.0, -10.0)).unwrap().1, 0.0);
}

#[test]
fn has_bends_tells_a_leg_from_a_route_that_turns() {
    assert!(!has_bends(&[]) && !has_bends(&[(0.0, 0.0)]) && !has_bends(&[(0.0, 0.0), (10.0, 0.0)]));
    // Repeats and points on the line are no bend.
    assert!(!has_bends(&[(0.0, 0.0), (0.0, 0.0), (5.0, 0.0), (10.0, 0.0), (10.004, 0.0)]));
    // An L, an L with a repeat at its corner, and a route that goes back on itself are bends.
    assert!(has_bends(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]));
    assert!(has_bends(&[(0.0, 0.0), (10.0, 0.0), (10.0, 0.0), (10.0, 10.0)]));
    assert!(has_bends(&[(0.0, 0.0), (10.0, 0.0), (4.0, 0.0)]));
    // A kink of more than 1/100 px is one.
    assert!(has_bends(&[(0.0, 0.0), (10.0, 0.0), (20.0, 0.5)]));
    // A point within 1/100 px of the one before it is a repeat.
    assert!(!has_bends(&[(0.0, 0.0), (10.0, 0.0), (10.009, 0.0), (20.0, 0.0)]));
}

#[test]
fn a_mark_size_reads_back_as_its_class() {
    // The default: 6 px on a 1 px line is size 1.
    let plain = PaperScale::default();
    assert!((mark_size(1.0, 0.01, plain) - 6.0).abs() < 1e-9);
    assert!((mark_size(2.0, 0.01, plain) - 8.0).abs() < 1e-9);
    assert!((mark_size(f64::NAN, f64::NAN, plain) - 8.0).abs() < 1e-9);
    assert!((mark_size(2.0, 0.01, PaperScale::of(50.0)) - 400.0).abs() < 1e-9, "as large on paper on a page of 1:50");
}

/// A diamond is 4.5 bases long, so `size + width` is that many of its class's base and the weight.
#[test]
fn a_diamond_size_reads_back_as_its_class() {
    let plain = PaperScale::default();
    assert!((diamond_size(0.0, 0.01, plain) - 12.5).abs() < 1e-9);
    assert!((diamond_size(2.0, 0.01, plain) - 19.25).abs() < 1e-9);
    assert!((diamond_size(f64::NAN, f64::NAN, plain) - 19.25).abs() < 1e-9);
}

#[test]
fn a_waypoint_on_the_one_before_it_is_left_out_and_every_other_point_stays() {
    let route = vec![(0.0, 0.0), (50.0, 0.004), (50.004, 0.0), (50.0, 80.0), (50.0, 80.004)];
    assert_eq!(without_repeats(route), [(0.0, 0.0), (50.0, 0.004), (50.0, 80.0), (50.0, 80.004)]);
    let on_the_ends = vec![(0.0, 0.0), (0.0, 0.0), (10.0, 0.0), (10.0, 0.0)];
    assert_eq!(without_repeats(on_the_ends.clone()), on_the_ends, "a waypoint at an end says which way the route leaves it");
    assert!(without_repeats(Vec::new()).is_empty());
}
