//! Copies, cuts and deletes of an activity and of the events attached to it.

use diacraft_doc::Document;
use diacraft_engine::draw::attached::{Side, attached_events, attached_to};
use serde_json::json;

use super::{FREE, Held, glued_at, handle, on_side, pin, records};
use crate::draw::container::lanes::swimlane::codes;
use crate::draw::shapes::edit::{doc, id_of, num};

impl Held {
    /// Holds that the event is attached to the activity still, whatever other pairs the page has.
    #[track_caller]
    fn is_first_pair(&self, what: &str) {
        assert_eq!(attached_to(doc(&self.s), 1, self.event).map(|at| at.activity), Some(self.activity), "{what}");
    }
}

/// The top-level shapes of page 1, in drawing order.
fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// The shapes of page 1 that are not among `were`.
fn new_shapes(d: &Document, were: &[u32]) -> Vec<u32> {
    top(d).into_iter().filter(|id| !were.contains(id)).collect()
}

#[test]
fn a_duplicate_of_an_activity_has_a_copy_of_its_event_attached_to_it() {
    for (edge, side) in [("left", Side::Left), ("bottom", Side::Bottom)] {
        let mut held = Held::new("bpmn.task", edge, 0.3);
        let were = top(doc(&held.s));
        held.run("shape.duplicate", json!({"ids": [held.activity]}));
        let d = doc(&held.s);
        let copies = new_shapes(d, &were);
        let [activity, event] = copies[..] else { panic!("{edge}: the copy made {copies:?}") };
        let at = attached_to(d, 1, event).unwrap();
        assert_eq!((at.activity, at.side), (activity, side), "{edge}");
        glued_at(d, 1, event, (activity, at.point), &format!("{edge}: the copy"));
        super::assert_at(super::middle(d, event), on_side(d, activity, side, 0.3), edge);
        assert_eq!(attached_events(d, 1, held.activity), [held.event], "{edge}: the first pair is as it was");
        held.is_first_pair(edge);
    }
}

#[test]
fn a_copy_of_the_event_alone_is_attached_to_nothing() {
    let mut held = Held::new("bpmn.task", "bottom", 0.3);
    let were = top(doc(&held.s));
    held.run("edit.copy", json!({"ids": [held.event]}));
    held.run("edit.paste", json!({"page": 1}));
    held.run("shape.duplicate", json!({"ids": [held.event]}));
    let d = doc(&held.s);
    let copies = new_shapes(d, &were);
    assert_eq!(copies.len(), 2, "{copies:?}");
    for copy in copies {
        assert_eq!((attached_to(d, 1, copy), handle(d, copy)), (None, FREE.map(str::to_owned)), "shape {copy}");
        assert_eq!(pin(d, 1, copy), [None, None], "shape {copy} stands by itself");
    }
    assert_eq!(records(d).len(), 1, "the record of the first event alone");
    held.is_first_pair("copied");
}

#[test]
fn a_cut_activity_takes_its_event_and_a_paste_brings_the_pair_back() {
    let mut held = Held::new("bpmn.task", "right", 0.3);
    held.run("edit.cut", json!({"ids": [held.activity]}));
    assert!(top(doc(&held.s)).is_empty() && records(doc(&held.s)).is_empty(), "the event goes with its activity");
    held.run("edit.paste", json!({"page": 1}));
    let d = doc(&held.s);
    let pasted = top(d);
    let [activity, event] = pasted[..] else { panic!("the paste made {pasted:?}") };
    let at = attached_to(d, 1, event).unwrap();
    assert_eq!((at.activity, at.side), (activity, Side::Right));
}

#[test]
fn an_event_pasted_with_its_activity_on_another_page_is_glued_to_the_pasted_one() {
    let mut held = Held::new("bpmn.task", "bottom", 0.3);
    held.run("edit.copy", json!({"ids": [held.activity]}));
    let page = id_of(&held.run("page.add", json!({"name": "Second"})));
    // The first number of the page is taken, so the pasted activity has another one than the copied.
    let other = id_of(&held.run("shape.drop", json!({"master": "bpmn.task", "page": page, "x": 8.0, "y": 1.0})));
    held.run("edit.paste", json!({ "page": page }));
    let d = doc(&held.s);
    let pasted: Vec<u32> = d.page(page).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| *id != other).collect();
    let [activity, event] = pasted[..] else { panic!("the paste made {pasted:?}") };
    assert_ne!(activity, held.activity, "the fixture");
    let at = attached_to(d, page, event).unwrap();
    assert_eq!((at.activity, at.side), (activity, Side::Bottom));
    glued_at(d, page, event, (activity, at.point), "pasted");
}

#[test]
fn a_deleted_activity_takes_its_event_and_undo_brings_both_back_attached() {
    let mut held = Held::new("bpmn.task", "top", 0.3);
    let before = doc(&held.s).clone();
    held.run("shape.delete", json!({"ids": [held.activity]}));
    assert!(top(doc(&held.s)).is_empty() && records(doc(&held.s)).is_empty());
    held.run("edit.undo", json!({}));
    assert_eq!(doc(&held.s), &before);
    held.is_at(Side::Top, 0.3, "after the undo");
    held.run("edit.redo", json!({}));
    assert!(top(doc(&held.s)).is_empty());
}

#[test]
fn a_deleted_event_leaves_its_activity_and_no_record() {
    let mut held = Held::new("bpmn.task", "top", 0.3);
    held.run("shape.delete", json!({"ids": [held.event]}));
    let d = doc(&held.s);
    assert_eq!(top(d), [held.activity]);
    assert!(records(d).is_empty());
    assert!(attached_events(d, 1, held.activity).is_empty());
}

#[test]
fn an_event_that_a_lock_keeps_is_attached_to_nothing_once_its_activity_is_deleted() {
    let mut held = Held::new("bpmn.task", "top", 0.3);
    held.run("sheet.set_cell", json!({"id": held.event, "cell": "LockDelete", "formula": "1"}));
    let was = held.place();
    held.run("shape.delete", json!({"ids": [held.activity]}));
    assert_eq!(top(doc(&held.s)), [held.event], "the lock keeps the event");
    assert_eq!(held.place(), was, "where it was");
    held.is_free("its activity is gone");
}

#[test]
fn a_copy_of_an_expanded_sub_process_has_a_copy_of_the_event_on_its_edge() {
    let mut held = Held::new("bpmn.expanded-sub-process", "bottom", 0.8);
    let were = top(doc(&held.s));
    held.run("shape.duplicate", json!({"ids": [held.activity]}));
    let d = doc(&held.s);
    let copies = new_shapes(d, &were);
    assert_eq!(copies.len(), 2, "{copies:?}");
    let is_expanded = |id: &u32| num(d, *id, "Width") > 1.0;
    let (activity, event) = (*copies.iter().find(|id| is_expanded(id)).unwrap(), *copies.iter().find(|id| !is_expanded(id)).unwrap());
    let named = codes(d, event);
    assert_eq!((named.get(&4), named.get(&10)), (Some(&vec![activity]), Some(&vec![activity])), "{named:?}");
    super::assert_at(super::middle(d, event), on_side(d, activity, Side::Bottom, 0.8), "on the edge of the copy");
}
