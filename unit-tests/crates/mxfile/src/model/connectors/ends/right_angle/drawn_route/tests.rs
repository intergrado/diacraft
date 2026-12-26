use super::*;

/// The box of 80 by 40 px with its top-left corner at (`x`, `y`), turned by `rotation` degrees.
fn boxed(x: f64, y: f64, rotation: f64) -> EndBox {
    EndBox { rect: Rect { x, y, width: 80.0, height: 40.0 }, rotation }
}

/// The route from a box to the box at (360, 230), whose centre is (400, 250).
fn route(source: EndBox, waypoints: &[(f64, f64)]) -> Option<Vec<(f64, f64)>> {
    routed(source, boxed(360.0, 230.0, 0.0), waypoints)
}

fn routed(source: EndBox, target: EndBox, waypoints: &[(f64, f64)]) -> Option<Vec<(f64, f64)>> {
    let waypoints: Vec<Pt> = waypoints.iter().map(|&(x, y)| Pt { x, y }).collect();
    let near = |v: f64| (v * 1.0e6).round() / 1.0e6;
    orthogonal_route(source, target, &waypoints).map(|route| route.iter().map(|p| (near(p.x), near(p.y))).collect())
}

#[test]
fn a_route_through_its_own_bends_keeps_them_and_ends_where_the_outer_legs_meet_the_boxes() {
    let one_bend = [(180.0, 80.0), (400.0, 80.0), (400.0, 230.0)];
    assert_eq!(route(boxed(100.0, 60.0, 0.0), &one_bend[1..2]).as_deref(), Some(&one_bend[..]));
    let two_bends = [(180.0, 80.0), (270.0, 80.0), (270.0, 250.0), (360.0, 250.0)];
    assert_eq!(route(boxed(100.0, 60.0, 0.0), &two_bends[1..3]).as_deref(), Some(&two_bends[..]));
    let round_the_top = [(140.0, 60.0), (140.0, 20.0), (400.0, 20.0), (400.0, 230.0)];
    assert_eq!(route(boxed(100.0, 60.0, 0.0), &round_the_top[1..3]).as_deref(), Some(&round_the_top[..]));
    // A leg beside the centre, within the height of the box.
    let beside = [(180.0, 80.0), (270.0, 80.0), (270.0, 260.0), (360.0, 260.0)];
    assert_eq!(route(boxed(100.0, 60.0, 0.0), &beside[1..3]).as_deref(), Some(&beside[..]));
}

#[test]
fn a_bend_within_the_box_of_an_end_is_left_out() {
    // The first bend is within the source's box, so the route begins on the leg after it.
    let drawn = route(boxed(100.0, 60.0, 0.0), &[(160.0, 80.0), (160.0, 250.0)]);
    assert_eq!(drawn.as_deref(), Some(&[(160.0, 100.0), (160.0, 250.0), (360.0, 250.0)][..]));
}

#[test]
fn a_leg_that_misses_its_box_gets_one_more_leg_from_the_centre() {
    let drawn = route(boxed(100.0, 100.0, 0.0), &[(400.0, 80.0)]);
    assert_eq!(drawn.as_deref(), Some(&[(140.0, 100.0), (140.0, 80.0), (400.0, 80.0), (400.0, 230.0)][..]));
}

#[test]
fn a_turned_box_is_met_on_its_turned_sides() {
    let drawn = routed(boxed(100.0, 60.0, 0.0), boxed(360.0, 230.0, 90.0), &[(400.0, 80.0)]);
    assert_eq!(drawn.as_deref(), Some(&[(180.0, 80.0), (400.0, 80.0), (400.0, 210.0)][..]));
}

#[test]
fn a_route_with_no_waypoint_is_one_leg_between_boxes_in_line_and_is_not_known_for_any_other() {
    assert_eq!(route(boxed(100.0, 230.0, 0.0), &[]).as_deref(), Some(&[(180.0, 250.0), (360.0, 250.0)][..]));
    assert_eq!(route(boxed(500.0, 230.0, 0.0), &[]).as_deref(), Some(&[(500.0, 250.0), (440.0, 250.0)][..]));
    assert_eq!(route(boxed(360.0, 60.0, 0.0), &[]).as_deref(), Some(&[(400.0, 100.0), (400.0, 230.0)][..]));
    assert_eq!(route(boxed(360.0, 400.0, 0.0), &[]).as_deref(), Some(&[(400.0, 400.0), (400.0, 270.0)][..]));
    // Out of line, on a slant, and one box over the other.
    assert_eq!(route(boxed(380.0, 60.0, 0.0), &[]), None);
    assert_eq!(route(boxed(100.0, 60.0, 0.0), &[]), None);
    assert_eq!(route(boxed(360.0, 210.0, 0.0), &[]), None);
    assert_eq!(route(boxed(360.0, 230.0, 0.0), &[]), None);
}

#[test]
fn a_box_or_a_waypoint_that_is_no_number_gives_an_answer_and_no_crash() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0e300] {
        let odd = EndBox { rect: Rect { x: v, y: v, width: v, height: v }, rotation: v };
        for waypoints in [vec![], vec![Pt { x: v, y: v }], vec![Pt { x: 1.0, y: 2.0 }, Pt { x: v, y: 2.0 }]] {
            let route = orthogonal_route(odd, boxed(0.0, 0.0, 0.0), &waypoints);
            assert!(route.is_none_or(|route| route.len() <= waypoints.len() + 4));
        }
    }
}
