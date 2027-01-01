use super::*;
use egui::pos2;

const AREA: Rect = Rect::from_min_max(pos2(100.0, 100.0), pos2(500.0, 400.0));
const OUT: Pos2 = pos2(50.0, 200.0);

fn at(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

#[test]
fn the_view_moves_after_a_rest_of_three_tenths_of_a_second_by_the_clock() {
    let mut edge = EdgeScroll::default();
    let held = pos2(495.0, 250.0);
    assert_eq!(edge.follow(AREA, OUT, held, at(1000)), Edge::Wait(at(300)));
    assert_eq!(edge.follow(AREA, OUT, held, at(1200)), Edge::Wait(at(100)));
    assert_eq!(edge.follow(AREA, OUT, held, at(1300)), Edge::Scroll(vec2(0.0, 0.0)));
    assert_eq!(edge.follow(AREA, OUT, held, at(1400)), Edge::Scroll(vec2(16.0, 0.0)));
    assert_eq!(edge.follow(AREA, OUT, held, at(9000)), Edge::Scroll(vec2(80.0, 0.0)), "a jump of the clock counts half a second");
}

#[test]
fn each_edge_and_corner_pushes_its_way_and_outside_pushes_none() {
    let ways = [
        (pos2(101.0, 250.0), vec2(-1.0, 0.0)),
        (pos2(300.0, 101.0), vec2(0.0, -1.0)),
        (pos2(300.0, 399.0), vec2(0.0, 1.0)),
        (pos2(495.0, 395.0), vec2(1.0, 1.0)),
        (pos2(300.0, 250.0), Vec2::ZERO),
        (pos2(505.0, 250.0), Vec2::ZERO),
        (pos2(95.0, 250.0), Vec2::ZERO),
    ];
    for (pointer, way) in ways {
        assert_eq!(toward(AREA, pointer), way, "{pointer:?}");
    }
}

#[test]
fn a_drag_that_begins_in_the_zone_scrolls_nothing_before_it_has_left_it() {
    let mut edge = EdgeScroll::default();
    let near_edge = pos2(495.0, 250.0);
    assert_eq!(edge.follow(AREA, near_edge, near_edge, at(0)), Edge::Clear);
    assert_eq!(edge.follow(AREA, near_edge, near_edge, at(5000)), Edge::Clear);
    assert_eq!(edge.follow(AREA, near_edge, pos2(300.0, 250.0), at(5100)), Edge::Clear);
    assert_eq!(edge.follow(AREA, near_edge, near_edge, at(5200)), Edge::Wait(at(300)));
}

#[test]
fn leaving_the_zone_starts_the_wait_anew_and_the_view_before_is_kept_once() {
    let mut edge = EdgeScroll::default();
    let held = pos2(495.0, 250.0);
    edge.follow(AREA, OUT, held, at(0));
    edge.follow(AREA, OUT, held, at(400));
    assert_eq!(edge.follow(AREA, OUT, pos2(300.0, 250.0), at(500)), Edge::Clear);
    assert_eq!(edge.follow(AREA, OUT, held, at(600)), Edge::Wait(at(300)));
    let first = View { zoom: 1.0, ..View::default() };
    edge.keep(1, first);
    edge.keep(1, View { zoom: 2.0, ..View::default() });
    assert_eq!(edge.before(), Some((1, first)));
    assert_eq!(edge.before(), None);
}
