//! The work of several steps in one call: that of as many calls, but for the selection, which is worked out for the last step alone, with one walk of the page.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeList};
use serde_json::{Value, json};

use super::past_history_words;
use crate::Session;
use crate::history::Selected;

const SHAPES: u32 = 10_000;
const STEPS: u32 = 1_000;

/// A page of [`SHAPES`] bare shapes, and [`STEPS`] steps that hold no change (they cost no edit of so large a page to make), each keeping the last shape of the page as what was selected
/// before it: an Undo of one of them walks the whole page.
fn made() -> Session {
    let mut doc = Document::new_blank();
    let shapes = ShapeList::from_vec((1..=SHAPES).map(|id| Arc::new(Shape::new(id))).collect());
    if let Some(page) = doc.pages.get_mut(0) {
        Arc::make_mut(page).shapes = shapes;
    }
    let mut s = Session::with_test_document_on(crate::memory::Budget::private(), doc).unwrap();
    for _ in 0..STEPS {
        s.edit_or_empty_step("a step", |_| Ok(((), false))).unwrap();
        let step = s.history().unwrap().newest().unwrap();
        s.note_selection(step, Some(Selected::of(1, &[SHAPES])), None);
    }
    assert_eq!(s.history().unwrap().undo_len(), STEPS as usize);
    s
}

#[test]
fn a_call_of_a_thousand_steps_walks_the_page_once_and_does_no_more_than_a_thousand_calls() {
    let (mut singly, mut at_once) = (made(), made());

    crate::tally::draw::reset();
    let mut last = Value::Null;
    for _ in 0..STEPS {
        last = singly.execute("edit.undo", &json!({})).unwrap();
    }
    let single_walks = crate::tally::draw::nodes_walked();

    crate::tally::draw::reset();
    let answer = at_once.execute("edit.undo", &json!({"steps": STEPS})).unwrap();
    let walks = crate::tally::draw::nodes_walked();

    assert_eq!(answer["selected"], json!([SHAPES]));
    assert_eq!((&answer["label"], &answer["selected"]), (&last["label"], &last["selected"]));
    let page = SHAPES as usize;
    assert!(single_walks >= STEPS as usize * page, "each single Undo walks the page: {single_walks}");
    assert!(walks <= single_walks - (STEPS as usize - 1) * page, "one walk for the one selection: {walks} against {single_walks}");
    assert_eq!(singly.document(), at_once.document());
    assert_eq!(singly.history().unwrap().redo_len(), at_once.history().unwrap().redo_len());
}

/// The words of an undo or a redo past what the history holds, for a history of 0, 1, 2 and 1,000 steps.
#[test]
fn the_words_past_the_history_are_the_words_of_the_count() {
    let expected = [(0, "0 steps"), (1, "1 step"), (2, "2 steps"), (1000, "1000 steps")];
    for (held, steps) in expected {
        for (undo, way) in [(true, "undo"), (false, "redo")] {
            assert_eq!(past_history_words(held, undo, 5000), format!("the history holds {steps} to {way}, fewer than the 5000 asked for"));
        }
    }
}
