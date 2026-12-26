//! A named row of a section that is also read by its place (Connection Points, Controls, Actions) is read by that place by the instances of the master it comes from, which
//! the edit of the master's sheet does not follow: on a master it is not put before another row, and only the last one is deleted. A shape of a page takes either.

use diacraft_doc::RowKey;
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::sheetview::sheet_cross_pages::session_of;
use crate::{check_session, run, snapshot};

/// The shape with the named connection points `names`, one beside the other.
fn pointed(shape: ShapeBuilder, names: &[&str]) -> ShapeBuilder {
    let shape = shape.cell_u("Width", "4", "IN").cell_u("Height", "2", "IN").cell_u("PinY", "4", "IN");
    names.iter().zip(["0.5", "1.5", "2.5", "3.5"]).fold(shape, |shape, (name, x)| {
        shape.row_cell("Connection", None, RowKey::name(name), "X", x).row_cell("Connection", None, RowKey::name(name), "Y", "1")
    })
}

/// A master whose shape 5 has the points `a`, `b`, `c` and `d`, two instances of it (10 and 11) and a shape of the page (20) with points of its own, and a connector from the third point of
/// 10 to the first of 11: the session and the connector's `ID`.
fn drawing() -> (Session, u32) {
    let master = MasterBuilder::new().name("Pointed").shape(pointed(ShapeBuilder::new(5).cell_u("PinX", "1", "IN"), &["a", "b", "c", "d"]));
    let instance = |id: u32, x: &str| ShapeBuilder::new(id).master(1).cell_u("PinX", x, "IN").cell_u("PinY", "4", "IN");
    let own = pointed(ShapeBuilder::new(20).cell_u("PinX", "14", "IN"), &["x", "y", "z"]);
    let page = PageBuilder::new().name("Page-1").shape(instance(10, "3")).shape(instance(11, "9")).shape(own);
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, page).build());
    let added = run(&mut s, "connector.add", json!({"from": {"id": 10, "point": 2}, "to": {"id": 11, "point": 0}}));
    let connector = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    (s, connector)
}

/// What the connector's begin is glued to: the `Connect` row's shape, part and cell, and the formula of `BeginX`.
fn glue(s: &mut Session, connector: u32) -> (Option<(u32, Option<u32>, String)>, Value) {
    let page = doc(s).pages.get(0).unwrap();
    let row = page.connects.iter().find(|c| c.from_sheet == connector && c.from_cell.as_deref() == Some("BeginX"));
    let glued = row.map(|c| (c.to_sheet, c.to_part, c.to_cell.as_deref().unwrap_or("").to_owned()));
    (glued, run(s, "sheet.cell", json!({"id": connector, "cell": "BeginX"}))["formula"].clone())
}

/// `sheet.add_row` or `sheet.delete_row` on the master's shape, or the words of the refusal.
fn on_master(s: &mut Session, command: &str, extra: Value) -> Result<Value, String> {
    let mut params = json!({"master": 1, "id": 5, "section": "Connections"});
    if let (Some(map), Some(more)) = (params.as_object_mut(), extra.as_object()) {
        map.extend(more.clone());
    }
    s.execute(command, &params).map_err(|e| e.to_string())
}

/// The names of the connection points of the sheet `params` names.
fn points(s: &mut Session, params: Value) -> Vec<Value> {
    let read = run(s, "sheet.read", params);
    read["lines"].as_array().unwrap().iter().filter(|l| l["kind"] == "row").map(|l| l["row"]["key"].clone()).collect()
}

fn master_points(s: &mut Session) -> Vec<Value> {
    points(s, json!({"master": 1, "id": 5, "sections": ["Connections"]}))
}

#[test]
fn a_named_point_is_not_put_before_another_on_a_master_and_the_glue_of_its_instances_holds() {
    let (mut s, connector) = drawing();
    let before = glue(&mut s, connector);
    assert_eq!(before.0, Some((10, Some(102), "Connections.X3".to_owned())));
    let untouched = snapshot(&s);
    for (place, words) in [(json!({"after": "a"}), "after row a"), (json!({"before": "c"}), "after row b"), (json!({"before": "a"}), "before row a")]
    {
        let refusal = on_master(&mut s, "sheet.add_row", place.clone()).expect_err("a point put before another");
        let wanted = format!("rows of Connections {words} are numbered by the instances of this master: add the row at the end");
        assert!(refusal.contains(&wanted), "{place}: {refusal}");
        assert_eq!(snapshot(&s), untouched, "{place} changes nothing");
    }
    // At the end it goes in, said as the end or as after the last point, and the connector stays on the third point.
    on_master(&mut s, "sheet.add_row", json!({"name": "e"})).unwrap();
    on_master(&mut s, "sheet.add_row", json!({"name": "f", "after": "e"})).unwrap();
    assert_eq!(master_points(&mut s), ["a", "b", "c", "d", "e", "f"]);
    assert_eq!(glue(&mut s, connector), before);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn only_the_last_named_point_of_a_master_is_deleted() {
    let (mut s, connector) = drawing();
    let before = glue(&mut s, connector);
    let untouched = snapshot(&s);
    for row in ["a", "c"] {
        let refusal = on_master(&mut s, "sheet.delete_row", json!({"row": row})).expect_err("a point with points after it");
        let wanted = format!("rows of Connections after row {row} are numbered by the instances of this master: only the last row can be deleted");
        assert!(refusal.contains(&wanted), "{row}: {refusal}");
        assert_eq!(snapshot(&s), untouched, "{row} changes nothing");
    }
    on_master(&mut s, "sheet.delete_row", json!({"row": "d"})).unwrap();
    assert_eq!(master_points(&mut s), ["a", "b", "c"]);
    assert_eq!(glue(&mut s, connector), before);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_of_a_page_takes_a_named_point_in_the_middle_as_ever() {
    let (mut s, _) = drawing();
    let own = |s: &mut Session| points(s, json!({"id": 20, "sections": ["Connections"]}));
    run(&mut s, "sheet.add_row", json!({"id": 20, "section": "Connections", "after": "x", "name": "inserted"}));
    assert_eq!(own(&mut s), ["x", "inserted", "y", "z"]);
    run(&mut s, "sheet.delete_row", json!({"id": 20, "section": "Connections", "row": "x"}));
    assert_eq!(own(&mut s), ["inserted", "y", "z"]);
    assert_eq!(check_session(&s), Ok(()));
}
