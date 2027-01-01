//! A shape that lands on the slanted leg of a tree's line: the line goes round it in the step of the edit, as one with a level or an upright leg does. A shape beside the
//! line, in the box of the leg, asks nothing, and a line that goes round no shape stays through it.

use diacraft_engine::Session;
use diacraft_engine::test_support::edit_caps;
use serde_json::{Value, json};

use super::enters;
use crate::draw::shapes::edit::{doc, id_of, route};
use crate::{blank_session, check_session, run};

/// The line from the box above to the box below, and the line round a shape on it.
const SLANT: [P; 2] = [(3.0, 7.7), (5.0, 6.3)];
const ROUND: [P; 3] = [(3.0, 7.7), (3.0, 6.0), (4.5, 6.0)];

type P = (f64, f64);

/// Draws the rectangle from `(x0, y0)` to `(x1, y1)`.
fn draw(s: &mut Session, [x0, y0, x1, y1]: [f64; 4]) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x0, y0], [x1, y1]]})))
}

/// A tree's page that splits no line: a box, one below it to the right, and the line between the wholes of the two, one slanted leg. → the box below, and the line.
fn tree() -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "page.set_routing", json!({"style": "tree", "direction": "top_to_bottom", "split": false}));
    let above = draw(&mut s, [2.5, 7.7, 3.5, 8.3]);
    let below = draw(&mut s, [4.5, 5.7, 5.5, 6.3]);
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": above}, "to": {"id": below}})));
    follows(&s, line, &SLANT, "between two boxes with nothing between them");
    (s, below, line)
}

/// A box of 0.4 by 0.2 in that lines go round, with its middle at (7, 3), clear of the line.
fn wall(s: &mut Session) -> u32 {
    let id = draw(s, [6.8, 2.9, 7.2, 3.1]);
    run(s, "shape.set_behavior", json!({"ids": [id], "placement": "route_around"}));
    id
}

/// Moves the wall from where it is drawn, so that its middle is at (`x`, `y`).
fn put(s: &mut Session, wall: u32, (x, y): P) -> Value {
    run(s, "shape.move", json!({"ids": [wall], "dx": x - 7.0, "dy": y - 3.0}))
}

fn follows(s: &Session, line: u32, want: &[P], when: &str) {
    let got = route(doc(s), line);
    let near = |a: P, b: P| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| near(*a, *b)), "{when}: {got:?} and not {want:?}");
}

/// Dropped, moved and pasted: the line goes round the shape in the one step that brings it, and Undo gives both back.
#[test]
fn a_shape_that_lands_on_a_slanted_leg_sends_the_line_round_it_in_the_same_step() {
    let on_it = (4.0, 7.0);
    for way in ["dropped", "moved", "pasted"] {
        let (mut s, _, line) = tree();
        let wall = (way != "dropped").then(|| wall(&mut s));
        if way == "pasted" {
            run(&mut s, "edit.copy", json!({"ids": [wall]}));
        }
        let steps = crate::snapshot(&s).undo_steps;
        match (way, wall) {
            ("moved", Some(wall)) => put(&mut s, wall, on_it),
            ("pasted", _) => run(&mut s, "edit.paste", json!({"page": 1, "x": on_it.0, "y": on_it.1})),
            // A Process, whose master says that lines go round it.
            _ => run(&mut s, "shape.drop", json!({"master": "process", "stencil": "flowchart", "page": 1, "x": on_it.0, "y": on_it.1})),
        };
        follows(&s, line, &ROUND, way);
        assert_eq!(crate::snapshot(&s).undo_steps, steps + 1, "{way}: one step");
        assert_eq!(check_session(&s), Ok(()), "{way}");
        run(&mut s, "edit.undo", json!({}));
        follows(&s, line, &SLANT, &format!("{way}, and undone"));
    }
}

/// The wall is in the box of the leg, on either side of the line, and not on it: the line is as it was, and is there again when it is routed.
#[test]
fn a_shape_beside_a_slanted_leg_leaves_the_line_as_it_is() {
    for beside in [(3.4, 6.7), (4.6, 7.3)] {
        let (mut s, _, line) = tree();
        let wall = wall(&mut s);
        put(&mut s, wall, beside);
        follows(&s, line, &SLANT, &format!("the wall at {beside:?}"));
        run(&mut s, "connector.reset", json!({"ids": [line]}));
        follows(&s, line, &SLANT, &format!("the wall at {beside:?}, and the line routed"));
    }
}

/// The wall lands on the line and goes away again: the line, routed next for a move of the box below, is one slanted leg again.
#[test]
fn a_line_is_one_slanted_leg_again_when_it_is_routed_after_the_shape_left_it() {
    let (mut s, below, line) = tree();
    let wall = wall(&mut s);
    put(&mut s, wall, (4.0, 7.0));
    follows(&s, line, &ROUND, "the wall on the line");
    run(&mut s, "shape.move", json!({"ids": [wall], "dx": 3.0, "dy": -4.0}));
    run(&mut s, "shape.move", json!({"ids": [below], "dx": 0.5, "dy": 0.0}));
    follows(&s, line, &[SLANT[0], (5.5, 6.3)], "the wall away, and the box below moved");
}

/// A line set to reroute never or on crossover, one from center to center and one drawn with the Line tool stay as they are, straight through the shape.
#[test]
fn a_slanted_line_that_goes_round_no_shape_stays_through_the_one_that_lands_on_it() {
    let (never, on_crossover) = (json!({"mode": "never"}), json!({"mode": "on_crossover"}));
    let kinds = [
        ("connector.reroute", never),
        ("connector.reroute", on_crossover),
        ("connector.style", json!({"style": "straight"})),
        ("drawn", json!(null)),
    ];
    for (command, mut params) in kinds {
        let (mut s, _, mut line) = tree();
        if command == "drawn" {
            run(&mut s, "shape.delete", json!({"ids": [line]}));
            line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [SLANT[0], SLANT[1]]})));
        } else {
            params["ids"] = json!([line]);
            run(&mut s, command, params.clone());
        }
        let before = route(doc(&s), line);
        assert_eq!(before.len(), 2, "{command} {params}: one slanted leg, {before:?}");
        let wall = wall(&mut s);
        put(&mut s, wall, (4.0, 7.0));
        assert!(enters(&before, [3.8, 6.9, 4.2, 7.1]).is_some(), "{command} {params}: the wall is on the line");
        assert_eq!(route(doc(&s), line), before, "{command} {params}");
    }
}

/// Two lines lie one on the other, and the edit may route one: the first goes round the wall, and the other stays and is said.
#[test]
fn the_lines_a_shape_lands_on_are_routed_within_the_tries_of_the_edit() {
    let (mut s, below, line) = tree();
    let second = id_of(&run(&mut s, "connector.add", json!({"from": {"id": below - 1}, "to": {"id": below}})));
    follows(&s, second, &SLANT, "the second line");
    let wall = wall(&mut s);
    edit_caps::lower_tries(1);
    let answer = put(&mut s, wall, (4.0, 7.0));
    follows(&s, line, &ROUND, "the first line");
    follows(&s, second, &SLANT, "the second line, past the tries of the edit");
    let left = answer["groups_left"].as_array().cloned().unwrap_or_default();
    assert_eq!(left.iter().map(|l| (l["kind"].clone(), l["id"].clone())).collect::<Vec<_>>(), [(json!("connector"), json!(second))], "{answer}");
}
