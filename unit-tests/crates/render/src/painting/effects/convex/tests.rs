use std::f64::consts::PI;

use kurbo::{Affine, Cap, Circle, Join, Rect};

use super::*;

fn ring(corners: &[(f64, f64)]) -> BezPath {
    let mut path = BezPath::new();
    for (i, corner) in corners.iter().enumerate() {
        if i == 0 {
            path.move_to(*corner);
        } else {
            path.line_to(*corner);
        }
    }
    path.close_path();
    path
}

/// A closed drawing comes back to its first point before it closes.
fn square() -> BezPath {
    ring(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)])
}

fn pen(width: f64) -> Stroke {
    Stroke::new(width).with_caps(Cap::Butt).with_join(Join::Miter).with_miter_limit(3.0)
}

#[test]
fn a_square_with_a_line_round_it_is_one_larger_square_whichever_way_it_runs() {
    for turned in [Affine::IDENTITY, Affine::FLIP_Y, Affine::rotate(0.7)] {
        let path = turned * square();
        let grown = with_its_line(&path, &path, &pen(0.2), 1.0e-3).expect("a convex ring");
        assert!((grown.area().abs() - 1.44).abs() < 1.0e-9, "{}", grown.area());
        assert_eq!(grown.elements().iter().filter(|el| matches!(el, PathEl::MoveTo(_))).count(), 1, "one ring");
    }
    let grown = with_its_line(&square(), &square(), &pen(0.2), 1.0e-3).expect("a convex ring").bounding_box();
    let (x, y) = (Rect::new(-0.1, -0.1, 1.1, 1.1), grown);
    assert!([(x.x0, y.x0), (x.y0, y.y0), (x.x1, y.x1), (x.y1, y.y1)].iter().all(|(a, b)| (a - b).abs() < 1.0e-9), "{grown:?}");
}

#[test]
fn a_circle_with_a_line_round_it_is_a_larger_circle_however_wide_the_line() {
    let circle = Circle::new((2.0, 1.0), 0.5).to_path(1.0e-6);
    for width in [0.01, 0.2, 1.5] {
        let grown = with_its_line(&circle, &circle, &Stroke::new(width), 1.0e-5).expect("a convex ring");
        let radius = 0.5 + width / 2.0;
        assert!((grown.area().abs() - PI * radius * radius).abs() < 1.0e-3, "{width}: {}", grown.area());
    }
}

#[test]
fn a_ring_that_turns_both_ways_or_twice_round_an_open_one_and_two_rings_are_not_convex() {
    let ell = ring(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)]);
    let star = ring(&[(0.0, 1.0), (0.588, -0.809), (-0.951, 0.309), (0.951, 0.309), (-0.588, -0.809)]);
    let mut open = square();
    open.pop();
    let mut two = square();
    two.extend(Affine::translate((3.0, 0.0)) * square());
    for (what, path) in [("an L", ell), ("a star", star), ("an open ring", open), ("two rings", two), ("nothing", BezPath::new())] {
        assert!(!is_convex(&path), "{what}");
        assert!(with_its_line(&path, &path, &pen(0.1), 1.0e-3).is_none(), "{what}");
    }
    let lost = ring(&[(0.0, 0.0), (1.0, 0.0), (f64::NAN, 1.0), (0.0, 1.0)]);
    assert!(!is_convex(&lost), "a corner that is no number");
}

#[test]
fn a_dashed_line_and_a_line_that_is_not_the_fills_outline_are_not_taken() {
    let dashed = pen(0.1).with_dashes(0.0, [0.2, 0.1]);
    assert!(with_its_line(&square(), &square(), &dashed, 1.0e-3).is_none());
    let other = ring(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]);
    assert!(with_its_line(&square(), &other, &pen(0.1), 1.0e-3).is_none());
    assert!(
        with_its_line(&square(), &square(), &pen(0.0), 1.0e-3).is_none() && with_its_line(&square(), &square(), &pen(f64::NAN), 1.0e-3).is_none()
    );
}
