//! What the drawings of these tests are made with beside the commands that the other tests of the writer have.

use serde_json::{Value, json};

use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::run;

/// The middle of the shape `id`, in inches.
pub(super) fn middle(d: &mut Drawing, page: u32, id: u32) -> [f64; 2] {
    let told = run(&mut d.s, "shape.placement", json!({"page": page, "ids": [id]}));
    let shape = &told["shapes"][0];
    let of = |at: &str, size: &str| shape[at].as_f64().unwrap() - shape["pin"][at].as_f64().unwrap() + shape[size].as_f64().unwrap() / 2.0;
    [of("x", "width"), of("y", "height")]
}

/// Drops the BPMN master `master` in the lane, or the other container, `container`, `right` inches to the right of its middle. It stands in it by its place and by its record, for a file
/// has places alone.
pub(super) fn drop_in(d: &mut Drawing, [page, container]: [u32; 2], master: &str, text: &str, right: f64) -> u32 {
    let [x, y] = middle(d, page, container);
    let id = d.drop_at(page, master, text, [x + right, y]);
    run(&mut d.s, "container.add_member", json!({"page": page, "ids": [id], "container": container}));
    id
}

/// A pool with the text `text`, its middle `y` inches up, whose lanes are called `names`. → its frame and its lanes.
pub(super) fn pool(d: &mut Drawing, page: u32, text: &str, y: f64, names: &[&str]) -> (u32, Vec<u32>) {
    let (frame, first) = d.pool(page, text, y);
    for _ in 1..names.len() {
        run(&mut d.s, "swimlane.insert", json!({"page": page, "lane": first, "where": "after"}));
    }
    let lanes = d.lanes(page, frame);
    for (lane, name) in lanes.iter().zip(names) {
        d.write(page, *lane, name);
    }
    (frame, lanes)
}

/// Adds the rows `added` to the Shape Data of the shape `id`, which keeps those that it has.
pub(super) fn add_rows(d: &mut Drawing, page: u32, id: u32, added: &[Value]) {
    let told = run(&mut d.s, "shapedata.list", json!({"page": page, "id": id, "hidden": true}));
    let mut fields: Vec<Value> = told["fields"].as_array().unwrap().iter().map(|field| json!({"row": field["row"]})).collect();
    fields.extend_from_slice(added);
    run(&mut d.s, "shapedata.define", json!({"page": page, "id": id, "fields": fields}));
}
