//! Two shapes with no connection point that share a short stretch: from a tenth of their two shorter sides together on the line between them is straight, and below that it turns once
//! (vector). `corner.rs` beside the engine's rule has the sides and the places for two boxes.

use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, route};
use crate::{blank_session, check_session, run};

const NEAR: f64 = 1.0e-6;

type P = (f64, f64);

/// The `tool`'s shape, `size` wide and tall, with its middle at `at`: it has no connection point.
fn drawn(s: &mut Session, tool: &str, at: P, size: P) -> u32 {
    let corners = [[at.0 - size.0 / 2.0, at.1 - size.1 / 2.0], [at.0 + size.0 / 2.0, at.1 + size.1 / 2.0]];
    let id = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": corners})));
    assert!(connection_points(doc(s), 1, id).is_empty(), "a drawn {tool} has no point");
    id
}

fn joined(s: &mut Session, from: u32, to: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}})))
}

#[track_caller]
fn assert_runs(s: &Session, line: u32, want: &[P], what: &str) {
    let got = route(doc(s), line);
    let same = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR);
    assert!(same, "{what}: the line is {got:?}, want {want:?}");
    assert_eq!(check_session(s), Ok(()), "{what}");
}

#[test]
fn a_line_between_two_drawn_boxes_turns_once_below_a_tenth_of_their_shorter_sides() {
    let at: P = (3.0, 4.0);
    for (first, second, limit, gaps) in [
        ((1.0, 0.75), (1.0, 0.75), 0.15, vec![0.25, 1.0, 3.0]),
        ((2.0, 0.75), (2.0, 0.75), 0.15, vec![1.0]),
        ((1.0, 1.0), (1.0, 1.0), 0.2, vec![1.0]),
        ((1.0, 2.0), (1.0, 2.0), 0.2, vec![1.0]),
        ((3.0, 2.0), (3.0, 2.0), 0.4, vec![1.0]),
        ((0.5, 0.4), (0.5, 0.4), 0.08, vec![1.0]),
        ((1.0, 0.75), (3.0, 2.0), 0.275, vec![1.0]),
        ((3.0, 2.0), (1.0, 0.75), 0.275, vec![1.0]),
        ((1.0, 0.75), (1.0, 2.0), 0.175, vec![1.0]),
    ] {
        for gap in gaps {
            // The second to the right of the first and higher, sharing `stretch`; and the same with across and up changed for each other.
            let place = |stretch: f64| (at.0 + (first.0 + second.0) / 2.0 + gap, at.1 + (first.1 + second.1) / 2.0 - stretch);
            let turn = |p: P| (p.1, p.0);
            for (stretch, is_straight) in [(limit - 0.005, false), (limit + 0.005, true)] {
                let to = place(stretch);
                let foot = to.1 - second.1 / 2.0;
                let (side, near) = (at.0 + first.0 / 2.0, to.0 - second.0 / 2.0);
                // Across the page first, but between boxes that stand too near each other.
                let is_near = gap < 0.625 - limit;
                let want: Vec<P> = if is_straight {
                    let level = foot + stretch / 2.0;
                    vec![(side, level), (near, level)]
                } else if is_near {
                    vec![(at.0, at.1 + first.1 / 2.0), (at.0, to.1), (near, to.1)]
                } else {
                    let level = (at.1 - first.1 / 2.0 + foot) / 2.0;
                    vec![(side, level), (to.0, level), (to.0, foot)]
                };
                let what = format!("{first:?} and {second:?}, {gap} in apart, sharing {stretch}");
                let mut s = blank_session();
                let (a, b) = (drawn(&mut s, "rectangle", at, first), drawn(&mut s, "rectangle", to, second));
                let line = joined(&mut s, a, b);
                assert_runs(&s, line, &want, &what);
                if is_near {
                    continue;
                }
                let mut s = blank_session();
                let (a, b) = (drawn(&mut s, "rectangle", turn(at), turn(first)), drawn(&mut s, "rectangle", turn(to), turn(second)));
                let line = joined(&mut s, a, b);
                assert_runs(&s, line, &want.iter().map(|p| turn(*p)).collect::<Vec<P>>(), &format!("{what}, one over the other"));
            }
        }
    }
}

#[test]
fn the_begin_decides_which_way_the_line_turns_and_a_move_makes_it_straight_again() {
    let mut s = blank_session();
    let (a, b) = (drawn(&mut s, "rectangle", (3.0, 4.0), (1.0, 0.75)), drawn(&mut s, "rectangle", (6.0, 4.65), (1.0, 0.75)));
    let there = joined(&mut s, a, b);
    assert_runs(&s, there, &[(3.5, 3.95), (6.0, 3.95), (6.0, 4.275)], "from the lower one to the foot of the higher one");
    let back = joined(&mut s, b, a);
    assert_runs(&s, back, &[(5.5, 4.7), (3.0, 4.7), (3.0, 4.375)], "from the higher one to the top of the lower one");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.0, "dy": -0.25}));
    assert_runs(&s, there, &[(3.5, 4.2), (5.5, 4.2)], "0.35 in shared");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.0, "dy": -1.05}));
    assert_runs(&s, there, &[(3.5, 4.05), (6.0, 4.05), (6.0, 3.725)], "to the top of one that stands lower");
}

#[test]
fn the_ends_of_the_bend_stand_on_the_outlines_that_the_shapes_draw() {
    let mut s = blank_session();
    let size = (2.0, 1.0);
    let (a, b) = (drawn(&mut s, "ellipse", (3.0, 4.0), size), drawn(&mut s, "ellipse", (7.0, 4.9), size));
    let line = joined(&mut s, a, b);
    // The part of the first one's height that the other does not cover is from 3.5 to 4.4: its middle is 0.05 in under the middle of the ellipse.
    let x = 3.0 + (1.0 - (0.05_f64 / 0.5).powi(2)).sqrt();
    assert_runs(&s, line, &[(x, 3.95), (7.0, 3.95), (7.0, 4.4)], "between two ellipses");
}

#[test]
fn a_line_to_a_small_shape_beside_a_large_one_goes_straight_to_it_in_every_style_of_right_angles() {
    let (large, small) = ((4.0, 3.5), (0.375, 0.375));
    for style in [1, 3, 4, 5, 6, 9, 10, 11, 12, 13, 17, 18, 19, 20, 21, 22] {
        for off in [0.0, 0.3, -1.0] {
            let what = format!("style {style}, {off} in off the middle");
            let mut s = blank_session();
            run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "RouteStyle", "formula": style.to_string()}));
            let (a, b) = (drawn(&mut s, "rectangle", (3.0, 5.0), large), drawn(&mut s, "rectangle", (6.5, 5.0 + off), small));
            for (line, begin, end) in [(joined(&mut s, a, b), 5.0, 6.3125), (joined(&mut s, b, a), 6.3125, 5.0)] {
                if off == 0.0 {
                    assert_runs(&s, line, &[(begin, 5.0), (end, 5.0)], &what);
                }
                let got = route(doc(&s), line);
                assert!(got.iter().all(|p| p.0 > 5.0 - NEAR && p.0 < 6.3125 + NEAR), "{what}: the line goes round a shape, {got:?}");
            }
        }
    }
}
