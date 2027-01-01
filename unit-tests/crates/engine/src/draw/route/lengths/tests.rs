use super::*;
use crate::draw::route::{Turn, ZlegEnd, crossing};

/// Every page whose space between shapes and Connector to shape are whole sixteenths of an inch on paper, up to an inch, at a full scale, a quarter inch to the foot and a million to one, without a color
/// scheme and with one.
fn pages() -> impl Iterator<Item = Lengths> {
    let sixteenths = |per_inch: f64| move |n: u32| f64::from(n) / 16.0 * per_inch;
    [1.0, 48.0, 1.0e6].into_iter().flat_map(|per_inch| [0.0, LEAST_STEP * per_inch].map(|least| (per_inch, least))).flat_map(
        move |(per_inch, least)| {
            (1..=16).map(sixteenths(per_inch)).flat_map(move |avenue| {
                (0..=16).map(sixteenths(per_inch)).map(move |node| Lengths::of_turns(per_inch, (avenue, avenue), (node, node)).no_less_than(least))
            })
        },
    )
}

/// Lines on `page` from a billionth of a unit on: round each length at which one more half of the turn is needed.
fn lines(page: Lengths) -> impl Iterator<Item = f64> {
    let whole = page.standoff.0 + page.node.0;
    let edges = (0..64).map(move |halves| whole * 0.5_f64.powi(halves));
    edges.flat_map(|edge| [0.75 * edge, edge, edge + 0.5 * ON_EDGE, edge + 2.0 * ON_EDGE, 1.25 * edge]).filter(|length| *length >= 1.0e-9)
}

#[test]
fn on_every_page_a_turn_is_shorter_than_its_line_and_halved_no_more_than_it_has_to_be() {
    let mut most = 0.0_f64;
    for page in pages() {
        let half = page.standoff.0;
        for length in lines(page) {
            let turn = page.turn(Dir::Right, length);
            assert!(turn > 0.0 && turn < length, "{page:?}, a line of {length}: {turn}");
            let halves = (half / turn).log2();
            assert!(halves >= 0.0 && halves.fract() == 0.0 && halves <= 64.0, "{page:?}, a line of {length}: {halves} halves");
            assert_eq!(turn * halves.exp2(), half, "{page:?}, a line of {length}");
            assert!(!page.has_room(Dir::Right, length) || turn == half, "{page:?}, a line of {length} has room for the whole of it");
            // One half fewer, with what the line asks for past its turn, leaves no more than the edge.
            let (before, room) = ((half + page.node.0) / (halves - 1.0).exp2(), length - ON_EDGE.min(length / 4.0));
            assert!(halves == 0.0 || before >= room, "{page:?}, a line of {length}: {halves} halves, and {before} fits in {room}");
            most = most.max(halves);
        }
    }
    // A map of a million to one with a line of a billionth of a unit.
    assert!(most > 45.0, "{most}");
}

#[test]
fn the_leg_of_a_line_of_any_length_stands_on_neither_end_however_far_out_the_two_are() {
    for page in pages() {
        for length in lines(page).filter(|length| *length >= 1.0e-6 && *length <= 1.0e6) {
            for from in [0.0, 0.1, -7.3, 1234.567, 1.0e6 - 0.3, -1.0e6] {
                for to in [from + length, from - length] {
                    let distance = page.turn(Dir::Right, (to - from).abs());
                    for near in [ZlegEnd::Begin, ZlegEnd::End] {
                        let at = crossing(from, to, Some(Turn { distance, near }));
                        assert!(at > from.min(to) && at < from.max(to), "from {from} to {to}, a turn of {distance} near the {near:?}: {at}");
                        let far = if near == ZlegEnd::Begin { ZlegEnd::End } else { ZlegEnd::Begin };
                        assert_eq!(crossing(to, from, Some(Turn { distance, near: far })), at, "from {to} to {from}, drawn the other way");
                    }
                }
            }
        }
    }
}

#[test]
fn the_halving_ends_for_hostile_numbers_and_never_takes_a_leg_further_out() {
    let numbers = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX, f64::MIN_POSITIVE, 5.0e-324, 0.0, -1.0, 1.0];
    for standoff in numbers {
        for node in numbers {
            let page = Lengths { standoff: (standoff, standoff), node: (node, node), jog: (0.0, 0.0), clearance: 0.0, bend: 0.0 };
            for length in numbers {
                let turn = page.turn(Dir::Up, length);
                assert_eq!(turn.is_nan(), standoff.is_nan(), "{standoff} {node} {length}");
                assert!(standoff.is_nan() || turn.abs() <= standoff.abs(), "{standoff} {node} {length}: {turn}");
            }
        }
    }
}

#[test]
fn on_a_page_with_a_least_step_a_line_goes_out_by_that_and_asks_for_two_thirds_of_it_past_its_turn() {
    let near = |(a, b): P, (c, d): P| (a - c).abs() < 1.0e-12 && (b - d).abs() < 1.0e-12;
    for per_inch in [1.0, 48.0] {
        let inches = |(x, y): P| (x * per_inch, y * per_inch);
        // Across the page both lengths are too small, and up and down they are more than enough.
        let page = Lengths::of_turns(per_inch, inches((0.3, 0.6)), inches((0.1, 0.2)));
        let least = page.no_less_than(LEAST_STEP * per_inch);
        assert!(near(least.standoff, inches((0.176, 0.3))) && near(least.jog, inches((0.176, 0.3))), "{least:?}");
        assert!(near(least.node, inches((0.176 / 1.5, 0.2))), "{least:?}");
        assert_eq!((least.clearance, least.bend), (page.clearance, page.bend));
        assert_eq!(page.no_less_than(0.0), page);
        assert_eq!(least.changed_over(), page.changed_over().no_less_than(LEAST_STEP * per_inch));
    }
}

#[test]
fn a_turn_halved_twice_at_the_most_has_room_down_to_a_quarter_of_the_turn_and_what_it_asks_for() {
    // 0.1875 in and 0.125 in: 0.078125 in together, once they are halved twice. Up and down twice of that.
    let page = Lengths::of_turns(1.0, (0.375, 0.75), (0.125, 0.25));
    assert_eq!([0.0782, 0.078_126, 0.078_125, 0.078].map(|length| page.has_room_halved(Dir::Right, length)), [true, false, false, false]);
    assert_eq!([0.157, 0.156].map(|length| page.has_room_halved(Dir::Down, length)), [true, false]);
}

#[test]
fn a_leg_between_two_boxes_keeps_as_much_of_its_standoff_as_the_room_has_twice() {
    let page = Lengths::of_turns(1.0, (0.375, 0.75), (0.125, 0.25));
    for (room, share) in [(1.0, 1.0), (0.375, 1.0), (0.37, 0.5), (0.1875, 0.5), (0.18, 0.25), (0.05, 0.125)] {
        assert_eq!(page.share_between(Dir::Left, room), share, "{room}");
        assert_eq!(page.share_between(Dir::Up, 2.0 * room), share, "{room} up and down");
    }
    // No room at all, and numbers that are not ones, end the halving too.
    for room in [0.0, -1.0, f64::NAN, f64::NEG_INFINITY] {
        assert!(page.share_between(Dir::Up, room) >= 0.0, "{room}");
    }
}
