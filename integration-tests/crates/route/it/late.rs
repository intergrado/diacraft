//! Where the legs of a detour turn: just before the shape it goes round and just before the end it comes to, each by the clearance of the search, and at which clearance a
//! room beside an end is passed (item 8). The scenes are pages in inches: A 2 by 1 with its right side at x 3.25, B with its left side to the right of it, both with their middle at
//! y 6.5, and C between them, whose lower edge hangs under that line.

use diacraft_route::{Clearance, Dir, Obstacle, Obstacles, Outcome, Point, Request, Settings, Wire, Wires, Work, route};

use crate::support::{bends, end, go, obstacle, p, points, request, settings};

/// Half of a US page's space between shapes, 0.375 in.
const CLEARANCE: f64 = 0.1875;

/// The page's own stub, and one longer than the clearance.
const STUBS: [f64; 2] = [0.125, 0.5];

/// A box `width` by 1 with its middle at (`x`, `y`).
fn shape(id: u32, x: f64, y: f64, width: f64) -> Obstacle {
    obstacle(id, x - width / 2.0, y - 0.5, x + width / 2.0, y + 0.5)
}

/// A and B, B's middle at `b_x`, with the boxes `between`, and the route asked from A's right side to B's left one.
fn pair(b_x: f64, between: &[Obstacle]) -> (Vec<Obstacle>, Request) {
    let mut boxes = vec![shape(1, 2.25, 6.5, 2.0), shape(2, b_x, 6.5, 2.0)];
    boxes.extend_from_slice(between);
    (boxes, request(end(3.25, 6.5, Dir::Right, Some(1)), end(b_x - 1.0, 6.5, Dir::Left, Some(2))))
}

/// The settings of a page with a clearance and a stub.
fn page(clearance: f64, stub: f64) -> Settings {
    Settings { stub: (stub, stub), ..settings(clearance) }
}

/// The scene of the first reading: C 1.5 by 1 with its middle at (5.25, 6.9058), B's left side at 7.25.
pub(crate) fn first_reading() -> (Vec<Obstacle>, Request) {
    pair(8.25, &[shape(3, 5.25, 6.9058, 1.5)])
}

/// The corners of a detour under a shape: from `ends.0` to `ends.1` on y 6.5, its upright legs at `legs`, its level leg at `y`.
pub(crate) fn under(ends: (f64, f64), legs: (f64, f64), y: f64) -> Vec<Point> {
    vec![p(ends.0, 6.5), p(legs.0, 6.5), p(legs.0, y), p(legs.1, y), p(legs.1, 6.5), p(ends.1, 6.5)]
}

fn assert_way(outcome: &Outcome, at: Clearance, want: &[Point], what: &str) {
    assert!(matches!(outcome, Outcome::Routed { clearance, .. } if *clearance == at), "{what}: at {at:?}, got {outcome:?}");
    let got = points(outcome);
    let same = got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g.x - w.x).abs() < 1e-9 && (g.y - w.y).abs() < 1e-9);
    assert!(same, "{what}: got {got:?}, wanted {want:?}");
}

#[test]
fn a_detour_turns_just_before_the_shape_and_just_before_the_end_whatever_the_stub_is() {
    // Catches: legs half way in their rooms (3.84 and 6.66), and a last leg as long as the stub (6.75 with the long one).
    let (boxes, req) = first_reading();
    for stub in STUBS {
        let want = under((3.25, 7.25), (4.3125, 7.0625), 6.2183);
        assert_way(&go(boxes.clone(), &req, &page(CLEARANCE, stub)), Clearance::Full, &want, &format!("stub {stub}"));
    }
}

#[test]
fn the_second_upright_leg_goes_with_the_end_and_not_with_the_shape() {
    // B stands 2 in farther off. Catches: a second leg just past C (6.1875), or half way to B.
    let (boxes, req) = pair(10.25, &[shape(3, 5.25, 6.9058, 1.5)]);
    assert_way(&go(boxes, &req, &page(CLEARANCE, 0.125)), Clearance::Full, &under((3.25, 9.25), (4.3125, 9.0625), 6.2183), "B at 9.25");
}

#[test]
fn a_detour_drawn_the_other_way_turns_late_in_its_own_way() {
    // From B to A. Catches: a far end read along the axis and not along the way the route runs.
    let (boxes, mut req) = first_reading();
    std::mem::swap(&mut req.begin, &mut req.end);
    assert_way(&go(boxes, &req, &page(CLEARANCE, 0.125)), Clearance::Full, &under((7.25, 3.25), (6.1875, 3.4375), 6.2183), "from B to A");
}

#[test]
fn a_shape_too_near_an_end_for_the_clearance_halves_it_for_the_whole_route() {
    // C stands 0.25 from A, which leaves 0.0625 before its box grown by the full clearance. Catches: a stub cut to 0.0625 and the rest of the route at the full clearance.
    let (boxes, req) = pair(8.25, &[shape(3, 4.25, 6.9058, 1.5)]);
    let want = under((3.25, 7.25), (3.40625, 7.15625), 6.31205);
    assert_way(&go(boxes, &req, &page(CLEARANCE, 0.125)), Clearance::Half, &want, "C at 4.25");
}

#[test]
fn a_shape_an_eighth_of_an_inch_from_an_end_is_passed_at_a_quarter() {
    // And its mirror: C stands 0.1268 from A, or from B; half of the clearance would leave 0.033 of the stub. The stub changes nothing.
    for stub in [0.125, 0.127, 0.1875, 0.25, 0.0] {
        for (x, legs) in [(4.1268, (3.329_925, 5.203_125)), (4.3732, (3.576_325, 5.203_125))] {
            let (boxes, req) = pair(6.25, &[shape(3, x, 6.8768, 1.5)]);
            let want = under((3.25, 5.25), legs, 6.329_925);
            assert_way(&go(boxes, &req, &page(CLEARANCE, stub)), Clearance::Quarter, &want, &format!("C at {x}, stub {stub}"));
        }
    }
}

#[test]
fn a_room_too_narrow_for_any_clearance_is_passed_along_the_edge_of_the_box_with_the_upright_legs_half_way() {
    // The room of 0.1268 holds no quarter of 0.5, nor of 2. With no clearance there is no gap to turn at. Catches: a leg on the side of C, or on B's own side.
    for clearance in [0.5, 2.0] {
        let (boxes, req) = pair(6.25, &[shape(3, 4.1268, 6.8768, 1.5)]);
        let want = under((3.25, 5.25), (3.3134, 5.0634), 6.3768);
        assert_way(&go(boxes, &req, &page(clearance, 0.125)), Clearance::None, &want, &format!("clearance {clearance}"));
    }
}

#[test]
fn two_shapes_in_a_row_are_gone_round_with_no_bend_more_and_no_leg_in_a_box() {
    // Both hang under the line: one level leg under both. The second stands higher than the first reaches down: under the first and over the second, the leg between them late too.
    let first = shape(3, 5.25, 6.9058, 1.5);
    let (boxes, req) = pair(12.25, &[first, shape(4, 8.25, 6.9058, 1.5)]);
    let got = go(boxes, &req, &page(CLEARANCE, 0.125));
    assert_way(&got, Clearance::Full, &under((3.25, 11.25), (4.3125, 11.0625), 6.2183), "both under the line");
    let (boxes, req) = pair(12.25, &[first, shape(4, 8.25, 6.1, 1.5)]);
    let got = go(boxes, &req, &page(CLEARANCE, 0.125));
    let want =
        [p(3.25, 6.5), p(4.3125, 6.5), p(4.3125, 6.2183), p(7.3125, 6.2183), p(7.3125, 6.7875), p(11.0625, 6.7875), p(11.0625, 6.5), p(11.25, 6.5)];
    assert_way(&got, Clearance::Full, &want, "under one and over the other");
    assert_eq!(bends(&points(&got)), 6);
}

#[test]
fn the_steps_of_a_staircase_keep_the_middle_of_their_rooms() {
    // A block below on the right and one above on the left: the route climbs between them in two steps, and no leg of it goes round anything. Catches: every leg turned late.
    let blocks = vec![obstacle(1, 3.0, -5.0, 20.0, 2.0), obstacle(2, -5.0, 4.0, 6.0, 20.0)];
    let req = request(end(0.0, 0.0, Dir::Right, None), end(10.0, 6.0, Dir::Left, None));
    let want = [p(0.0, 0.0), p(1.5, 0.0), p(1.5, 3.0), p(8.0, 3.0), p(8.0, 6.0), p(10.0, 6.0)];
    assert_way(&go(blocks, &req, &settings(0.5)), Clearance::Full, &want, "a staircase");
}

#[test]
fn a_leg_whose_far_end_costs_more_in_wires_keeps_the_middle() {
    // Another connector's upright leg stands 0.0375 past the place just before C: the first upright leg would run beside it there. Catches: a late turn that is not held to the cost of the
    // wires, and one refused that leaves the leg where the search put it.
    let (boxes, req) = first_reading();
    let wire = Wire { id: 9, legs: vec![(p(4.35, 6.3), p(4.35, 6.6))], glued: [None, None] };
    let near = Settings { spacing: (0.1, 0.1), ..page(CLEARANCE, 0.125) };
    let got = route(&Obstacles::new(boxes), &Wires::new(vec![wire]), &req, &near, &mut Work::new(10_000_000));
    assert_way(&got, Clearance::Full, &under((3.25, 7.25), (3.843_75, 7.0625), 6.2183), "a wire beside C");
}

#[test]
fn a_free_end_near_a_shape_still_goes_straight_to_it() {
    // An end that may leave any way and stands on nothing has no stub: 0.25 from the shape the route comes to, it runs straight there at the full clearance.
    let boxes = vec![shape(1, 8.25, 6.5, 2.0)];
    let req = request(crate::support::free(7.0, 6.5), end(7.25, 6.5, Dir::Left, Some(1)));
    assert_way(&go(boxes, &req, &page(CLEARANCE, 0.125)), Clearance::Full, &[p(7.0, 6.5), p(7.25, 6.5)], "a free end");
}
