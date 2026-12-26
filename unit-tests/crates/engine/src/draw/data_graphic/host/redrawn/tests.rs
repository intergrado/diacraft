//! Which shapes have their data graphic drawn again, counted.

use serde_json::{Value as Json, json};

use super::*;
use crate::Session;
use crate::tally::draw::{graphics_drawn_again, reset};

pub(super) fn run(s: &mut Session, command: &str, params: Json) -> Json {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn id_of(said: &Json, key: &str) -> u32 {
    said[key].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| panic!("no {key} in {said}"))
}

/// A new drawing with `count` rectangles that hold Cost, all but the first with a data graphic of Cost and Owner; their ids.
pub(super) fn drawing(count: u32) -> (Session, Vec<u32>) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let ids: Vec<u32> = (0..count)
        .map(|n| {
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0 + f64::from(n), "y": 4.0})), "id");
            run(&mut s, "shapedata.define", json!({"id": id, "fields": [{"label": "Cost", "name": "Cost", "type": "number", "value": "12"}]}));
            id
        })
        .collect();
    run(&mut s, "data_graphic.define", json!({"name": "Both", "items": [{"type": "text", "field": "{Cost}"}, {"type": "text", "field": "{Owner}"}]}));
    if let Some((_, given)) = ids.split_first().filter(|(_, given)| !given.is_empty()) {
        run(&mut s, "data_graphic.apply", json!({"graphic": "Both", "ids": given}));
    }
    (s, ids)
}

#[test]
fn a_change_of_shape_draws_the_graphic_of_each_changed_shape_once_and_of_no_other() {
    let (mut s, ids) = drawing(4);
    reset();
    run(&mut s, "shape.change", json!({"ids": [ids[0], ids[1], ids[3]], "master": "ellipse"}));
    assert_eq!(graphics_drawn_again(), 2, "the first has none, and the third was not changed");
}

#[test]
fn a_shape_that_names_no_graphic_of_the_drawing_is_not_drawn_again() {
    let (mut s, ids) = drawing(2);
    run(&mut s, "sheet.set_cell", json!({"id": ids[1], "cell": "User.visDGDisplayFormat", "formula": "USE({00000000-0000-0000-0000-000000000000})"}));
    let mut doc = s.document().expect("a drawing is open").clone();
    let was = doc.clone();
    assert_eq!(draw_again(&mut doc, 1, &ids, &Had::new(), 0).map_err(|e| e.message), Ok(0));
    assert_eq!(doc, was);
}

/// A value that changes is read by the members' own formulas: no graphic is drawn again, whatever else the edit writes. A field that comes is drawn on the shapes that got it.
#[test]
fn a_change_of_a_value_draws_nothing_again_and_a_late_field_only_the_shapes_that_got_it() {
    let (mut s, ids) = drawing(4);
    reset();
    for id in &ids {
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Cost", "value": "40"}));
    }
    run(&mut s, "shape.move", json!({"ids": ids, "dx": 0.5, "dy": 0.5}));
    run(&mut s, "shapedata.define", json!({"id": ids[1], "fields": [{"row": "Cost"}, {"label": "Town", "name": "Town"}]}));
    assert_eq!(graphics_drawn_again(), 0, "a value, a place, and a field that no item shows");
    for id in ids.iter().take(3) {
        run(&mut s, "shapedata.define", json!({"id": id, "fields": [{"row": "Cost"}, {"label": "Owner", "name": "Owner", "value": "Ann"}]}));
    }
    assert_eq!(graphics_drawn_again(), 2, "the first shape has no graphic");
}
