use super::*;
use crate::draw::route_clear::Quad;
use crate::draw::style::route_style_of;

const BEGIN: Option<ZlegEnd> = Some(ZlegEnd::Begin);
const END: Option<ZlegEnd> = Some(ZlegEnd::End);

/// How the lines of style `code` turn on a page of one drawing inch to an inch on paper, 0.375 in between its shapes.
fn turning(code: u8) -> Turning {
    Turning { style: route_style_of(f64::from(code)), is_curved: false, upright: Axis::Y, avenue: 0.375, per_inch: 1.0 }
}

/// Boxes `room` apart across the line, the shortest side of the two 0.75 in long.
fn stand(room: f64) -> Stand {
    Stand { room, side: 0.75 }
}

#[test]
fn a_line_between_two_shapes_turns_near_the_end_that_the_table_names() {
    // By the room between the boxes: overlapping by a lot and by a little, near each other, and far apart.
    let rooms = [-0.5, -0.1, 0.3, 1.5];
    for (codes, on_sides, level, upright) in [
        (&[0, 1, 9][..], false, [BEGIN; 4], [BEGIN, END, END, BEGIN]),
        (&[21, 22], false, [BEGIN; 4], [BEGIN, END, END, BEGIN]),
        (&[21, 22], true, [BEGIN; 4], [END; 4]),
        (&[6, 13], false, [BEGIN; 4], [BEGIN, END, END, END]),
        (&[5, 12], false, [BEGIN; 4], [BEGIN; 4]),
        (&[3, 10], false, [BEGIN; 4], [END; 4]),
        (&[4, 11], true, [END; 4], [BEGIN; 4]),
        (&[17, 18, 19, 20, 7, 8, 14, 15], true, [None; 4], [None; 4]),
    ] {
        for &code in codes {
            let near = |run| rooms.map(|room| turning(code).near(run, stand(room), on_sides));
            assert_eq!(near(Axis::X), level, "{code}, a level line");
            assert_eq!(near(Axis::Y), upright, "{code}, an upright line");
        }
    }
}

#[test]
fn the_edges_lie_lower_the_larger_the_boxes_are() {
    let near = |code, room, side| turning(code).near(Axis::Y, Stand { room, side }, false);
    for (side, lower, upper) in [(0.75, -0.140_625, 0.484_375), (1.0, -0.1875, 0.4375), (0.0, 0.0, 0.625)] {
        assert_eq!([lower - 0.001, lower, lower + 0.001].map(|room| near(1, room, side)), [BEGIN, BEGIN, END], "the lower edge, a side of {side}");
        assert_eq!([upper - 0.001, upper, upper + 0.001].map(|room| near(1, room, side)), [END, BEGIN, BEGIN], "the upper edge, a side of {side}");
        assert_eq!([lower, lower + 0.001, upper, 5.0].map(|room| near(6, room, side)), [BEGIN, END, END, END], "a flowchart, a side of {side}");
    }
}

#[test]
fn a_line_with_a_free_end_goes_by_its_flow() {
    let near = |code, run, flow, from_point| turning(code).near_free(run, flow, stand(0.3), from_point);
    // Along the flow.
    for (code, flow, want) in
        [(5, Axis::Y, BEGIN), (6, Axis::X, BEGIN), (3, Axis::Y, END), (4, Axis::X, END), (17, Axis::Y, None), (18, Axis::X, None)]
    {
        assert_eq!(turning(code).flow(), Some(flow), "{code}");
        assert_eq!([true, false].map(|from_point| near(code, flow, flow, from_point)), [want; 2], "{code}");
    }
    // Across it every style is a flowchart's.
    for code in [6, 4, 18] {
        assert_eq!([true, false].map(|from_point| near(code, Axis::Y, Axis::X, from_point)), [BEGIN, END], "{code}");
        assert_eq!(turning(code).near_free(Axis::Y, Axis::X, stand(-0.5), false), BEGIN, "{code}, over the shape");
    }
    for code in [5, 3, 17] {
        assert_eq!([true, false].map(|from_point| near(code, Axis::X, Axis::Y, from_point)), [BEGIN; 2], "{code}");
    }
    for code in [0, 1, 2, 7, 8, 9, 14, 15, 16, 21, 22] {
        assert_eq!(turning(code).flow(), None, "{code}");
    }
}

#[test]
fn across_a_level_flow_a_free_end_beside_the_shape_is_reached_by_one_bend_and_across_an_upright_one_a_free_begin() {
    let bends = |code, run, flow, room| [false, true].map(|is_begin_free| turning(code).bends_beside(run, flow, stand(room), is_begin_free));
    for room in [0.0, 1.0] {
        assert_eq!(
            (bends(6, Axis::Y, Axis::X, room), bends(5, Axis::X, Axis::Y, room)),
            ([true, false], [false, true]),
            "{room} in beside the shape"
        );
    }
    for (code, run, flow, room) in [(6, Axis::Y, Axis::X, -0.4), (5, Axis::X, Axis::Y, -0.1), (6, Axis::X, Axis::X, 1.0), (5, Axis::Y, Axis::Y, 1.0)]
    {
        assert_eq!(bends(code, run, flow, room), [false; 2], "{code}, {room}");
    }
}

#[test]
fn in_a_group_that_lies_on_its_side_the_axes_change_over() {
    let lying = |code| Turning { upright: Axis::X, ..turning(code) };
    for code in 0..=22 {
        assert_eq!(lying(code).flow(), turning(code).flow().map(across), "{code}");
        for room in [-0.5, 0.3, 1.5] {
            for run in [Axis::X, Axis::Y] {
                assert_eq!(lying(code).near(across(run), stand(room), false), turning(code).near(run, stand(room), false), "{code} {room}");
            }
        }
    }
}

#[test]
fn a_short_line_of_a_flowchart_keeps_its_turn_where_the_boxes_share_no_stretch_and_it_is_long_enough() {
    let keeps = |code, room, length| turning(code).keeps_its_turn(stand(room), length, 0.1875);
    for code in [3, 4, 5, 6, 10, 11, 12, 13] {
        assert_eq!([0.25, 0.26, 0.3].map(|length| keeps(code, 0.5, length)), [false, true, true], "{code}");
        assert_eq!([-0.1, 0.0].map(|room| keeps(code, room, 0.3)), [false, true], "{code}");
    }
    assert!([1, 9, 17, 21].iter().all(|code| !keeps(*code, 0.5, 0.3)));
}

/// A box from its left and right sides and its bottom and top.
fn quad((left, right): (f64, f64), (bottom, top): (f64, f64)) -> Quad {
    [(left, bottom), (right, bottom), (right, top), (left, top)]
}

#[test]
fn where_two_shapes_stand_is_the_room_across_the_line_and_the_shortest_side_of_the_two() {
    let (a, b) = (quad((0.0, 2.0), (0.0, 1.0)), quad((2.5, 4.0), (3.0, 5.0)));
    assert_eq!(Stand::of(&a, &b, Axis::Y), Stand { room: 0.5, side: 1.0 });
    assert_eq!(Stand::of(&b, &a, Axis::X), Stand { room: 2.0, side: 1.0 });
    assert_eq!(Stand::of(&a, &quad((1.5, 4.0), (3.0, 3.5)), Axis::Y), Stand { room: -0.5, side: 0.5 });
    assert_eq!(Stand::of(&a, &quad((1.5, 1.75), (3.0, 9.0)), Axis::Y).side, 0.25);
    // A free place is a box of no size: the side is that of the one box, and nothing between two such places.
    assert_eq!(Stand::of(&[(2.25, 9.0); 4], &a, Axis::Y), Stand { room: 0.25, side: 1.0 });
    assert_eq!(Stand::of(&[(0.0, 9.0); 4], &[(3.0, 1.0); 4], Axis::Y), Stand { room: 3.0, side: 0.0 });
}

#[test]
fn boxes_of_hostile_numbers_pick_an_end_and_do_not_panic() {
    let good = quad((0.0, 1.0), (0.0, 1.0));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0e308, -1.0e308] {
        for code in 0..=22 {
            for run in [Axis::X, Axis::Y] {
                let broken = [(bad, 0.0), (1.0, bad), (1.0, 1.0), (0.0, bad)];
                let _ = turning(code).near(run, Stand::of(&broken, &good, run), false);
                let _ = turning(code).near(run, Stand::of(&[(bad, bad); 4], &[(bad, bad); 4], run), true);
            }
        }
    }
}
