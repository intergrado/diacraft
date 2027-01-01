//! **Where a line between two sides that do not face each other stands**: it goes round one of its two shapes, and the leg between its turn to one side and its turn to the other is
//! upright beside the begin's shape or level beside the end's. Where the boxes overlap along the leg the shape that the line goes round says it. The table of the rule is with the unit tests.

use serde_json::{Value, json};

use super::flow_turns::{assert_none, drawing, joined, off, point};
use super::turns::{A, BOTTOM, LEFT, RIGHT, SIZE, TOP, blank, boxed};
use crate::run;

/// How far a line turns out of a shape on a page with 0.25 in between shapes: half of that, and the least step where the page has a color scheme.
const TURNS: [(u32, f64); 2] = [(0, 0.125), (59, 0.176)];

/// A is 4 to 5 across and 5.625 to 6.375 up.
const CASES: [Case; 8] = [
    Case {
        what: "round the first, an upright leg",
        points: (TOP, LEFT),
        b: (8.0, 3.5),
        path: |t| vec![(4.5, 6.375), (4.5, 6.375 + t), (5.0 + t, 6.375 + t), (5.0 + t, 3.5), (7.5, 3.5)],
    },
    Case {
        what: "round the second, an upright leg",
        points: (RIGHT, TOP),
        b: (8.0, 8.5),
        path: |t| vec![(5.0, 6.0), (5.0 + t, 6.0), (5.0 + t, 8.875 + t), (8.0, 8.875 + t), (8.0, 8.875)],
    },
    Case {
        what: "round the first, a level leg",
        points: (LEFT, BOTTOM),
        b: (8.0, 8.5),
        path: |t| vec![(4.0, 6.0), (4.0 - t, 6.0), (4.0 - t, 8.125 - t), (8.0, 8.125 - t), (8.0, 8.125)],
    },
    Case {
        what: "round the second, a level leg",
        points: (TOP, RIGHT),
        b: (8.0, 8.5),
        path: |t| vec![(4.5, 6.375), (4.5, 8.125 - t), (8.5 + t, 8.125 - t), (8.5 + t, 8.5), (8.5, 8.5)],
    },
    Case {
        what: "round the first, an upright leg beside boxes that overlap",
        points: (TOP, LEFT),
        b: (8.0, 5.8),
        path: |t| vec![(4.5, 6.375), (4.5, 6.375 + t), (5.0 + t, 6.375 + t), (5.0 + t, 5.8), (7.5, 5.8)],
    },
    Case {
        what: "round the second, an upright leg beside boxes that overlap",
        points: (RIGHT, TOP),
        b: (8.0, 6.2),
        path: |t| vec![(5.0, 6.0), (7.5 - t, 6.0), (7.5 - t, 6.575 + t), (8.0, 6.575 + t), (8.0, 6.575)],
    },
    Case {
        what: "round the first, a level leg beside boxes that overlap",
        points: (LEFT, BOTTOM),
        b: (4.7, 8.5),
        path: |t| vec![(4.0, 6.0), (4.0 - t, 6.0), (4.0 - t, 6.375 + t), (4.7, 6.375 + t), (4.7, 8.125)],
    },
    Case {
        what: "three turns round the first, an upright leg beside boxes that overlap",
        points: (LEFT, LEFT),
        b: (8.0, 6.1),
        path: |t| vec![(4.0, 6.0), (4.0 - t, 6.0), (4.0 - t, 6.375 + t), (7.5 - t, 6.375 + t), (7.5 - t, 6.1), (7.5, 6.1)],
    },
];

/// The places of a line from box A to a box of its size at `b`: which points it joins, and its corners for a turn of `t`.
struct Case {
    what: &'static str,
    points: (u32, u32),
    b: P,
    path: fn(f64) -> Vec<P>,
}

type P = (f64, f64);

/// What is wrong with the line of `case` on a page of `style` and the color scheme `scheme`, `b` and its shape made first where `is_second_first`.
fn wrong_on(case: &Case, style: &Value, (scheme, turn): (u32, f64), is_second_first: bool) -> Option<String> {
    let mut s = drawing(style.clone());
    run(&mut s, "page.set_routing", json!({"between_shapes": {"x": 0.25, "y": 0.25}}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "ColorSchemeIndex", "formula": scheme.to_string()}));
    let (a, b) = if is_second_first {
        let b = boxed(&mut s, case.b, SIZE);
        (boxed(&mut s, A, SIZE), b)
    } else {
        (boxed(&mut s, A, SIZE), boxed(&mut s, case.b, SIZE))
    };
    let line = joined(&mut s, point(a, case.points.0), point(b, case.points.1));
    off(&format!("{}, {style}, scheme {scheme}, the second made first: {is_second_first}", case.what), &mut s, line, &(case.path)(turn))
}

#[test]
fn a_line_round_one_shape_stands_beside_the_shape_of_the_rule_whichever_was_made_first() {
    let mut network = blank();
    network["style"] = json!("network");
    let mut wrong = Vec::new();
    for case in &CASES {
        for style in [blank(), network.clone()] {
            for turn in TURNS {
                wrong.extend([false, true].map(|is_second_first| wrong_on(case, &style, turn, is_second_first)));
            }
        }
    }
    assert_none(wrong);
}

/// The leg goes with its shape: it is routed anew when a shape moves, and beside the begin's shape again.
#[test]
fn the_leg_is_beside_the_same_shape_after_a_move() {
    let mut s = drawing(blank());
    let (a, b) = (boxed(&mut s, A, SIZE), boxed(&mut s, (8.0, 3.5), SIZE));
    let line = joined(&mut s, point(a, TOP), point(b, LEFT));
    let at = |t: f64, y: f64| [(4.5, 6.375), (4.5, 6.375 + t), (5.0 + t, 6.375 + t), (5.0 + t, y), (7.5, y)];
    let made = off("made", &mut s, line, &at(0.1875, 3.5));
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": -0.5}));
    assert_none([made, off("moved", &mut s, line, &at(0.1875, 3.0))]);
}
