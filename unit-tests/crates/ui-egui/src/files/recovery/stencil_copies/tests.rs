//! The tests of the copies of a drawing's stencils: each is its own stencil's, and what is kept of one goes with it.

use super::*;
use diacraft_engine::doc::Document;
use diacraft_testkit::fixtures::blank_session;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn a_stencil_that_is_forgotten_leaves_nothing_of_it_and_the_others_stay() {
    let mut copies = StencilCopies::default();
    for id in ["one", "two"] {
        copies.of(id).keep_unconfirmed();
        copies.stood_at(id, PathBuf::from(id));
    }
    assert!(!copies.is_stored("one"), "a copy that waits for its first write is not in the store");
    copies.forget("one");
    assert_eq!(copies.ids().collect::<Vec<_>>(), ["two"]);
    assert_eq!((copies.place("one"), copies.place("two")), (None, Some(Path::new("two"))));
    assert!(!copies.of("one").unconfirmed, "a stencil that takes the id later starts anew");
}

/// The copies of a drawing's stencils are due at once when the drawing goes to the back, as the drawing's own is: what the store holds already is not.
#[test]
fn the_changed_stencils_of_a_drawing_that_goes_to_the_back_are_due_at_once() {
    let mut session = blank_session();
    let made = session.execute("stencil.new", &json!({"units": "us"})).unwrap();
    let id = made["id"].as_str().unwrap();
    session.execute("shape.drop", &json!({"page": 1, "master": "rectangle", "x": 2, "y": 2})).unwrap();
    session.execute("master.from_shapes", &json!({"stencil": id, "page": 1, "shapes": [1], "name": "Crate"})).unwrap();
    let (now, wait) = (Duration::from_secs(100), Duration::from_secs(600));
    let mut copies = StencilCopies::default();
    let other = Arc::new(Document::new_blank());
    copies.of(id).saved_version = Arc::downgrade(&other).into();
    copies.of(id).due_after(now, wait);
    copies.of("closed").due_after(now, wait);
    copies.drawing_was_hidden(&session);
    assert_eq!(copies.of(id).due_in(now, wait), None, "the stencil's changes are due");
    assert_eq!(copies.of("closed").due_in(now, wait), Some(wait), "a stencil that is not open has none");
}
