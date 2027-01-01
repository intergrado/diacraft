use serde_json::{Value, json};

use super::*;
use crate::Session;

const PAGE: u32 = 1;

fn run(s: &mut Session, command: &str, params: Value) -> u32 {
    let answer = s.execute(command, &params).unwrap_or_else(|e| panic!("`{command}` failed: {e}"));
    answer["id"].as_u64().and_then(|id| u32::try_from(id).ok()).unwrap_or(0)
}

/// Three boxes in a row, the first joined to the second and the second to the third, and a connector from the third to nothing: the boxes and the connectors.
fn row() -> (Session, [u32; 3], [u32; 3]) {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    let mut boxed = |x: f64| run(&mut s, "shape.draw", json!({"page": PAGE, "tool": "rectangle", "points": [[x - 0.5, 4.5], [x + 0.5, 5.5]]}));
    let boxes = [boxed(1.5), boxed(4.0), boxed(6.5)];
    let mut joined = |from: Value, to: Value| run(&mut s, "connector.add", json!({"page": PAGE, "from": from, "to": to}));
    let lines = [
        joined(json!({"id": boxes[0]}), json!({"id": boxes[1]})),
        joined(json!({"id": boxes[1]}), json!({"id": boxes[2]})),
        joined(json!({"id": boxes[2]}), json!({"x": 6.5, "y": 1.0})),
    ];
    (s, boxes, lines)
}

fn of(s: &Session, ids: &[u32]) -> DraggedConnectors {
    dragged_connectors(s.document().unwrap(), PAGE, ids)
}

#[test]
fn a_connector_goes_along_with_both_its_shapes_and_is_pulled_by_one() {
    let (s, [a, b, c], [ab, bc, free]) = row();
    assert_eq!(of(&s, &[a]), DraggedConnectors { along: vec![], pulled: vec![(ab, [Some(a), None])] });
    assert_eq!(of(&s, &[b]), DraggedConnectors { along: vec![], pulled: vec![(ab, [None, Some(b)]), (bc, [Some(b), None])] });
    assert_eq!(of(&s, &[a, b]), DraggedConnectors { along: vec![(ab, [a, b])], pulled: vec![(bc, [Some(b), None])] });
    assert_eq!(of(&s, &[c]).pulled, [(bc, [None, Some(c)]), (free, [Some(c), None])], "the free end stays where it is");
    assert_eq!(of(&s, &[c, free]).pulled, [(bc, [None, Some(c)])], "a connector that is dragged itself is no other's");
    assert_eq!((of(&s, &[]), dragged_connectors(s.document().unwrap(), 9, &[a])), Default::default());
}

#[test]
fn a_connector_glued_to_a_member_goes_with_its_group() {
    let (mut s, [a, b, c], [ab, bc, _]) = row();
    let group = run(&mut s, "shape.group", json!({"page": PAGE, "ids": [b, c]}));
    let DraggedConnectors { along, pulled } = of(&s, &[group]);
    assert!(pulled.contains(&(ab, [None, Some(group)])), "{pulled:?}");
    assert!(shapes_inside(s.document().unwrap(), PAGE, &[group]) >= 3, "the group and its two members");
    assert_eq!(shapes_inside(s.document().unwrap(), PAGE, &[a]), 1);
    assert!(along.is_empty() || along == [(bc, [group, group])], "the connector between the two is in the group, or goes along with it: {along:?}");
    assert_eq!(of(&s, &[a, group]).along.first(), Some(&(ab, [a, group])));
}

#[test]
fn the_paths_are_those_that_the_move_makes_and_the_drawing_stays() {
    let (mut s, [_, b, _], [ab, bc, _]) = row();
    let before = s.document().unwrap().clone();
    let paths = dragged_paths(&before, PAGE, &[b], (0.5, -2.0), &[ab, bc]);
    assert_eq!(connector_path(s.document().unwrap(), PAGE, ab), connector_path(&before, PAGE, ab), "nothing moved");
    run(&mut s, "shape.move", json!({"page": PAGE, "ids": [b], "dx": 0.5, "dy": -2.0}));
    let after = |id| resting_path(s.document().unwrap(), PAGE, id).unwrap();
    assert_eq!(paths, [(ab, after(ab)), (bc, after(bc))]);
    assert_ne!(after(ab), resting_path(&before, PAGE, ab).unwrap());
    assert_eq!(dragged_paths(&before, PAGE, &[4_000], (1.0, 0.0), &[ab]), [], "a move that is refused has no paths");
}

#[test]
fn the_line_between_two_free_places_is_the_one_that_a_connector_draws_there() {
    let near = |a: &[P], b: &[P]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6);
    let place = |(x, y): P| json!({"x": x, "y": y});
    // A page with a color scheme and one without: a nearly level line has its short leg first on the one.
    for (scale, scheme) in [(1, "0"), (4, "0"), (1, "59"), (4, "59")] {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({"units": "us"}));
        run(&mut s, "sheet.set_cell", json!({"page": PAGE, "cell": "ColorSchemeIndex", "formula": scheme}));
        run(&mut s, "page.scale", json!({"paper": 1, "drawing": scale, "paper_unit": "in", "drawing_unit": "in"}));
        for (b, e) in
            [((2.0, 6.0), (5.0, 6.0)), ((2.0, 6.0), (2.0, 3.0)), ((2.0, 6.0), (2.4, 6.0)), ((2.0, 6.0), (5.0, 6.1)), ((5.0, 3.0), (2.0, 6.0))]
        {
            let shown = free_line(s.document().unwrap(), PAGE, None, [b, e]).unwrap();
            let line = run(&mut s, "connector.add", json!({"page": PAGE, "from": place(b), "to": place(e)}));
            let drawn = resting_path(s.document().unwrap(), PAGE, line).unwrap().points;
            assert!(near(&shown, &drawn), "scheme {scheme}, at 1 to {scale}, from {b:?} to {e:?}: {shown:?}, drawn {drawn:?}");
            // An end of it dragged elsewhere.
            let shown = free_line(s.document().unwrap(), PAGE, Some((line, Which::End)), [b, (6.0, 7.0)]).unwrap();
            run(&mut s, "connector.reconnect", json!({"page": PAGE, "id": line, "end": "end", "target": place((6.0, 7.0))}));
            let drawn = resting_path(s.document().unwrap(), PAGE, line).unwrap().points;
            assert!(near(&shown, &drawn), "scheme {scheme}, at 1 to {scale}, dragged from {e:?}: {shown:?}, drawn {drawn:?}");
        }
    }
}

#[test]
fn a_line_that_another_rule_draws_is_not_told() {
    let (mut s, _, [glued, _, half_free]) = row();
    let ends = [(1.0, 9.0), (4.0, 9.0)];
    let told = |s: &Session, of: Option<(u32, Which)>| free_line(s.document().unwrap(), PAGE, of, ends).is_some();
    assert!(told(&s, None));
    assert!(told(&s, Some((half_free, Which::Begin))), "its other end is free");
    assert!(!told(&s, Some((half_free, Which::End))), "its other end is on a shape");
    assert!(!told(&s, Some((glued, Which::Begin))));
    // A line that no connector is, a shape that is not there, and one whose path was edited by hand.
    let drawn = run(&mut s, "shape.draw", json!({"page": PAGE, "tool": "line", "points": [[1.0, 8.0], [3.0, 8.0]]}));
    assert!(!told(&s, Some((drawn, Which::End))));
    assert!(!told(&s, Some((99, Which::End))));
    run(&mut s, "sheet.set_cell", json!({"page": PAGE, "id": half_free, "cell": "ConFixedCode", "formula": "3"}));
    assert!(!told(&s, Some((half_free, Which::Begin))));
    // A curve is told as it is drawn, and a page of another style goes by its style.
    run(&mut s, "page.set_routing", json!({"appearance": "curved"}));
    assert!(free_line(s.document().unwrap(), PAGE, None, ends).unwrap().len() > 4);
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    assert!(!told(&s, None));
}

/// A new drawing in `units` drawn 1 to `scale`, its page of color scheme `scheme` and routed by `routing`.
fn page_drawn(units: &str, scale: u32, scheme: &str, routing: Value) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    run(&mut s, "page.auto_size", json!({"on": false}));
    if scale > 1 {
        run(&mut s, "page.scale", json!({"paper": 1, "drawing": scale, "paper_unit": "in", "drawing_unit": "in"}));
    }
    run(&mut s, "page.set_routing", routing);
    run(&mut s, "sheet.set_cell", json!({"page": PAGE, "cell": "ColorSchemeIndex", "formula": scheme}));
    s
}

/// Asserts that the line told for `ends` is the one that connector `line` has now, and gives back how many corners it has.
#[track_caller]
fn assert_drawn(s: &Session, line: u32, shown: Option<Vec<P>>, what: &str) -> usize {
    let drawn = resting_path(s.document().unwrap(), PAGE, line).unwrap().points;
    let shown = shown.unwrap_or_else(|| panic!("{what}: no line is told, and {drawn:?} is drawn"));
    let is_same = shown.len() == drawn.len() && shown.iter().zip(&drawn).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6);
    assert!(is_same, "{what}: {shown:?}, drawn {drawn:?}");
    drawn.len()
}

#[test]
fn the_line_told_is_the_one_drawn_in_both_units_at_every_scale_and_with_either_end_dragged() {
    // Level, upright, nearly so, short and long, and at the limits: 0.625 in long and two thirds of 0.176 in off.
    let offs = [
        (3.0, 0.0),
        (-3.0, 0.0),
        (0.0, -3.0),
        (0.625, 0.0),
        (0.4, 0.0),
        (0.0, 0.7),
        (3.0, 0.176 / 1.5),
        (3.0, 0.117),
        (-0.12, 2.0),
        (1.1, 0.625),
        (1.1, 0.9),
        (0.3, 0.2),
    ];
    let routings = [json!({"split": false}), json!({"split": false, "between_shapes": {"x": 0.6, "y": 0.3}, "shape_size": {"x": 0.25, "y": 0.5}})];
    let place = |(x, y): P| json!({"x": x, "y": y});
    let mut corners = [0_u32; 5];
    let drawings =
        ["us", "metric"].into_iter().flat_map(|units| [(1, "59"), (4, "0"), (4, "59"), (100, "59")].map(|(scale, scheme)| (units, scale, scheme)));
    for ((units, scale, scheme), routing) in drawings.flat_map(|drawing| routings.iter().map(move |routing| (drawing, routing.clone()))) {
        let mut s = page_drawn(units, scale, scheme, routing);
        let b = (4.0, 6.0);
        let mut last: Option<(u32, P)> = None;
        for off in offs {
            let e = (b.0 + off.0, b.1 + off.1);
            let what = format!("{units}, 1 to {scale}, scheme {scheme}, from {b:?} to {e:?}");
            let shown = free_line(s.document().unwrap(), PAGE, None, [b, e]);
            let line = run(&mut s, "connector.add", json!({"page": PAGE, "from": place(b), "to": place(e)}));
            corners[assert_drawn(&s, line, shown, &what)] += 1;
            // One line has its end dragged from place to place, and then its begin there and back.
            if let Some((dragged, _)) = last {
                let shown = free_line(s.document().unwrap(), PAGE, Some((dragged, Which::End)), [b, e]);
                run(&mut s, "connector.reconnect", json!({"page": PAGE, "id": dragged, "end": "end", "target": place(e)}));
                assert_drawn(&s, dragged, shown, &format!("{what}, its end dragged"));
                let from = (e.0 + off.0, e.1 + off.1);
                let shown = free_line(s.document().unwrap(), PAGE, Some((dragged, Which::Begin)), [from, e]);
                run(&mut s, "connector.reconnect", json!({"page": PAGE, "id": dragged, "end": "begin", "target": place(from)}));
                assert_drawn(&s, dragged, shown, &format!("{what}, its begin dragged"));
                run(&mut s, "connector.reconnect", json!({"page": PAGE, "id": dragged, "end": "begin", "target": place(b)}));
            }
            last = last.or(Some((line, e)));
        }
    }
    assert!(corners[2] > 10 && corners[3] > 50 && corners[4] > 20, "{corners:?}");
}

#[test]
fn a_line_with_an_end_on_a_guide_is_told_as_it_is_drawn() {
    let mut s = page_drawn("us", 1, "0", json!({"split": false}));
    let level = run(&mut s, "guide.add", json!({"page": PAGE, "orientation": "horizontal", "at": 6.0}));
    let on_it = |x: f64| json!({"guides": [level], "x": x, "y": 6.0});
    let line = run(&mut s, "connector.add", json!({"page": PAGE, "from": {"x": 2.0, "y": 7.0}, "to": {"x": 4.0, "y": 7.0}}));
    run(&mut s, "connector.reconnect", json!({"page": PAGE, "id": line, "end": "begin", "target": on_it(2.0)}));
    assert!(
        s.document().unwrap().page(PAGE).unwrap().connects.iter().any(|row| row.from_sheet == line && row.to_sheet == level),
        "the guide holds the begin"
    );
    let shown = free_line(s.document().unwrap(), PAGE, Some((line, Which::End)), [(2.0, 6.0), (5.0, 6.0)]);
    run(&mut s, "connector.reconnect", json!({"page": PAGE, "id": line, "end": "end", "target": on_it(5.0)}));
    assert_eq!(assert_drawn(&s, line, shown, "along the guide"), 4);
}
