//! **Where a split puts a shape**: a shape let go on a connector goes onto a turn of its path, or clear of an end shape, by distances
//! on paper.
//!
//! The drawings are new drawings 12 by 12 in with a 0.375 in space between shapes: two boxes joined by a connector, level between boxes glued by the whole of them, or bent
//! once between connection points (up from the first box, then right to the second). Places and sizes are paper inches, on a page of 1:1 in either set of units and on a
//! page of 1:20.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, Row, Section, Value as Held};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, connector_path};
use serde_json::{Value, json};

use super::connector_split::{added, ends, joined, local_of, number, undo_steps};
use crate::draw::data::hyperlinks::edit_shape;
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;

const PAGES: [Paper; 3] = [Paper { units: "us", k: 1.0 }, Paper { units: "us", k: 20.0 }, Paper { units: "metric", k: 1.0 }];
const US: Paper = PAGES[0];

/// Where a shape waits, clear of every connector, before it is sized or moved.
const PARK: (f64, f64) = (9.0, 2.0);
const BOTH: [By; 2] = [By::Drop, By::Move];

/// A page the bounds are tried on: the units of the new drawing, and how many drawing units a paper inch is.
#[derive(Clone, Copy, Debug)]
struct Paper {
    units: &'static str,
    k: f64,
}

/// The way the shape comes onto the connector.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    Drop,
    Move,
}

/// A shape of `size` let go with its middle at `at` must stand at `want` after the split.
struct Case {
    size: (f64, f64),
    at: (f64, f64),
    want: (f64, f64),
}

/// A case of the 1.5 by 1 in shape.
const fn box_case(at: (f64, f64), want: (f64, f64)) -> Case {
    Case { size: (1.5, 1.0), at, want }
}

/// A case of a shape of `size`.
const fn sized(size: (f64, f64), at: (f64, f64), want: (f64, f64)) -> Case {
    Case { size, at, want }
}

/// A new drawing 12 by 12 paper inches, its space between shapes 0.375 in.
fn blank(paper: Paper) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": paper.units }));
    if paper.k != 1.0 {
        run(&mut s, "page.scale", json!({ "paper": 1.0, "paper_unit": "in", "drawing": paper.k, "drawing_unit": "in" }));
    }
    run(&mut s, "page.size", json!({ "width": 12.0, "height": 12.0 }));
    run(&mut s, "page.spacing", json!({ "horizontal": 0.375, "vertical": 0.375 }));
    s
}

/// Gives shape `id` the size `size` (paper inches).
fn resize(s: &mut Session, paper: Paper, id: u32, size: (f64, f64)) {
    for (cell, length) in [("Width", size.0), ("Height", size.1)] {
        run(s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": cell, "formula": format!("{} in", length * paper.k) }));
    }
}

/// A rectangle 2 by 1 in with its middle at `at`.
fn boxed(s: &mut Session, paper: Paper, at: (f64, f64)) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": at.0, "y": at.1 })));
    resize(s, paper, id, (2.0, 1.0));
    id
}

/// The boxes at (2.25, 6.5) and (`b_x`, 6.5) joined by a connector glued to the whole of each, from the first to the second, or the other way round when `back` →
/// (session, the shape it begins at, the shape it ends at, the connector).
fn level(paper: Paper, b_x: f64, back: bool) -> (Session, u32, u32, u32) {
    let mut s = blank(paper);
    let [a, b] = [2.25, b_x].map(|x| {
        let id = boxed(&mut s, paper, (x, 6.5));
        run(&mut s, "sheet.delete_section", json!({ "id": id, "page": 1, "section": "Connection" }));
        id
    });
    let (from, to) = if back { (b, a) } else { (a, b) };
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to } })));
    let (near, far) = ((3.25, 6.5), (b_x - 1.0, 6.5));
    assert_route(&s, paper, x, &if back { [far, near] } else { [near, far] });
    (s, from, to, x)
}

/// The route of the readings on a bent connector: the box A at (2.25, 2.5) and B at (`b_x`, 9.5), the connector from A's top point to B's left point, up from A and then
/// right → (session, A, B, the connector).
fn bent(paper: Paper, b_x: f64) -> (Session, u32, u32, u32) {
    let mut s = blank(paper);
    let a = boxed(&mut s, paper, (2.25, 2.5));
    let b = boxed(&mut s, paper, (b_x, 9.5));
    let point = |s: &Session, id: u32, pick: fn(&[(u32, f64, f64)]) -> u32| {
        let points: Vec<(u32, f64, f64)> = connection_points(doc(s), 1, id).into_iter().map(|p| (p.index, p.x, p.y)).collect();
        pick(&points)
    };
    let top = point(&s, a, |p| p.iter().max_by(|l, r| l.2.total_cmp(&r.2)).unwrap().0);
    let left = point(&s, b, |p| p.iter().min_by(|l, r| l.1.total_cmp(&r.1)).unwrap().0);
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": a, "point": top }, "to": { "id": b, "point": left } })));
    assert_route(&s, paper, x, &[(2.25, 3.0), (2.25, 9.5), (b_x - 1.0, 9.5)]);
    (s, a, b, x)
}

/// The points of the route of connector `id`, in paper inches, with the points on a straight line between two others left out.
fn route(s: &Session, paper: Paper, id: u32) -> Vec<(f64, f64)> {
    let points: Vec<(f64, f64)> = connector_path(doc(s), 1, id).unwrap().points.iter().map(|p| (p.0 / paper.k, p.1 / paper.k)).collect();
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for p in points {
        if kept.last().is_some_and(|q| (p.0 - q.0).hypot(p.1 - q.1) < 1.0e-6) {
            continue;
        }
        if let [.., before, last] = kept.as_slice() {
            let cross = (last.0 - before.0) * (p.1 - last.1) - (last.1 - before.1) * (p.0 - last.0);
            if cross.abs() < 1.0e-9 {
                kept.pop();
            }
        }
        kept.push(p);
    }
    kept
}

/// Connector `id` runs through `want`.
fn assert_route(s: &Session, paper: Paper, id: u32, want: &[(f64, f64)]) {
    let got = route(s, paper, id);
    let same = got.len() == want.len() && got.iter().zip(want).all(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1) < 1.0e-6);
    assert!(same, "{paper:?}: connector {id} runs {got:?}, not {want:?}");
}

/// Where the middle of shape `id` stands, in paper inches.
fn pin(s: &Session, paper: Paper, id: u32) -> (f64, f64) {
    (number(s, id, "PinX") / paper.k, number(s, id, "PinY") / paper.k)
}

/// Makes a master of a rectangle of `size` from a shape dropped clear of the connector and deleted again → the master's id.
fn master_of(s: &mut Session, paper: Paper, size: (f64, f64)) -> u64 {
    run(s, "page.set_routing", json!({ "split": false }));
    let id = id_of(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": PARK.0, "y": PARK.1 })));
    resize(s, paper, id, size);
    let made = run(s, "master.from_shapes", json!({ "page": 1, "shapes": [id] }));
    run(s, "shape.delete", json!({ "ids": [id] }));
    run(s, "page.set_routing", json!({ "split": true }));
    made["id"].as_u64().unwrap()
}

/// Waits a shape of `size` at (`x`), splitting off meanwhile, so that it can be moved onto the connector.
fn parked(s: &mut Session, paper: Paper, size: (f64, f64), x: f64) -> u32 {
    run(s, "page.set_routing", json!({ "split": false }));
    let id = id_of(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": PARK.1 })));
    resize(s, paper, id, size);
    run(s, "page.set_routing", json!({ "split": true }));
    id
}

/// Lets a shape of `size` go with its middle at `at`, by a drop or by a move → (the shape, the answer, the document and the undo steps before the gesture that split).
fn let_go(s: &mut Session, paper: Paper, size: (f64, f64), at: (f64, f64), by: By) -> (u32, Value, Document, usize) {
    match by {
        By::Drop => {
            let master = master_of(s, paper, size);
            let (before, steps) = (doc(s).clone(), undo_steps(s));
            let answer = run(s, "shape.drop", json!({ "master": master, "stencil": "document", "page": 1, "x": at.0, "y": at.1 }));
            (id_of(&answer), answer, before, steps)
        }
        By::Move => {
            let id = parked(s, paper, size, PARK.0);
            let (before, steps) = (doc(s).clone(), undo_steps(s));
            let answer = run(s, "shape.move", json!({ "ids": [id], "dx": at.0 - PARK.0, "dy": at.1 - PARK.1 }));
            (id, answer, before, steps)
        }
    }
}

/// What is wrong after one case on the drawing `(session, from, to, connector)`: the split, where C stands, the glue, the corners and the lengths of the parts, the one undo
/// step and what one Undo gives back. The corners are counted where C stands on a turn or the connector had none: off a turn of a bent route the router picks the side of C
/// that a part leaves by, and that side may add a corner.
fn faults((mut s, from, to, x): (Session, u32, u32, u32), paper: Paper, case: &Case, by: By, words: &str) -> Vec<String> {
    let old = route(&s, paper, x);
    let old_corners = old.len().saturating_sub(2);
    let turns = old.get(1..old.len().saturating_sub(1)).unwrap_or_default();
    let counted = old_corners == 0 || turns.iter().any(|t| (t.0 - case.want.0).hypot(t.1 - case.want.1) < 1.0e-6);
    let (c, answer, before, steps) = let_go(&mut s, paper, case.size, case.at, by);
    let mut wrong = Vec::new();
    if answer["split"]["cut"] != x {
        wrong.push(format!("{words}: no split: {answer}"));
        return wrong;
    }
    let second = added(&answer);
    let stands = pin(&s, paper, c);
    if (stands.0 - case.want.0).hypot(stands.1 - case.want.1) > 1.0e-6 {
        wrong.push(format!("{words}: stands at {stands:?}, not {:?}", case.want));
    }
    let size = (number(&s, c, "Width") / paper.k, number(&s, c, "Height") / paper.k);
    if (size.0 - case.size.0).abs() > 1.0e-6 || (size.1 - case.size.1).abs() > 1.0e-6 {
        wrong.push(format!("{words}: is {size:?}, not {:?}", case.size));
    }
    if (ends(&s, x), ends(&s, second)) != ((Some(from), Some(c)), (Some(c), Some(to))) {
        wrong.push(format!("{words}: the parts are not glued from the first shape to C and from C to the last"));
    }
    for part in [x, second] {
        let run_of = route(&s, paper, part);
        let length: f64 = run_of.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        if (counted && run_of.len().saturating_sub(2) > old_corners) || length < 1.0e-6 {
            wrong.push(format!("{words}: part {part} runs {run_of:?}, more than {old_corners} corners or no length"));
        }
    }
    if undo_steps(&s) != steps + 1 {
        wrong.push(format!("{words}: not one undo step"));
    }
    run(&mut s, "edit.undo", json!({}));
    if doc(&s).pages != before.pages || joined(&s) != vec![(from, to, x)] {
        wrong.push(format!("{words}: one Undo does not give back the drawing"));
    }
    wrong
}

/// Runs every case on the drawing `made` makes, on each page, by a drop and by a move, and fails naming all that are wrong.
fn check(made: impl Fn(Paper) -> (Session, u32, u32, u32), cases: &[Case]) {
    let mut wrong = Vec::new();
    for paper in PAGES {
        for by in BOTH {
            for case in cases {
                let words = format!("{paper:?}, by {by:?}, C {:?} let go at {:?}", case.size, case.at);
                wrong.extend(faults(made(paper), paper, case, by, &words));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// On a level line: a gap of 1.5 in to the first shape is near and one of 1.6 in is not, for a shape of any size, and on any page.
#[test]
fn a_shape_within_the_bound_of_the_first_shape_is_moved_the_avenue_from_it() {
    check(
        |paper| level(paper, 10.25, false),
        &[
            // A's right side is at 3.25: the left side 1.5 in and 1.6 in from it.
            box_case((5.5, 6.5), (4.375, 6.5)),
            box_case((5.6, 6.5), (5.6, 6.5)),
            sized((0.5, 0.5), (4.5, 6.5), (3.875, 6.5)),
            sized((0.5, 0.5), (5.1, 6.5), (5.1, 6.5)),
        ],
    );
}

/// Near the shape the connector ends at, and a connector drawn the other way: a shape near either end shape is put the avenue from it.
#[test]
fn a_shape_near_either_end_shape_is_moved_the_avenue_from_that_shape() {
    // B's left side is at 9.25: the right side 1.0 in and 0.2 in from it.
    check(|paper| level(paper, 10.25, false), &[box_case((7.5, 6.5), (8.125, 6.5)), box_case((8.3, 6.5), (8.125, 6.5))]);
    check(|paper| level(paper, 10.25, true), &[box_case((4.2, 6.5), (4.375, 6.5)), box_case((8.3, 6.5), (8.125, 6.5))]);
}

/// Both end shapes near: the nearer counts, at one distance the begin's; with no room for the avenue on either side the shape stays and the split goes on.
#[test]
fn of_two_near_end_shapes_the_nearer_counts_and_with_no_room_the_shape_stays() {
    check(
        |paper| level(paper, 7.0, false),
        &[
            // A's right side at 3.25, B's left side at 6.0: gaps 0.15 and 1.1; 1.2 and 0.05; 0.625 and 0.625.
            box_case((4.15, 6.5), (4.375, 6.5)),
            box_case((5.2, 6.5), (4.875, 6.5)),
            box_case((4.625, 6.5), (4.375, 6.5)),
        ],
    );
    // B's left side at 5.0: 0.375 in from either end would carry the 1.5 in shape past the other.
    check(
        |paper| level(paper, 6.0, false),
        &[box_case((4.1, 6.5), (4.1, 6.5)), box_case((4.15, 6.5), (4.15, 6.5)), box_case((4.125, 6.5), (4.125, 6.5))],
    );
}

/// On a bent connector: a middle under 1.0625 in from a turn, along its leg, goes onto the turn, whatever the shape's size, and the turn comes before an end shape.
#[test]
fn a_shape_near_a_turn_goes_onto_the_turn() {
    check(
        |paper| bent(paper, 6.5),
        &[
            box_case((2.25, 8.5), (2.25, 9.5)),
            box_case((2.25, 6.0), (2.25, 6.0)),
            box_case((2.25, 8.25), (2.25, 8.25)),
            box_case((2.25, 8.0), (2.25, 8.0)),
            box_case((2.25, 7.75), (2.25, 7.75)),
            box_case((2.25, 8.375), (2.25, 8.375)),
            box_case((3.25, 9.5), (2.25, 9.5)),
            // Near B and not near the turn.
            box_case((3.75, 9.5), (4.375, 9.5)),
            sized((1.5, 0.5), (2.25, 8.5), (2.25, 9.5)),
            sized((1.5, 2.0), (2.25, 8.0), (2.25, 8.0)),
        ],
    );
    // B's left side at 4.5: a shape 1 in from the turn and 0.5 in from B goes to the turn.
    check(|paper| bent(paper, 5.5), &[box_case((3.25, 9.5), (2.25, 9.5))]);
}

/// Only an end shape that the leg itself touches is looked at: on the last leg of a bent connector the first shape is not, though its span along the leg is near.
#[test]
fn an_end_shape_that_the_leg_does_not_touch_is_not_looked_at() {
    // B's left side at 6.5: the shape, 0.75 to 1.5 in from A's span along x, is 2.0 in from B.
    check(|paper| bent(paper, 7.5), &[box_case((3.75, 9.5), (3.75, 9.5))]);
}

/// A move onto a turn is not made where the shape would then hold an end of the connector: a part of the split would have no length.
#[test]
fn a_shape_is_not_taken_to_a_turn_where_it_would_hold_an_end_of_the_connector() {
    check(|paper| bent(paper, 3.9), &[box_case((2.25, 8.75), (2.25, 8.75))]);
}

/// A lock on an axis holds the shape on that axis: at a turn and near an end shape.
#[test]
fn a_shape_locked_along_the_leg_is_not_moved_along_it_and_one_undo_gives_back_the_drawing() {
    let cases = [(None, (3.25, 9.5)), (Some(10.25), (5.25, 6.5))];
    for (line_to, place) in cases {
        let (mut s, from, to, x) = match line_to {
            Some(b_x) => level(US, b_x, false),
            None => bent(US, 6.5),
        };
        let c = parked(&mut s, US, (1.5, 1.0), place.0);
        run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "LockMoveX", "formula": "1" }));
        let (before, steps) = (doc(&s).clone(), undo_steps(&s));
        let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": place.1 - PARK.1 }));
        assert_eq!(answer["split"]["cut"], x, "{answer}");
        assert_eq!((ends(&s, x), ends(&s, added(&answer))), ((Some(from), Some(c)), (Some(c), Some(to))), "{answer}");
        assert!((pin(&s, US, c).0 - place.0).abs() < 1.0e-6 && (pin(&s, US, c).1 - place.1).abs() < 1.0e-6, "{:?}", pin(&s, US, c));
        assert_eq!(undo_steps(&s), steps + 1);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s).pages, before.pages);
    }
}

/// Gives connector `id`, a free line from `from` to `to`, one `ArcTo` row that bows by `bow` inches from the line between them.
fn arc_route(s: &mut Session, id: u32, from: (f64, f64), to: (f64, f64), bow: f64) {
    let held = |v: f64| Cell::constant(Held::from_text(&v.to_string())).with_unit("IN");
    let (first, last) = (local_of(s, id, from), local_of(s, id, to));
    let row = |ix: u32, kind: &str, at: (f64, f64), a: Option<f64>| {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
        row.cells.insert("X".into(), held(at.0));
        row.cells.insert("Y".into(), held(at.1));
        if let Some(a) = a {
            row.cells.insert("A".into(), held(a));
        }
        Arc::new(row)
    };
    edit_shape(s, id, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|section| section.name.as_str() != "Geometry");
        let mut geometry = Section::new("Geometry", Some(0));
        geometry.rows.push(row(1, "MoveTo", first, None));
        geometry.rows.push(row(2, "ArcTo", last, Some(bow)));
        sheet.sections.push(Arc::new(geometry));
    });
}

/// A curve is no path of lines: the shape let go on the line between the ends of a bowed connector splits it and stays where it was let go.
#[test]
fn a_shape_on_a_curved_connector_is_not_placed() {
    let mut s = blank(US);
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "x": 1.0, "y": 4.0 }, "to": { "x": 7.0, "y": 4.0 } })));
    arc_route(&mut s, x, (1.0, 4.0), (7.0, 4.0), 1.0);
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 4.1 }));
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    let c = id_of(&answer);
    assert!((pin(&s, US, c).1 - 4.1).abs() < 1.0e-6, "{:?}", pin(&s, US, c));
}
