//! Wide arrows with no bend, pairs of lines, and draw.io's plain `arrow`.

use super::drawn::{P, assert_lines, assert_near, connector, drawn};
use crate::model::mapping_vectors::shapes_model::{S, warning};

const LEVEL: [P; 2] = [(100.0, 100.0), (500.0, 100.0)];

#[test]
fn a_wide_arrow_has_its_body_its_head_and_half_a_line_of_room_at_each_end() {
    let (shape, _) = connector("shape=flexArrow;endArrow=classic;rounded=0;width=40;endWidth=30;endSize=10;", &LEVEL);
    // The head is 40 + 30 + 1 wide and 3 x 10 + 1 long. An end with no head is the flat side of the body, drawn from its middle.
    let want = [
        (100.5, 100.0),
        (100.5, 80.0),
        (100.5, 80.0),
        (468.5, 80.0),
        (468.5, 64.5),
        (499.5, 100.0),
        (468.5, 135.5),
        (468.5, 120.0),
        (100.5, 120.0),
        (100.5, 120.0),
        (100.5, 100.0),
    ];
    assert_lines(&drawn(&shape), &want, "one head");
}

#[test]
fn a_wide_arrow_with_no_measures_has_draw_ios_own_and_heads_where_it_has_arrows() {
    // The body is 10 wide, a head 10 + 20 + 1 wide and 3 x 6 + 1 long.
    let (shape, _) = connector("shape=flexArrow;startArrow=block;endArrow=block;rounded=0;", &LEVEL);
    let want = [
        (100.5, 100.0),
        (119.5, 84.5),
        (119.5, 95.0),
        (480.5, 95.0),
        (480.5, 84.5),
        (499.5, 100.0),
        (480.5, 115.5),
        (480.5, 105.0),
        (119.5, 105.0),
        (119.5, 115.5),
        (100.5, 100.0),
    ];
    assert_lines(&drawn(&shape), &want, "two heads");
    let (shape, _) = connector("shape=flexArrow;endArrow=none;rounded=0;", &LEVEL);
    let (left, right) = ((100.5, 95.0), (100.5, 105.0));
    let (far_left, middle, far_right) = ((499.5, 95.0), (499.5, 100.0), (499.5, 105.0));
    let want = [(100.5, 100.0), left, left, far_left, far_left, middle, far_right, far_right, right, right, (100.5, 100.0)];
    assert_lines(&drawn(&shape), &want, "no head");
}

#[test]
fn a_heavier_line_makes_the_body_wider_and_the_heads_longer() {
    // A line of 4 px: the body is 20 + 3 wide, the head 23 + 20 + 4 wide and 3 x 6 + 4 long, 2 px from the end.
    let (shape, _) = connector("shape=flexArrow;endArrow=classic;rounded=0;width=20;strokeWidth=4;", &LEVEL);
    let points: Vec<P> = drawn(&shape).into_iter().map(|(_, p)| p).collect();
    for (at, want) in [(0, (102.0, 100.0)), (1, (102.0, 88.5)), (3, (476.0, 88.5)), (4, (476.0, 76.5)), (5, (498.0, 100.0))] {
        assert_near(points[at], want, &format!("point {at}"));
    }
}

#[test]
fn an_arrow_to_the_left_and_one_that_climbs_are_turned_with_their_route() {
    let (shape, _) = connector("shape=flexArrow;endArrow=classic;rounded=0;width=20;", &[(500.0, 100.0), (100.0, 100.0)]);
    let points: Vec<P> = drawn(&shape).into_iter().map(|(_, p)| p).collect();
    // To the left the left side is the lower one.
    assert_near(points[1], (499.5, 110.0), "the first corner");
    assert_near(points[5], (100.5, 100.0), "the tip");
    let (shape, _) = connector("shape=flexArrow;endArrow=classic;rounded=0;width=20;", &[(100.0, 500.0), (100.0, 100.0)]);
    let points: Vec<P> = drawn(&shape).into_iter().map(|(_, p)| p).collect();
    assert_near(points[1], (90.0, 499.5), "the first corner of the one that climbs");
    assert_near(points[5], (100.0, 100.5), "its tip");
}

#[test]
fn a_link_is_two_open_lines_its_width_apart_with_no_fill_and_no_heads() {
    for (style, half) in [("shape=link;endArrow=classic;", 2.0), ("shape=link;width=10;", 5.0), ("shape=link;strokeWidth=3;", 3.0)] {
        let (shape, _) = connector(style, &LEVEL);
        let rows = drawn(&shape);
        let kinds: Vec<&str> = rows.iter().map(|(kind, _)| kind.as_str()).collect();
        assert_eq!(kinds, ["MoveTo", "LineTo", "MoveTo", "LineTo"], "{style}");
        for (at, want) in [(100.0, 100.0 - half), (500.0, 100.0 - half), (500.0, 100.0 + half), (100.0, 100.0 + half)].into_iter().enumerate() {
            assert_near(rows[at].1, want, &format!("{style}: point {at}"));
        }
        let s = S(&shape);
        assert!(s.geo()[1].flag("NoFill") && !s.geo()[1].flag("NoLine"), "{style}");
        assert_eq!((s.o("BeginArrow").unwrap_or(0.0), s.n("EndArrow")), (0.0, 0.0), "{style}");
    }
}

#[test]
fn a_plain_arrow_goes_straight_to_its_end_past_its_waypoints_and_does_not_grow_with_its_line() {
    // `mxArrow`: a body of 10 and a head of 30 by 30, with no room for the line.
    for style in ["shape=arrow;", "arrow;", "shape=arrow;strokeWidth=5;endArrow=none;startArrow=classic;"] {
        let (shape, _) = connector(style, &[(100.0, 100.0), (300.0, 300.0), (500.0, 100.0)]);
        let want = [
            (100.0, 100.0),
            (100.0, 95.0),
            (100.0, 95.0),
            (470.0, 95.0),
            (470.0, 85.0),
            (500.0, 100.0),
            (470.0, 115.0),
            (470.0, 105.0),
            (100.0, 105.0),
            (100.0, 105.0),
            (100.0, 100.0),
        ];
        assert_lines(&drawn(&shape), &want, style);
    }
}

#[test]
fn a_width_of_nothing_is_read_and_one_past_every_page_is_a_bad_value() {
    let (shape, read) = connector("shape=flexArrow;endArrow=classic;rounded=0;width=0;", &LEVEL);
    let points: Vec<P> = drawn(&shape).into_iter().map(|(_, p)| p).collect();
    assert_near(points[3], (480.5, 100.0), "a body of no width is on the route");
    assert_near(points[4], (480.5, 89.5), "and has its head");
    assert_eq!(warning(&read, "drawio_style_bad_value").0, 0);
    let (shape, read) = connector("shape=flexArrow;endArrow=classic;rounded=0;width=1e9;startSize=x;", &LEVEL);
    let points: Vec<P> = drawn(&shape).into_iter().map(|(_, p)| p).collect();
    assert_near(points[3], (480.5, 95.0), "the usual width");
    assert_eq!(warning(&read, "drawio_style_bad_value").0, 2, "{:?}", warning(&read, "drawio_style_bad_value"));
    let (shape, _) = connector("shape=flexArrow;endArrow=classic;rounded=0;width=-30;endWidth=-5;endSize=-2;", &LEVEL);
    let points: Vec<P> = drawn(&shape).into_iter().map(|(_, p)| p).collect();
    assert_near(points[4], (498.5, 99.5), "less than nothing is nothing");
}

#[test]
fn an_arrow_of_no_length_draws_nothing_and_keeps_its_rows() {
    let (shape, _) = connector("shape=flexArrow;endArrow=classic;", &[(100.0, 100.0), (100.0, 100.0)]);
    assert!(S(&shape).geo()[1].flag("NoShow"));
    assert!(drawn(&shape).iter().all(|(_, p)| p.0.is_finite() && p.1.is_finite()));
}
