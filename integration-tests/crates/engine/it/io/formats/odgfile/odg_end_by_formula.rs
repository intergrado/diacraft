//! **An end of a connector that a person lets go, or whose shape a person deletes, and then glues in the ShapeSheet window by its formulas**:
//! the file holds the formulas as the drawing has them, and an open glues the end to the shape and the point that they name, or to nothing when the page has no shape of that number.
//!
//! The steps are a person's, through the commands: a connector is let go or its shape is deleted, the formulas are typed, the drawing is saved and opened again.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save_loose};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, glued, id_of, open_drawing, rect};

/// The shapes A, B and D and the connector `c`, glued from the right side of A to the left side of B: numbers 1, 2, 3 and 4.
fn joined() -> Drawing {
    let named = |name: &str, frame| {
        let id = name.to_lowercase();
        rect(name, frame, "").replacen("<draw:custom-shape ", &format!(r#"<draw:custom-shape xml:id="{id}" draw:id="{id}" "#), 1)
    };
    Drawing::new().page(&format!(
        "{}{}{}{}",
        named("A", (2.0, 3.0, 4.0, 2.0)),
        named("B", (12.0, 3.0, 4.0, 2.0)),
        named("D", (12.0, 10.0, 4.0, 2.0)),
        glued("c", "a", "b", (6.0, 4.0, 12.0, 4.0))
    ))
}

/// The connections of the first page by the names of their shapes: the end's cell, the shape and the part.
fn connections(doc: &Document) -> Vec<(String, String, u32)> {
    let page = doc.pages.get(0).unwrap();
    let name = |id: u32| page.shapes.iter().find(|s| s.id == id).and_then(|s| s.name_u.as_deref()).unwrap_or("none").to_owned();
    let mut rows: Vec<_> =
        page.connects.iter().map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), name(c.to_sheet), c.to_part.unwrap_or(0))).collect();
    rows.sort();
    rows
}

/// The formula of the cell `cell` of the connector.
fn formula(doc: &Document, cell: &str) -> Option<String> {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id_of(doc, 0, "c")).unwrap();
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell));
    found.and_then(|found| found.value.cell.and_then(|cell| cell.formula.text().map(str::to_owned)))
}

/// Types the formulas that glue the end `end` of the connector to the point `row` (from 1) of the shape of the number `to`.
fn type_glue(s: &mut Session, end: &str, to: u32, row: u32) {
    let id = id_of(s.document().unwrap(), 0, "c");
    let text = format!("PAR(PNT(Sheet.{to}!Connections.X{row},Sheet.{to}!Connections.Y{row}))");
    let writes: Vec<_> = ["X", "Y"].iter().map(|axis| json!({ "id": id, "cell": format!("{end}{axis}"), "formula": text })).collect();
    run(s, "sheet.set_cells", json!({ "writes": writes }));
}

/// Lets the end `end` of the connector go, to a place of the page.
fn let_go(s: &mut Session, end: &str) {
    let id = id_of(s.document().unwrap(), 0, "c");
    run(s, "connector.reconnect", json!({ "id": id, "end": end, "target": { "x": 3.0, "y": 3.0 } }));
}

/// Deletes the shape `name` and leaves its connector.
fn delete(s: &mut Session, name: &str) {
    let id = id_of(s.document().unwrap(), 0, name);
    run(s, "shape.delete", json!({ "ids": [id], "connectors": false }));
}

/// Saves the drawing, opens it again and holds the glue to `want` and the end's formula to the drawing's; a second save is no edit.
#[track_caller]
fn saved_with(dir: &Dir, s: &mut Session, end: &str, want: &[(&str, &str, u32)]) {
    save_loose(s);
    let back = opened(&dir.path("a.odg"));
    let cell = format!("{end}X");
    assert_eq!(formula(back.document().unwrap(), &cell), formula(s.document().unwrap(), &cell));
    let want: Vec<_> = want.iter().map(|(cell, to, part)| ((*cell).to_owned(), (*to).to_owned(), *part)).collect();
    assert_eq!(connections(back.document().unwrap()), want);
    assert_saves_again_as_no_edit(dir, s, "a.odg");
}

/// The formulas name the shape that was deleted, whose number the shape behind it on the page would take.
#[test]
fn a_formula_that_names_the_deleted_shape_glues_the_end_to_no_other() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &joined());
    delete(&mut s, "A");
    type_glue(&mut s, "Begin", 1, 2);
    saved_with(&dir, &mut s, "Begin", &[("EndX", "B", 101)]);
}

/// The formulas name a shape of the page: with every shape in its place, and with one before it deleted.
#[test]
fn a_formula_that_names_a_shape_of_the_page_glues_the_end_to_it() {
    for deleted in [false, true] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &joined());
        if deleted {
            delete(&mut s, "A");
        } else {
            let_go(&mut s, "begin");
        }
        type_glue(&mut s, "Begin", 3, 2);
        saved_with(&dir, &mut s, "Begin", &[("BeginX", "D", 101), ("EndX", "B", 101)]);
    }
}

/// Undo after such a save, and a save again: the shape and the glue are back in the file.
#[test]
fn an_undo_after_the_save_puts_the_glue_back_in_the_file() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &joined());
    let before = connections(s.document().unwrap());
    delete(&mut s, "A");
    type_glue(&mut s, "Begin", 1, 2);
    save_loose(&mut s);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    saved_with(&dir, &mut s, "Begin", &[("BeginX", "A", 103), ("EndX", "B", 101)]);
    assert_eq!(connections(s.document().unwrap()), before);
}

/// A connector of the file is glued to another in the same save that a shape before them is deleted in: DiaCraft's data names the other by its number.
#[test]
fn a_connector_glued_to_another_stays_so_when_a_shape_before_them_is_deleted() {
    let dir = Dir::new();
    let more = r#"<draw:connector draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="k" draw:type="line" svg:x1="3cm" svg:y1="20cm" svg:x2="9cm" svg:y2="22cm" svg:d="M3000 20000L9000 22000" svg:viewBox="0 0 6001 2001"><text:p/></draw:connector>"#;
    let mut drawing = joined();
    drawing.pages.insert_str(drawing.pages.rfind("</draw:page>").unwrap(), more);
    let mut s = open_drawing(&dir, &drawing);
    delete(&mut s, "D");
    let (c, k) = (id_of(s.document().unwrap(), 0, "c"), id_of(s.document().unwrap(), 0, "k"));
    run(&mut s, "connector.reconnect", json!({ "id": k, "end": "end", "target": { "id": c, "x": 9.0 / 2.54, "y": 25.7 / 2.54 } }));
    let want = connections(s.document().unwrap());
    save_loose(&mut s);
    assert_eq!(connections(opened(&dir.path("a.odg")).document().unwrap()), want);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}
