//! Text pasted while shapes are selected goes into every one of them (`docs/commands/clipboard.md` "Text pasted into shapes"), and a text box as before with nothing selected.

use std::sync::Arc;

use diacraft_engine::draw::{shape_corners, text_view};
use diacraft_engine::external::{self, External, Kind, Read};
use diacraft_engine::{ClipboardOffer, Session};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

const PASTED: &str = "Bravo crew";

/// The drawing of V14: rectangle A (1, "Alpha"), 2 by 1 at (4, 5), rectangle B (2, "Beta"), connector C (3, "Yes") between them, and the group G (6, "Whole") of two rectangles whose front one
/// (5) says "Part".
struct V14 {
    s: Session,
    a: u32,
    b: u32,
    c: u32,
    g: u32,
    front: u32,
}

fn drawing() -> V14 {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    run(&mut s, "shape.resize", json!({"id": a, "x": 3.0, "y": 4.5, "width": 2.0, "height": 1.0}));
    let b = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let (back, front) = (drop_shape(&mut s, "rectangle", 2.0, 2.0), drop_shape(&mut s, "rectangle", 3.0, 2.0));
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [back, front]})));
    for (id, words) in [(a, "Alpha"), (b, "Beta"), (c, "Yes"), (g, "Whole"), (front, "Part")] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": words}));
    }
    V14 { s, a, b, c, g, front }
}

fn read_text(text: &str) -> Arc<External> {
    match external::read(Kind::Text, text.as_bytes()) {
        Ok(Read::Content(content)) => Arc::from(content),
        other => panic!("{other:?}"),
    }
}

/// Gives `s` the plain text as what another program copied, and pastes it with these params.
fn paste(s: &mut Session, params: Json) -> Json {
    s.receive_clipboard(ClipboardOffer::External(&read_text(PASTED))).expect("the text is read");
    run(s, "edit.paste_external", params)
}

fn words(s: &Session, id: u32) -> String {
    text_view(doc(s), 1, id).map(|view| view.chars).unwrap_or_default()
}

fn count(s: &Session) -> usize {
    doc(s).page(1).unwrap().shapes.len()
}

#[test]
fn text_goes_into_the_shape_selected_in_one_step_and_undo_gives_its_words_back() {
    let V14 { mut s, a, .. } = drawing();
    let was = doc(&s).clone();
    let before = snapshot(&s);
    let answer = paste(&mut s, json!({"page": 1, "selected": [a]}));
    assert_eq!((answer["ids"].clone(), answer["created"].clone()), (json!([a]), json!(0)), "{answer}");
    assert_eq!(count(&s), was.page(1).unwrap().shapes.len(), "no shape is made");
    assert_eq!(words(&s, a), PASTED);
    assert_eq!(shape_corners(doc(&s), 1, a), shape_corners(&was, 1, a), "the place and the size");
    let now = snapshot(&s);
    assert_eq!((now.undo_steps, now.next_undo.as_deref()), (before.undo_steps + 1, Some("Paste")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(words(&s, a), "Alpha");
    check_session(&s).unwrap();
}

#[test]
fn every_shape_selected_takes_the_words_and_one_undo_takes_them_back() {
    let V14 { mut s, a, b, c, g, front } = drawing();
    let ends = |s: &Session| ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| crate::draw::shapes::edit::num(doc(s), c, cell));
    let route = ends(&s);
    paste(&mut s, json!({"page": 1, "selected": [a, b, c]}));
    assert_eq!([a, b, c].map(|id| words(&s, id)), [PASTED; 3]);
    assert_eq!(ends(&s), route, "the connector's ends and route are as they were");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!([a, b, c].map(|id| words(&s, id)), ["Alpha".to_owned(), "Beta".to_owned(), "Yes".to_owned()]);
    // A group takes its own words, a member selected alone its own.
    paste(&mut s, json!({"page": 1, "selected": [g]}));
    assert_eq!((words(&s, g), words(&s, front)), (PASTED.to_owned(), "Part".to_owned()));
    run(&mut s, "edit.undo", json!({}));
    paste(&mut s, json!({"page": 1, "selected": [front]}));
    assert_eq!((words(&s, g), words(&s, front)), ("Whole".to_owned(), PASTED.to_owned()));
    check_session(&s).unwrap();
}

#[test]
fn a_group_that_sends_typing_to_a_member_sends_the_paste_there() {
    let V14 { mut s, g, front, .. } = drawing();
    run(&mut s, "sheet.set_cell", json!({"id": g, "page": 1, "cell": "IsTextEditTarget", "formula": "FALSE"}));
    let answer = paste(&mut s, json!({"page": 1, "selected": [g]}));
    assert_eq!(answer["ids"], json!([front]), "{answer}");
    assert_eq!((words(&s, g), words(&s, front)), ("Whole".to_owned(), PASTED.to_owned()));
}

#[test]
fn a_shape_whose_text_may_not_be_changed_is_left_out_and_named_and_the_paste_is_refused_when_none_is_left() {
    for locked_layer in [false, true] {
        let V14 { mut s, a, b, .. } = drawing();
        if locked_layer {
            run(&mut s, "layer.add", json!({"name": "Held"}));
            run(&mut s, "layer.assign", json!({"ids": [a], "layers": ["Held"]}));
            run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
        } else {
            run(&mut s, "sheet.set_cell", json!({"id": a, "page": 1, "cell": "LockTextEdit", "formula": "1"}));
        }
        let answer = paste(&mut s, json!({"page": 1, "selected": [a, b]}));
        assert_eq!(answer["ids"], json!([b]), "{answer}");
        let notes = answer["notes"].to_string();
        assert!(notes.contains(&format!("shape {a}")) && notes.contains("locked"), "{notes}");
        assert_eq!((words(&s, a), words(&s, b)), ("Alpha".to_owned(), PASTED.to_owned()));
        run(&mut s, "edit.undo", json!({}));
        let (before, shapes) = (snapshot(&s), count(&s));
        s.receive_clipboard(ClipboardOffer::External(&read_text(PASTED))).expect("the text is read");
        let refused = s.execute("edit.paste_external", &json!({"page": 1, "selected": [a]})).unwrap_err().to_string();
        assert!(refused.contains("locked"), "{refused}");
        assert_eq!((snapshot(&s).document, count(&s)), (before.document, shapes), "no text box in its place");
    }
}

#[test]
fn paste_special_is_named_and_words_that_are_there_are_no_step() {
    let V14 { mut s, a, .. } = drawing();
    let before = snapshot(&s);
    paste(&mut s, json!({"page": 1, "selected": [a], "label": "Paste Special"}));
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Paste Special"));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    let answer = paste(&mut s, json!({"page": 1, "selected": [a]}));
    assert_eq!(answer["ids"], json!([a]), "{answer}");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "nothing changed");
}

#[test]
fn a_guide_does_not_count_and_a_place_with_nothing_selected_makes_a_text_box_there() {
    let V14 { mut s, a, .. } = drawing();
    let guide = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 1.0})));
    for params in [json!({"page": 1}), json!({"page": 1, "selected": [guide]}), json!({"page": 1, "x": 6.0, "y": 3.0})] {
        let shapes = count(&s);
        let answer = paste(&mut s, params.clone());
        assert_eq!(answer["created"], json!(1), "{params}: {answer}");
        assert_eq!(count(&s), shapes + 1, "{params}");
        assert_eq!(words(&s, a), "Alpha", "{params}");
    }
    // A place with shapes selected: the words go into them.
    let shapes = count(&s);
    paste(&mut s, json!({"page": 1, "selected": [a], "x": 6.0, "y": 3.0}));
    assert_eq!((count(&s), words(&s, a)), (shapes, PASTED.to_owned()));
}
