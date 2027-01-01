use kurbo::{Rect, Shape as _};

use super::super::bevel::Light;
use super::*;

/// A wall that is the square of 1 inch with its lower left corner at `(x, y)`.
fn wall(x: f64, y: f64) -> Face {
    Face { path: Rect::new(x, y, x + 1.0, y + 1.0).to_path(0.1), role: Role::Wall(Light { share: 1.0, gloss: 0.0 }) }
}

#[test]
fn a_face_is_carried_past_the_edge_that_one_painted_later_shares_and_no_other() {
    // Two squares side by side: the edge at x = 1 is both's, and ends on the outline, so it stops short of it.
    let edges = shared_with_later(&[wall(0.0, 0.0), wall(1.0, 0.0)], |_| true, 0.01);
    assert_eq!(edges.len(), 2);
    let first: Vec<PathSeg> = edges[0].segments().collect();
    assert_eq!(first.len(), 1);
    let (low, high) = (first[0].start().y.min(first[0].end().y), first[0].start().y.max(first[0].end().y));
    assert!((first[0].start().x - 1.0).abs() < 1.0e-9 && (low - 0.01).abs() < 1.0e-9 && (high - 0.99).abs() < 1.0e-9, "{first:?}");
    assert!(edges[1].is_empty(), "the one painted last is carried nowhere");
}

#[test]
fn an_edge_inside_the_solid_is_carried_whole() {
    // Nine squares: the middle one's edges touch no corner of the outline.
    let faces: Vec<Face> = (0..9).map(|n| wall(f64::from(n % 3), f64::from(n / 3))).collect();
    let edges = shared_with_later(&faces, |_| true, 0.01);
    let middle: Vec<PathSeg> = edges[4].segments().collect();
    assert_eq!(middle.len(), 2, "those of the two painted after it");
    assert!(middle.iter().all(|edge| (edge.start().distance(edge.end()) - 1.0).abs() < 1.0e-9), "{middle:?}");
}

#[test]
fn faces_that_share_nothing_or_edges_too_short_give_nothing() {
    assert!(shared_with_later(&[wall(0.0, 0.0), wall(5.0, 0.0)], |_| true, 0.01).iter().all(BezPath::is_empty));
    assert!(shared_with_later(&[wall(0.0, 0.0), wall(1.0, 0.0)], |_| true, 0.6).iter().all(BezPath::is_empty));
    assert!(shared_with_later(&[], |_| true, 0.01).is_empty());
}

#[test]
fn no_face_is_carried_under_one_that_lets_it_show() {
    let front = Face { role: Role::Cap(None), ..wall(1.0, 0.0) };
    let faces = [wall(0.0, 0.0), front, wall(0.0, 1.0)];
    let edges = shared_with_later(&faces, |role| !matches!(role, Role::Cap(_)), 0.01);
    let first: Vec<PathSeg> = edges[0].segments().collect();
    assert_eq!(first.len(), 1, "the edge of the wall above alone: {first:?}");
    assert!((first[0].start().y - 1.0).abs() < 1.0e-9 && (first[0].end().y - 1.0).abs() < 1.0e-9, "{first:?}");
    assert!(edges[1].is_empty() && edges[2].is_empty());
}
