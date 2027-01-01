//! **A connector with words of its own stays** where `shape.delete` takes connectors along (of the Options' "Delete connectors when deleting shapes"): its end at what goes is a plain point where
//! it was, and its other end keeps its glue. A text with a character or a field is words, hidden by `HideText` or not.

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, shown_words as said};
use crate::support::facing::join_points;
use crate::{blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-6;

/// Rectangles A, B and C of 1 by 1 with their middles at (2, 6), (5, 6) and (8, 6), a connector from A to B that says `yes` and one from C to B that says nothing, so that the two are not joined when B goes.
/// → the session and `[a, b, c, first, second]`.
fn chain() -> (Session, [u32; 5]) {
    let mut s = blank_session();
    let [a, b, c] = [2.0, 5.0, 8.0].map(|x| {
        let id = drop_shape(&mut s, "rectangle", x, 6.0);
        run(&mut s, "shape.resize", json!({"id": id, "x": x - 0.5, "y": 5.5, "width": 1.0, "height": 1.0}));
        id
    });
    let first = id_of(&join_points(&mut s, 1, a, b));
    let second = id_of(&join_points(&mut s, 1, c, b));
    run(&mut s, "shape.set_text", json!({"id": first, "text": "yes"}));
    (s, [a, b, c, first, second])
}

fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// The shapes that a `Connect` row of the connector `id` names, in the order of the rows.
fn glued(d: &Document, id: u32) -> Vec<u32> {
    d.page(1).unwrap().connects.iter().filter(|row| row.from_sheet == id).map(|row| row.to_sheet).collect()
}

fn ends(d: &Document, id: u32) -> [f64; 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| num(d, id, cell))
}

fn close(got: [f64; 4], want: [f64; 4]) -> bool {
    got.iter().zip(want).all(|(g, w)| (g - w).abs() < TOL)
}

#[test]
fn a_connector_with_words_stays_with_a_free_end_and_one_with_none_goes() {
    let (mut s, [a, b, c, first, second]) = chain();
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.delete", json!({"ids": [b]}));
    assert_eq!(answer["connectors_deleted"], json!([second]), "{answer}");
    let d = doc(&s);
    assert_eq!(top(d), [a, c, first]);
    assert_eq!(glued(d, first), [a], "the begin is still glued, the end has no row");
    assert!(close(ends(d, first), [2.5, 6.0, 4.5, 6.0]), "{:?}", ends(d, first));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step brings all of it back");
}

/// A Cut goes by the same rule as a Delete, and the clipboard holds the shape alone.
#[test]
fn a_cut_takes_the_connector_with_no_words_and_leaves_the_one_with_words() {
    let (mut s, [a, b, c, first, second]) = chain();
    let before = snapshot(&s);
    run(&mut s, "edit.cut", json!({"ids": [b]}));
    assert_eq!(top(doc(&s)), [a, c, first], "{second} goes with the cut shape");
    assert_eq!(glued(doc(&s), first), [a]);
    assert!(close(ends(doc(&s), first), [2.5, 6.0, 4.5, 6.0]), "{:?}", ends(doc(&s), first));
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Cut"));
    let pasted = run(&mut s, "edit.paste", json!({}));
    assert_eq!(pasted["ids"].as_array().unwrap().len(), 1, "the shape alone: {pasted}");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn a_connector_with_words_whose_two_shapes_go_together_goes() {
    let (mut s, [a, b, c, first, second]) = chain();
    let answer = run(&mut s, "shape.delete", json!({"ids": [a, b]}));
    assert_eq!(answer["connectors_deleted"], json!([first, second]), "{answer}");
    assert_eq!(top(doc(&s)), [c]);
}

#[test]
fn a_connector_named_goes_with_words_or_none_and_connectors_false_keeps_both() {
    let (mut s, [a, b, c, first, _]) = chain();
    run(&mut s, "shape.delete", json!({"ids": [b, first]}));
    assert_eq!(top(doc(&s)), [a, c]);
    let (mut s, [a, b, c, first, second]) = chain();
    let answer = run(&mut s, "shape.delete", json!({"ids": [b], "connectors": false}));
    assert_eq!(answer["connectors_deleted"], json!([]), "{answer}");
    assert_eq!(top(doc(&s)), [a, c, first, second]);
}

#[test]
fn a_field_and_hidden_words_are_words_and_an_emptied_text_is_none() {
    // A field: the page number, which the connector shows.
    let (mut s, [_, b, _, _, second]) = chain();
    run(&mut s, "text.insert_field", json!({"id": second, "category": "page", "field": "page_number"}));
    run(&mut s, "shape.delete", json!({"ids": [b]}));
    assert!(top(doc(&s)).contains(&second), "a field is words");
    // Words that `HideText` hides.
    let (mut s, [_, b, _, first, _]) = chain();
    run(&mut s, "sheet.set_cell", json!({"id": first, "page": 1, "cell": "HideText", "formula": "1"}));
    run(&mut s, "shape.delete", json!({"ids": [b]}));
    assert!(top(doc(&s)).contains(&first), "hidden words are words");
    // An emptied text is no word.
    let (mut s, [_, b, _, first, _]) = chain();
    run(&mut s, "shape.set_text", json!({"id": first, "text": ""}));
    let answer = run(&mut s, "shape.delete", json!({"ids": [b]}));
    assert!(!top(doc(&s)).contains(&first), "{answer}");
}

/// A container that its lock keeps gives up its members, and a connector between them with one of them: with words it stays glued to the one that stays, with none it goes, and with both its shapes
/// given up it goes, words or not.
#[test]
fn a_connector_between_members_of_a_locked_container_goes_by_its_words_and_by_how_many_of_its_shapes_go() {
    for (words, keep_b, verb) in
        [("yes", true, "shape.delete"), ("", true, "shape.delete"), ("yes", false, "shape.delete"), ("yes", true, "edit.cut")]
    {
        let mut s = blank_session();
        let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 4.0), drop_shape(&mut s, "rectangle", 5.0, 4.0));
        let container = id_of(&run(&mut s, "container.add", json!({"ids": [a, b], "page": 1})));
        let link = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
        if !words.is_empty() {
            run(&mut s, "shape.set_text", json!({"id": link, "text": words}));
        }
        let kept = if keep_b { vec![container, b] } else { vec![container] };
        run(&mut s, "shape.protect", json!({"ids": kept, "locks": {"delete": true}}));
        run(&mut s, verb, json!({"ids": [container]}));
        let d = doc(&s);
        let what = format!("{verb} {words} {keep_b}");
        assert!(top(d).contains(&container), "{what}: the locked container stays");
        assert!(!top(d).contains(&a) && top(d).contains(&b) == keep_b, "{what}: what goes and what is kept");
        let stays = !words.is_empty() && keep_b;
        assert_eq!(top(d).contains(&link), stays, "{what}: the connector");
        assert_eq!(glued(d, link), if stays { vec![b] } else { Vec::new() }, "{what}");
        check_session(&s).unwrap();
    }
}

/// Only a connector goes with the shape it is glued to. A dimension line glued to two points of that shape stays with both ends free where they were, with its number, or with the text that a
/// person put on it; so by Cut.
#[test]
fn a_dimension_line_stays_with_free_ends_and_keeps_its_number() {
    for (verb, replaced) in [("shape.delete", false), ("edit.cut", false), ("shape.delete", true)] {
        let mut s = blank_session();
        run(&mut s, "stencil.open", json!({"id": "dimensioning-engineering"}));
        let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
        let line = drop_shape(&mut s, "dimensioning-engineering.Horizontal", 4.0, 6.0);
        for (end, point) in [("begin", 3), ("end", 1)] {
            run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"id": a, "point": point}}));
        }
        if replaced {
            run(&mut s, "shape.set_text", json!({"id": line, "text": "as built"}));
        }
        let (was, number) = (ends(doc(&s), line), said(&s, line));
        assert!(replaced || number.chars().any(|c| c.is_ascii_digit()), "{number}");
        let before = snapshot(&s);
        let answer = run(&mut s, verb, json!({"ids": [a]}));
        assert_eq!(top(doc(&s)), [line], "{verb} {replaced}: {answer}");
        assert!(glued(doc(&s), line).is_empty(), "{verb}: no row is left");
        assert!(close(ends(doc(&s), line), was), "{verb}: {:?} {was:?}", ends(doc(&s), line));
        assert_eq!(said(&s, line), number, "{verb} {replaced}");
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "{verb}");
        check_session(&s).unwrap();
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{verb}");
    }
}

/// A drawn line is no connector: it stays too, free at the shape that goes and still glued at the other.
#[test]
fn a_drawn_line_stays_with_a_free_end_at_the_shape_that_goes() {
    for verb in ["shape.delete", "edit.cut"] {
        let mut s = blank_session();
        let (a, b) = (drop_shape(&mut s, "rectangle", 3.0, 3.0), drop_shape(&mut s, "rectangle", 6.0, 3.0));
        let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 6.0], [6.0, 6.0]]})));
        for (end, shape) in [("begin", a), ("end", b)] {
            run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"id": shape, "point": 2}}));
        }
        let was = ends(doc(&s), line);
        let answer = run(&mut s, verb, json!({"ids": [a]}));
        assert_eq!(top(doc(&s)), [b, line], "{verb}: {answer}");
        assert_eq!(glued(doc(&s), line), [b], "{verb}");
        assert!(close(ends(doc(&s), line), was), "{verb}: {:?} {was:?}", ends(doc(&s), line));
        check_session(&s).unwrap();
    }
}

/// A line whose end at the shape that goes a `GUARD` holds cannot be let go: it goes with the shape, and the Delete is not refused.
#[test]
fn a_line_that_a_guard_holds_goes_and_the_delete_goes_ahead() {
    for verb in ["shape.delete", "edit.cut"] {
        let mut s = blank_session();
        let (a, b) = (drop_shape(&mut s, "rectangle", 3.0, 3.0), drop_shape(&mut s, "rectangle", 6.0, 3.0));
        let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 6.0], [6.0, 6.0]]})));
        for (end, shape) in [("begin", a), ("end", b)] {
            run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"id": shape, "point": 2}}));
        }
        let formula = format!("GUARD(PAR(PNT(Sheet.{b}!Connections.X3,Sheet.{b}!Connections.Y3)))");
        for cell in ["EndX", "EndY"] {
            run(&mut s, "sheet.set_cell", json!({"id": line, "page": 1, "cell": cell, "formula": formula}));
        }
        run(&mut s, verb, json!({"ids": [b]}));
        assert_eq!(top(doc(&s)), [a], "{verb}");
        check_session(&s).unwrap();
    }
}
