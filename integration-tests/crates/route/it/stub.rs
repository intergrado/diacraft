//! The stub has a length of its own and a search at no room is made again at a smaller clearance: the four clearances (full, half, a quarter and none), and a stub that keeps its
//! setting where the clearance is larger.

use diacraft_route::{Clearance, Dir, Obstacle, Outcome, Request, Settings};

use crate::support::{end, go, obstacle, p, points, request, settings};

/// Settings with a clearance of `clearance` and a stub of `stub`, in both directions.
fn with_stub(clearance: f64, stub: f64) -> Settings {
    Settings { stub: (stub, stub), ..settings(clearance) }
}

/// A and B stand one above the other, both with their point on the right side at x 0, 2 apart. Their way out is to the right.
fn two_facing_the_same_way() -> (Vec<Obstacle>, Request) {
    let boxes = vec![obstacle(1, -2.0, -0.5, 0.0, 0.5), obstacle(2, -2.0, 1.5, 0.0, 2.5)];
    let req = request(end(0.0, 0.0, Dir::Right, Some(1)), end(0.0, 2.0, Dir::Right, Some(2)));
    (boxes, req)
}

/// A at x -2 to 0 and B at x 6 to 8, each a unit tall, and C between them at x 1 to 5, whose lower edge lies 0.12 below the level of the ends: the room beside each end's shape is 1 wide.
fn a_shape_beside_each_end() -> (Vec<Obstacle>, Request) {
    let boxes = vec![obstacle(1, -2.0, -0.5, 0.0, 0.5), obstacle(2, 6.0, -0.5, 8.0, 0.5), obstacle(3, 1.0, -0.12, 5.0, 1.0)];
    let req = request(end(0.0, 0.0, Dir::Right, Some(1)), end(6.0, 0.0, Dir::Left, Some(2)));
    (boxes, req)
}

#[test]
fn the_stub_is_the_stub_setting_and_not_the_clearance() {
    // A clearance of 1 and a stub of 0.25: the route out of each end and back is a U whose upright leg is 0.25 from the ends. Catches: a stub that is as long as the clearance.
    let (boxes, req) = two_facing_the_same_way();
    let got = go(boxes, &req, &with_stub(1.0, 0.25));
    assert!(matches!(got, Outcome::Routed { clearance: Clearance::Full, .. }), "{got:?}");
    let way = points(&got);
    assert_eq!(way, vec![p(0.0, 0.0), p(0.25, 0.0), p(0.25, 2.0), p(0.0, 2.0)], "{way:?}");
}

#[test]
fn a_search_with_no_room_at_half_is_made_again_at_a_quarter() {
    // A clearance of 1.6 grown round C leaves no room beside A at the full clearance, and at half of it (0.8) 0.2, less than that half; a quarter of it (0.4) leaves 0.6. Catches: a room
    // passed at half with a stub of 0.2, a ladder that goes from half to none, which would run along C's edge, and one that gives up with no way.
    let (boxes, req) = a_shape_beside_each_end();
    let got = go(boxes, &req, &with_stub(1.6, 0.5));
    assert!(matches!(got, Outcome::Routed { clearance: Clearance::Quarter, .. }), "{got:?}");
    let way = points(&got);
    assert_eq!(way.len(), 6, "{way:?}");
    assert!((way[2].y + 0.52).abs() < 1e-9 && (way[3].y + 0.52).abs() < 1e-9, "the level leg a quarter of 1.6 below C: {way:?}");
    assert!(way[1].x > 0.0 && way[1].x < 1.0 && way[4].x > 5.0 && way[4].x < 6.0, "the upright legs stand in the rooms beside A and B: {way:?}");
}

#[test]
fn a_search_with_no_room_at_a_quarter_is_made_at_none() {
    // A clearance of 8 leaves 2 at a quarter, and the room is 1. Catches: no way where the box's own edge is a way.
    let (boxes, req) = a_shape_beside_each_end();
    let got = go(boxes, &req, &with_stub(8.0, 0.5));
    assert!(matches!(got, Outcome::Routed { clearance: Clearance::None, .. }), "{got:?}");
    let way = points(&got);
    assert_eq!(way.len(), 6, "{way:?}");
    assert!((way[2].y + 0.12).abs() < 1e-9, "the level leg along C's lower edge: {way:?}");
}

#[test]
fn a_clearance_of_no_length_is_searched_once() {
    // Neither a clearance nor a stub: one search at none (the three that follow it would find the same). Catches: a ladder that goes on past a clearance that has nothing to halve.
    let (boxes, req) = a_shape_beside_each_end();
    let got = go(boxes, &req, &with_stub(0.0, 0.0));
    assert!(matches!(got, Outcome::Routed { clearance: Clearance::Full, .. }), "{got:?}");
}
