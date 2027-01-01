//! The pictures of the fill patterns that a save draws, counted.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Master, Value};
use serde_json::json;

use crate::Session;
use crate::tally::io;

/// **A save over the memory it may hold is refused before any fill tile is drawn** (up to 256 pictures that a refused save would draw for nothing).
#[test]
fn a_save_over_its_memory_draws_no_pattern_tile() {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.draw", &json!({ "page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]] })).unwrap();
    let mut doc = s.document().unwrap().clone();
    doc.add_master(Master { id: 77, name: Some(Arc::from("Gx1")), name_u: Some(Arc::from("Gx1")), pattern_flags: Some(4), ..Master::default() })
        .unwrap();
    // A shape wears the pattern: a pattern that no shape wears has no picture.
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("FillPattern"), Cell::with_formula("USE(\"Gx1\")", Some(Value::from_text("254"))));
    let (doc, s) = (Arc::new(doc), s.save_inputs().unwrap());
    let save = || super::super::save::save_model("file.save_as", &s, &doc, diacraft_odg::Variant::Drawing, Default::default()).map(|_| ());
    // The control: a save with the memory it has draws the tile.
    io::reset();
    save().unwrap();
    assert_eq!(io::tiles_drawn(), 1, "the counter counts the one pattern master");
    io::reset();
    io::set_memory_override(Some(0));
    let refused = save().expect_err("a save over its memory is refused").to_string();
    io::set_memory_override(None);
    assert!(refused.contains("memory"), "{refused}");
    assert_eq!(io::tiles_drawn(), 0, "and no tile was drawn");
}
