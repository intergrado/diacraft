//! When the shape between two others goes, one connector leads on from the first to the last, by Delete and by Cut.

use std::sync::Arc;

use diacraft_doc::{Connect, Connects, Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::text_view;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, assert_box, boxed, members};
use crate::draw::container::lanes::swimlane::cell_text;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-6;

/// Rectangles of 1 by 1 with their middles at (2, 6), (5, 6), (8, 6) and (11, 6).
fn boxes<const N: usize>() -> (Session, [u32; N]) {
    let mut s = blank_session();
    let mut x = -1.0;
    let ids = [(); N].map(|()| {
        x += 3.0;
        let id = drop_shape(&mut s, "rectangle", x, 6.0);
        run(&mut s, "shape.resize", json!({"id": id, "x": x - 0.5, "y": 5.5, "width": 1.0, "height": 1.0}));
        id
    });
    (s, ids)
}

/// A connector from the right point of `a` to the left point of `b`.
fn connect(s: &mut Session, a: u32, b: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"id": a, "point": 1}, "to": {"id": b, "point": 3}})))
}

/// A, B and C with connector 1 from A to B saying `yes` and connector 2 from B to C. → the session, `[a, b, c]` and `[one, two]`.
fn row() -> (Session, [u32; 3], [u32; 2]) {
    let (mut s, [a, b, c]) = boxes();
    let one = connect(&mut s, a, b);
    let two = connect(&mut s, b, c);
    run(&mut s, "shape.set_text", json!({"id": one, "text": "yes"}));
    (s, [a, b, c], [one, two])
}

fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn glued(d: &Document, id: u32) -> Vec<u32> {
    let mut to: Vec<u32> = d.page(1).unwrap().connects.iter().filter(|row| row.from_sheet == id).map(|row| row.to_sheet).collect();
    to.sort_unstable();
    to
}

/// The `ToPart` of the begin and of the end of connector `id`: 3 for the whole of a shape, 100 and up for a connection point.
fn to_parts(d: &Document, id: u32) -> [Option<u32>; 2] {
    ["BeginX", "EndX"].map(|cell| {
        let rows = &d.page(1).unwrap().connects;
        rows.iter().find(|row| row.from_sheet == id && row.from_cell.as_deref() == Some(cell)).and_then(|row| row.to_part)
    })
}

fn ends(s: &Session, id: u32) -> [f64; 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| num(doc(s), id, cell))
}

fn close(got: [f64; 4], want: [f64; 4]) -> bool {
    got.iter().zip(want).all(|(g, w)| (g - w).abs() < TOL)
}

fn delete(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "shape.delete", json!({"ids": ids}))
}

/// Connector `one` leads from A to C, glued at both ends, says `yes` and is straight.
fn assert_led_on(s: &Session, a: u32, c: u32, one: u32) {
    let d = doc(s);
    assert_eq!(glued(d, one), [a, c], "glued at both ends");
    assert_eq!(to_parts(d, one), [Some(101), Some(3)], "its own end at its own point, the far end on the whole shape");
    assert!(close(ends(s, one), [2.5, 6.0, 7.5, 6.0]), "{:?}", ends(s, one));
    assert_eq!(text_view(d, 1, one).map(|view| view.chars), Some("yes".to_owned()));
}

#[test]
fn deleting_the_shape_between_two_others_leaves_one_connector_in_one_step() {
    let (mut s, [a, b, c], [one, two]) = row();
    let before = snapshot(&s);
    let answer = delete(&mut s, &[b]);
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{answer}");
    assert_eq!(answer["connectors_deleted"], json!([two]), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, one]);
    assert_led_on(&s, a, c, one);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn cutting_it_does_the_same_and_puts_the_shape_alone_on_the_clipboard() {
    let (mut s, [a, b, c], [one, two]) = row();
    let before = snapshot(&s);
    let answer = run(&mut s, "edit.cut", json!({"ids": [b]}));
    assert_eq!((answer["cut"].clone(), answer["joined"].clone()), (json!(1), json!([{"kept": one, "gone": two}])), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, one]);
    assert_led_on(&s, a, c, one);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Cut"));
    let pasted = run(&mut s, "edit.paste", json!({}));
    assert_eq!(pasted["ids"].as_array().unwrap().len(), 1, "B alone: {pasted}");
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn connectors_false_joins_nothing() {
    let (mut s, [a, b, c], [one, two]) = row();
    let answer = run(&mut s, "shape.delete", json!({"ids": [b], "connectors": false}));
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, one, two]);
    assert!(close(ends(&s, one), [2.5, 6.0, 4.5, 6.0]) && close(ends(&s, two), [5.5, 6.0, 7.5, 6.0]));
}

#[test]
fn two_connectors_of_one_direction_or_three_of_them_all_go() {
    let (mut s, [a, b, c]) = boxes();
    connect(&mut s, a, b);
    connect(&mut s, c, b);
    let answer = delete(&mut s, &[b]);
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(top(doc(&s)), [a, c]);
    let (mut s, [a, b, c, d]) = boxes();
    connect(&mut s, a, b);
    connect(&mut s, b, c);
    connect(&mut s, b, d);
    let answer = delete(&mut s, &[b]);
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, d]);
    // A to B and back again would run from A to A: both go.
    let (mut s, [a, b]) = boxes();
    connect(&mut s, a, b);
    connect(&mut s, b, a);
    delete(&mut s, &[b]);
    assert_eq!(top(doc(&s)), [a]);
}

#[test]
fn shapes_joined_by_connectors_go_as_one() {
    let (mut s, [a, b1, b2, c]) = boxes();
    let (one, two, three) = (connect(&mut s, a, b1), connect(&mut s, b1, b2), connect(&mut s, b2, c));
    let answer = delete(&mut s, &[b1, b2]);
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": three}]), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, one]);
    assert_eq!(glued(doc(&s), one), [a, c]);
    assert_ne!(two, one);
    check_session(&s).unwrap();
    // B1 alone: A is joined to B2, and the third connector is as before.
    let (mut s, [a, b1, b2, c]) = boxes();
    let (one, two, three) = (connect(&mut s, a, b1), connect(&mut s, b1, b2), connect(&mut s, b2, c));
    let answer = delete(&mut s, &[b1]);
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{answer}");
    assert_eq!(glued(doc(&s), one), [a, b2]);
    assert_eq!(glued(doc(&s), three), [b2, c]);
}

#[test]
fn a_lock_on_one_of_the_two_joins_nothing() {
    // Neither says a word, or the free one would stay for its words.
    let (mut s, [a, b, c]) = boxes();
    let (one, two) = (connect(&mut s, a, b), connect(&mut s, b, c));
    run(&mut s, "shape.protect", json!({"ids": [two], "locks": {"delete": true}}));
    let answer = delete(&mut s, &[b]);
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, two], "the free one goes as it does today, the locked one stays: {one}");
}

/// Which of the connectors of `row` say something: the first, the second, or both.
fn words_on(s: &mut Session, said: &[(u32, &str)]) {
    for (id, words) in said {
        run(s, "shape.set_text", json!({"id": id, "text": words}));
    }
}

fn said(s: &Session, id: u32) -> Option<String> {
    text_view(doc(s), 1, id).map(|view| view.chars)
}

#[test]
fn the_connector_with_words_is_the_one_that_stays_also_when_it_is_the_second() {
    for verb in ["shape.delete", "edit.cut"] {
        let (mut s, [a, b, c]) = boxes();
        let (one, two) = (connect(&mut s, a, b), connect(&mut s, b, c));
        words_on(&mut s, &[(two, "no")]);
        run(&mut s, "sheet.set_cell", json!({"id": two, "page": 1, "cell": "LineColor", "formula": "RGB(200,0,0)"}));
        run(&mut s, "sheet.set_cell", json!({"id": two, "page": 1, "cell": "EndArrow", "formula": "4"}));
        let colour = cell_text(doc(&s), two, "LineColor");
        assert!(!colour.is_empty(), "{verb}");
        let answer = run(&mut s, verb, json!({"ids": [b]}));
        assert_eq!(answer["joined"], json!([{"kept": two, "gone": one}]), "{verb}: {answer}");
        assert_eq!(top(doc(&s)), [a, c, two], "{verb}");
        assert_eq!(glued(doc(&s), two), [a, c], "{verb}: its arrowhead is at its end on C");
        assert_eq!(to_parts(doc(&s), two), [Some(3), Some(103)], "{verb}: the far end is on the whole of A, its own end where it was");
        assert!(close(ends(&s, two), [2.5, 6.0, 7.5, 6.0]), "{verb}: {:?}", ends(&s, two));
        assert_eq!(said(&s, two), Some("no".to_owned()), "{verb}");
        assert_eq!(cell_text(doc(&s), two, "LineColor"), colour, "{verb}: its own colour");
        assert_eq!(num(doc(&s), two, "EndArrow"), 4.0, "{verb}: its arrowhead");
        check_session(&s).unwrap();
    }
}

#[test]
fn with_words_on_both_the_two_are_not_joined_and_both_stay_with_a_free_end() {
    for verb in ["shape.delete", "edit.cut"] {
        let (mut s, [a, b, c]) = boxes();
        let (one, two) = (connect(&mut s, a, b), connect(&mut s, b, c));
        words_on(&mut s, &[(one, "yes"), (two, "no")]);
        let answer = run(&mut s, verb, json!({"ids": [b]}));
        assert!(answer.get("joined").is_none(), "{verb}: {answer}");
        assert_eq!(top(doc(&s)), [a, c, one, two], "{verb}");
        assert_eq!((glued(doc(&s), one), glued(doc(&s), two)), (vec![a], vec![c]), "{verb}");
        assert!(close(ends(&s, one), [2.5, 6.0, 4.5, 6.0]) && close(ends(&s, two), [5.5, 6.0, 7.5, 6.0]), "{verb}: free where B was");
        assert_eq!((said(&s, one), said(&s, two)), (Some("yes".to_owned()), Some("no".to_owned())), "{verb}");
        check_session(&s).unwrap();
    }
}

/// A connector that stays reaches the whole of the container at the other's far end.
#[test]
fn a_connector_leads_on_to_the_whole_of_a_container() {
    let (mut s, [a, b]) = boxes();
    let held = add_container(&mut s, json!({"page": 1, "x": 9.0, "y": 5.0, "width": 2.0, "height": 2.0}));
    let one = connect(&mut s, a, b);
    let two = id_of(&run(&mut s, "connector.add", json!({"from": {"id": b, "point": 1}, "to": {"id": held, "point": 0}})));
    let answer = delete(&mut s, &[b]);
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{answer}");
    assert_eq!(glued(doc(&s), one), [a, held]);
    assert_eq!(to_parts(doc(&s), one), [Some(101), Some(3)]);
    check_session(&s).unwrap();
}

#[test]
fn a_chain_of_two_shapes_with_words_on_the_last_connector_keeps_that_one() {
    for verb in ["shape.delete", "edit.cut"] {
        let (mut s, [a, b1, b2, c]) = boxes();
        let (one, two, three) = (connect(&mut s, a, b1), connect(&mut s, b1, b2), connect(&mut s, b2, c));
        words_on(&mut s, &[(three, "end")]);
        let answer = run(&mut s, verb, json!({"ids": [b1, b2]}));
        assert_eq!(answer["joined"], json!([{"kept": three, "gone": one}]), "{verb}: {answer}");
        assert_eq!(top(doc(&s)), [a, c, three], "{verb}: the connector between the two goes, {two}");
        assert_eq!(glued(doc(&s), three), [a, c], "{verb}");
        assert_eq!(said(&s, three), Some("end".to_owned()), "{verb}");
        check_session(&s).unwrap();
    }
}

#[test]
fn three_connectors_at_the_shape_go_but_the_one_with_words() {
    let (mut s, [a, b, c, d]) = boxes();
    let (one, two, three) = (connect(&mut s, a, b), connect(&mut s, b, c), connect(&mut s, b, d));
    words_on(&mut s, &[(one, "kept")]);
    let answer = delete(&mut s, &[b]);
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, d, one], "{two} and {three} go: {answer}");
    assert_eq!(glued(doc(&s), one), [a]);
    assert!(close(ends(&s, one), [2.5, 6.0, 4.5, 6.0]), "{:?}", ends(&s, one));
}

/// A: the end on the whole of C is drawn to the side of C that faces A, wherever C is moved.
#[test]
fn the_end_on_the_whole_shape_goes_with_it_to_the_side_that_faces_the_other() {
    let (mut s, [a, b, c], [one, _]) = row();
    run(&mut s, "sheet.set_cell", json!({"id": one, "page": 1, "cell": "EndArrow", "formula": "4"}));
    delete(&mut s, &[b]);
    assert_eq!(num(doc(&s), one, "EndArrow"), 4.0, "its arrowhead stays at its end");
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.0, "dy": 2.0}));
    assert_eq!((glued(doc(&s), one), to_parts(doc(&s), one)), (vec![a, c], [Some(101), Some(3)]));
    let [_, _, x, y] = ends(&s, one);
    assert!((7.5 - TOL..=8.5 + TOL).contains(&x) && (7.5 - TOL..=8.5 + TOL).contains(&y), "the end is on C: {x} {y}");
    assert!((x - 7.5).abs() < TOL || (y - 7.5).abs() < TOL, "on its left or its bottom side, which face A: {x} {y}");
    check_session(&s).unwrap();
}

/// C: with words on neither, the connector that ends at the shape leads on, whichever was drawn first.
#[test]
fn with_words_on_neither_the_one_that_ends_at_the_shape_leads_on_also_when_it_was_drawn_second() {
    let (mut s, [a, b, c]) = boxes();
    let two = connect(&mut s, b, c);
    let one = connect(&mut s, a, b);
    let answer = delete(&mut s, &[b]);
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, one]);
}

/// The shape's GlueType 8 allows a connector to lead on to its whole. GlueType 4 on the connector itself keeps the far point.
#[test]
fn the_far_point_stays_when_the_connector_takes_no_whole_glue() {
    for (which, glue_type, part) in [("the far shape", "8", 3), ("the connector", "4", 103)] {
        let (mut s, [a, b, c], [one, two]) = row();
        let held = if glue_type == "8" { c } else { one };
        run(&mut s, "sheet.set_cell", json!({"id": held, "page": 1, "cell": "GlueType", "formula": glue_type}));
        let answer = delete(&mut s, &[b]);
        assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{which}: {answer}");
        assert_eq!((glued(doc(&s), one), to_parts(doc(&s), one)), (vec![a, c], [Some(101), Some(part)]), "{which}");
        check_session(&s).unwrap();
    }
}

/// The two outer connectors of a chain have words, so both stay; the one between the two shapes that go goes with them.
#[test]
fn a_chain_with_words_on_its_first_and_last_connector_keeps_both_with_free_ends() {
    for verb in ["shape.delete", "edit.cut"] {
        let (mut s, [a, b1, b2, c]) = boxes();
        let (one, two, three) = (connect(&mut s, a, b1), connect(&mut s, b1, b2), connect(&mut s, b2, c));
        words_on(&mut s, &[(one, "from"), (three, "to")]);
        let answer = run(&mut s, verb, json!({"ids": [b1, b2]}));
        assert!(answer.get("joined").is_none(), "{verb}: {answer}");
        assert_eq!(top(doc(&s)), [a, c, one, three], "{verb}: {two} goes");
        assert_eq!((glued(doc(&s), one), glued(doc(&s), three)), (vec![a], vec![c]), "{verb}");
        assert!(close(ends(&s, one), [2.5, 6.0, 4.5, 6.0]) && close(ends(&s, three), [8.5, 6.0, 10.5, 6.0]), "{verb}: free at B1 and B2");
        check_session(&s).unwrap();
    }
}

/// Words on the connector between the two shapes alone go with it.
#[test]
fn words_between_two_shapes_that_go_together_go_with_their_connector() {
    let (mut s, [a, b1, b2, c]) = boxes();
    let (one, two, three) = (connect(&mut s, a, b1), connect(&mut s, b1, b2), connect(&mut s, b2, c));
    words_on(&mut s, &[(two, "between")]);
    let answer = delete(&mut s, &[b1, b2]);
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": three}]), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, one]);
    assert_eq!(said(&s, one).unwrap_or_default(), "");
    check_session(&s).unwrap();
}

/// An event-based gateway leads to messages and receive tasks only, so a receive task between it and a user task is deleted with no connector led on: both go.
#[test]
fn a_flow_that_bpmn_forbids_is_not_joined() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let put = |s: &mut Session, master: &str, x: f64| {
        let master = format!("bpmn.{master}");
        id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": 4.0})))
    };
    let gateway = put(&mut s, "gateway", 1.0);
    run(&mut s, "shapedata.set", json!({"id": gateway, "row": "BpmnExclusiveType", "value": "Event"}));
    let receives = put(&mut s, "task", 4.0);
    run(&mut s, "shapedata.set", json!({"id": receives, "row": "BpmnTaskType", "value": "Receive"}));
    let by_hand = put(&mut s, "task", 7.0);
    run(&mut s, "shapedata.set", json!({"id": by_hand, "row": "BpmnTaskType", "value": "User"}));
    for (from, to) in [(gateway, receives), (receives, by_hand)] {
        run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}, "page": 1, "context": "tool"}));
    }
    let answer = delete(&mut s, &[receives]);
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(top(doc(&s)), [gateway, by_hand]);
    check_session(&s).unwrap();
}

fn sorted(mut ids: Vec<u32>) -> Vec<u32> {
    ids.sort_unstable();
    ids
}

/// Three boxes in one container, the middle one higher than the others. → the session, the boxes and the container.
fn in_a_container() -> (Session, [u32; 3], u32) {
    let (mut s, [a, b, c]) = boxes();
    run(&mut s, "shape.resize", json!({"id": b, "x": 4.5, "y": 6.5, "width": 1.0, "height": 1.0}));
    let held = add_container(&mut s, json!({"ids": [a, b, c]}));
    (s, [a, b, c], held)
}

/// The glue of the connector that stays is written before the shapes go: the delete still fits the container as it fits one that holds no connector.
#[test]
fn a_delete_with_a_join_fits_the_container_and_takes_from_it_what_goes() {
    let (mut bare, [_, b, _], held) = in_a_container();
    delete(&mut bare, &[b]);
    let want = boxed(doc(&bare), held);

    let (mut s, [a, b, c], held) = in_a_container();
    let (one, two) = (connect(&mut s, a, b), connect(&mut s, b, c));
    assert_eq!(sorted(members(&mut s, held)), [a, b, c, one, two]);
    let answer = delete(&mut s, &[b]);
    // `deleted` counts the connector that goes.
    assert_eq!((answer["deleted"].clone(), answer["connectors_deleted"].clone()), (json!(2), json!([two])), "{answer}");
    assert_eq!(sorted(members(&mut s, held)), [a, c, one]);
    assert_eq!(glued(doc(&s), one), [a, c]);
    assert_box("the container", boxed(doc(&s), held), want);
    check_session(&s).unwrap();
}

#[test]
fn a_delete_with_a_join_takes_the_callouts_of_what_goes_and_keeps_that_of_the_connector_that_stays() {
    let (mut s, [a, b, c]) = boxes();
    let (one, two) = (connect(&mut s, a, b), connect(&mut s, b, c));
    let [on_b, on_one, on_two] = [b, one, two].map(|target| id_of(&run(&mut s, "callout.insert", json!({"ids": [target]}))));
    let answer = delete(&mut s, &[b]);
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{answer}");
    assert_eq!(sorted(top(doc(&s))), [a, c, one, on_one], "{on_b} and {on_two} go");
    assert_eq!(run(&mut s, "callout.list", json!({"id": on_one}))["target"], json!(one));
    check_session(&s).unwrap();
}

/// A delete writes the trigger of an end glued to the whole of a shape that goes so that it names none, also where the connector is glued anew to a connection point.
#[test]
fn the_trigger_of_the_end_that_moves_names_the_shape_that_went_no_more() {
    let (mut s, [a, b, c]) = boxes();
    let one = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 1}, "to": {"id": b}})));
    connect(&mut s, b, c);
    let trigger = |d: &Document| {
        let at = d.find_shape(Owner::Page(1), one).unwrap();
        d.shape(&at).and_then(|held| held.sheet.cell("EndTrigger").and_then(|cell| cell.formula.text().map(str::to_owned))).unwrap_or_default()
    };
    let named = format!("Sheet.{b}!");
    assert!(trigger(doc(&s)).contains(&named), "{}", trigger(doc(&s)));
    delete(&mut s, &[b]);
    assert_eq!(glued(doc(&s), one), [a, c]);
    assert!(!trigger(doc(&s)).contains(&named), "{}", trigger(doc(&s)));
    check_session(&s).unwrap();
}

/// Holds the end of connector `id` at shape `to`, glued to its left point, in a `GUARD`.
fn guard_end(s: &mut Session, id: u32, to: u32) {
    let formula = format!("GUARD(PAR(PNT(Sheet.{to}!Connections.X4,Sheet.{to}!Connections.Y4)))");
    for cell in ["EndX", "EndY"] {
        run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
    }
}

/// The `Connect` row of connector `id` to shape `to` names point row 40, which the shape does not have.
fn name_a_lost_point(s: &mut Session, id: u32, to: u32) {
    s.edit("test: a lost point", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let mut rows: Vec<Connect> = page.connects.iter().cloned().collect();
        for row in rows.iter_mut().filter(|row| row.from_sheet == id && row.to_sheet == to) {
            row.to_part = Some(140);
        }
        page.connects = Connects::from_vec(rows);
        Ok(())
    })
    .unwrap();
}

/// The far end is glued to the whole shape, so a connection point that is gone there stops no join.
#[test]
fn a_far_point_that_is_gone_stops_no_join() {
    let (mut s, [a, b, c]) = boxes();
    let (one, two) = (connect(&mut s, a, b), connect(&mut s, b, c));
    name_a_lost_point(&mut s, two, c);
    let answer = delete(&mut s, &[b]);
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{answer}");
    assert_eq!(to_parts(doc(&s), one), [Some(101), Some(3)]);
    check_session(&s).unwrap();
}

/// A delete is never refused for a join: where the joined connector cannot be written, both do what they do at a delete.
#[test]
fn an_end_that_a_guard_holds_joins_nothing_and_the_delete_goes_ahead() {
    let (mut s, [a, b, c]) = boxes();
    let (one, two) = (connect(&mut s, a, b), connect(&mut s, b, c));
    guard_end(&mut s, one, b);
    assert_eq!(glued(doc(&s), one), [a, b]);
    let answer = delete(&mut s, &[b]);
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(answer["connectors_deleted"], json!([one, two]), "{answer}");
    assert_eq!(top(doc(&s)), [a, c]);
    check_session(&s).unwrap();
}

#[test]
fn no_connector_leads_on_to_a_connector_that_goes() {
    let (mut s, [a, b1, b2]) = boxes();
    let (one, between) = (connect(&mut s, a, b1), connect(&mut s, b1, b2));
    let onto = id_of(&run(&mut s, "connector.add", json!({"from": {"id": b2}, "to": {"id": between}})));
    assert_eq!(glued(doc(&s), onto), [b2, between]);
    let answer = delete(&mut s, &[b1, b2]);
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(top(doc(&s)), [a], "{one}, {between} and {onto} go");
    check_session(&s).unwrap();
}

/// A connector with words whose end cannot be made free cannot stay: it goes, as every connector of a shape that goes did.
#[test]
fn a_worded_connector_with_a_guarded_end_goes_and_the_delete_goes_ahead() {
    let (mut s, [a, b]) = boxes();
    let one = connect(&mut s, a, b);
    words_on(&mut s, &[(one, "yes")]);
    guard_end(&mut s, one, b);
    let answer = delete(&mut s, &[b]);
    assert_eq!(answer["connectors_deleted"], json!([one]), "{answer}");
    assert_eq!(top(doc(&s)), [a]);
    check_session(&s).unwrap();
}

/// A cut takes the connectors as a delete does, also where the join cannot be written.
#[test]
fn a_cut_is_not_refused_for_a_join_either() {
    let (mut s, [a, b, c]) = boxes();
    let (one, _) = (connect(&mut s, a, b), connect(&mut s, b, c));
    guard_end(&mut s, one, b);
    let answer = run(&mut s, "edit.cut", json!({"ids": [b]}));
    assert!(answer.get("joined").is_none(), "{answer}");
    assert_eq!(top(doc(&s)), [a, c]);
    check_session(&s).unwrap();
}

/// A line that is no connector stands in no join's way: counts connectors, and the line stays.
#[test]
fn a_drawn_line_at_the_shape_between_does_not_stop_the_join() {
    let (mut s, [a, b, c]) = boxes();
    let (one, two) = (connect(&mut s, a, b), connect(&mut s, b, c));
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[5.0, 8.0], [5.0, 9.0]]})));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": b, "point": 2}}));
    let answer = run(&mut s, "shape.delete", json!({"ids": [b]}));
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, one, line]);
    assert!(glued(doc(&s), line).is_empty());
}

/// A pipeline counts as a connector at a Delete, also one with no routable flag: two of them are joined where the shape between them goes.
#[test]
fn two_pipelines_are_joined_where_the_shape_between_them_goes() {
    let (mut s, [a, b, c]) = boxes();
    let [one, two] = [(a, b), (b, c)].map(|(from, to)| {
        let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 4.0], [4.0, 4.0]]})));
        run(&mut s, "sheet.set_cell", json!({"id": line, "page": 1, "cell": "ShapeSplittable", "formula": "1"}));
        for (end, shape, point) in [("begin", from, 1), ("end", to, 3)] {
            run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"id": shape, "point": point}}));
        }
        line
    });
    let answer = run(&mut s, "shape.delete", json!({"ids": [b]}));
    assert_eq!(answer["joined"], json!([{"kept": one, "gone": two}]), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, one]);
    assert_eq!(glued(doc(&s), one), [a, c]);
}
