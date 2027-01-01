//! House of Quality's Ratings: the number typed into it shows once Show value asks for it.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::support::native_common::Dir;
use crate::{blank_session, run};

fn hides_text(s: &Session, id: u32) -> bool {
    let d = s.document().unwrap();
    let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).expect("the shape"));
    let found = Resolver::new(d).resolve(&at, &CellAddr::direct("HideText")).expect("HideText");
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).expect("a number") != 0.0
}

/// Whether the page's picture writes the word `9`.
fn draws_nine(s: &mut Session, dir: &Dir, name: &str) -> bool {
    run(s, "file.export", json!({"path": dir.path(name)}));
    let svg = String::from_utf8(dir.read(name)).unwrap();
    svg.contains(">9</")
}

#[test]
fn ratings_draws_its_number_while_show_value_is_ticked_and_not_after_a_drop() {
    let dir = Dir::new();
    let mut s = blank_session();
    let answer = run(&mut s, "shape.drop", json!({"master": "house-of-quality.ratings", "page": 1, "x": 4.0, "y": 4.0}));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    assert!(hides_text(&s, id), "a drop hides the number");
    run(&mut s, "shape.set_text", json!({"id": id, "text": "9"}));
    assert!(!draws_nine(&mut s, &dir, "typed.svg"), "typed, not yet shown");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "ShowText"}));
    assert!(!hides_text(&s, id), "ticked");
    assert!(draws_nine(&mut s, &dir, "shown.svg"), "the frame draws the number");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "ShowText"}));
    assert!(hides_text(&s, id), "cleared");
    assert!(!draws_nine(&mut s, &dir, "hidden.svg"), "cleared, no number");
}
