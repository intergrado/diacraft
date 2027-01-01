use std::sync::Arc;

use serde_json::{Value, json};

use super::*;
use crate::memfs;

fn run(s: &mut Session, id: &str, params: Value) {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"));
}

/// How many masters of the drawing are not the very allocation that the model of the file holds, and how many masters it has.
fn masters_apart(s: &Session) -> (usize, usize) {
    let state = s.state.as_ref().expect("a drawing");
    let baseline = state.baseline.as_ref().expect("a saved model");
    let apart = state.doc.masters.iter().filter(|master| !baseline.masters.iter().any(|held| Arc::ptr_eq(held, master))).count();
    (apart, state.doc.masters.len())
}

/// The `.diacraft` writer copies a master's part when the master is the very allocation it wrote. Catches a Save As that leaves the
/// drawing with masters of its own beside those of the saved model, so that every later save writes them anew.
#[test]
fn after_a_save_as_no_master_of_the_drawing_is_apart_from_the_saved_model() {
    memfs::use_on_this_thread(true);
    memfs::clear();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "basic_network"}));
    run(&mut s, "shape.drop", json!({"master": "network.router", "page": 1, "x": 3.0, "y": 4.0}));
    // A list of open stencils that the file records, so that the drawing takes what the save gave the writer.
    run(&mut s, "stencil.close", json!({"id": "computers"}));
    run(&mut s, "stencil.open", json!({"id": "flowchart"}));
    run(&mut s, "file.save_as", json!({"path": "/web/1/family.diacraft"}));
    let (apart, masters) = masters_apart(&s);
    memfs::use_on_this_thread(false);
    assert!(masters > 0, "the drop brought a master");
    assert_eq!(apart, 0, "masters of {masters} that are not the saved model's");
}
