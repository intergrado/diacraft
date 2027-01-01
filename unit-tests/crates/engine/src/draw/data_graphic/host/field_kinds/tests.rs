//! How often the shapes of a drawing are read to ask what kind the fields of an edit's items are, counted.

use serde_json::{Value as Json, json};

use crate::Session;
use crate::tally::draw::{kind_shapes_read, reset};

fn run(s: &mut Session, command: &str, params: Json) -> Json {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// The shapes read while a data graphic of `items` Color by Value items, whose fields no shape holds, is made in a drawing of four rectangles that hold Cost.
fn read_for(items: u32) -> usize {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    for n in 0..4 {
        let said = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0 + f64::from(n), "y": 4.0}));
        run(&mut s, "shapedata.define", json!({"id": said["id"], "fields": [{"label": "Cost", "name": "Cost", "type": "number", "value": "12"}]}));
    }
    let list: Vec<Json> = (0..items)
        .map(|n| {
            json!({"type": "color_by_value", "field": format!("{{Absent {n}}}"), "coloring_method": "range",
                "assignments": [{"from": 0, "to": 50, "fill": "#ff0000"}]})
        })
        .collect();
    reset();
    run(&mut s, "data_graphic.define", json!({"name": "Heat", "items": list}));
    kind_shapes_read()
}

#[test]
fn the_shapes_of_a_drawing_are_read_once_for_all_the_items_of_an_edit() {
    let one = read_for(1);
    assert!(one >= 4, "each rectangle is read: {one}");
    assert_eq!(read_for(5), one, "five items read what one does");
}
