//! A connector that is made a flow has what the Sequence Flow master has, cell for cell, so that a menu, a rule or another program finds the same in both.

use std::collections::BTreeMap;

use diacraft_doc::{Cell, SectionKey, Shape, Sheet};
use serde_json::json;

use super::dress_as_flow;
use crate::Session;

type Cells = BTreeMap<String, String>;

/// What a cell says: its formula, or the constant it holds.
fn said(cell: &Cell) -> String {
    match (cell.formula.text(), &cell.value) {
        (Some(formula), _) => format!("={formula}"),
        (None, Some(value)) => value.text().to_string(),
        (None, None) => String::new(),
    }
}

/// The rows of a section by name, each with its cells that say something.
fn rows_of(sheet: &Sheet, section: &str) -> BTreeMap<String, Cells> {
    let held = sheet.section(&SectionKey::new(section, None)).unwrap_or_else(|| panic!("no section {section}"));
    let cells = |row: &diacraft_doc::Row| {
        row.cells.iter().map(|(name, cell)| (name.as_str().to_owned(), said(cell))).filter(|(_, says)| !says.is_empty()).collect()
    };
    held.rows.iter().map(|row| (row.name.as_deref().unwrap_or_default().to_owned(), cells(row))).collect()
}

/// The shape of the master that a dropped Sequence Flow is an instance of.
fn sequence_flow() -> Shape {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({ "master": "bpmn.sequence-flow", "stencil": "bpmn", "page": 1, "x": 5.0, "y": 5.0 })).unwrap();
    let doc = session.document().unwrap();
    let page = doc.pages.iter().next().unwrap();
    let dropped = page.shapes.iter().next().unwrap();
    let master = doc.master(dropped.master.unwrap()).unwrap();
    Shape::clone(master.shapes.iter().next().unwrap())
}

#[test]
fn a_flow_line_has_the_rows_and_the_menu_of_the_sequence_flow() {
    let master = sequence_flow();
    let mut line = Shape::new(1);
    dress_as_flow(&mut line);
    for section in ["Property", "Actions"] {
        assert_eq!(rows_of(&line.sheet, section), rows_of(&master.sheet, section), "{section}");
    }
    let category = |sheet: &Sheet| rows_of(sheet, "User").remove("msvShapeCategories");
    assert_eq!(category(&line.sheet), category(&master.sheet));
    assert_eq!(rows_of(&line.sheet, "User").len(), 1, "the rows of the master's text handle belong to the master");
}

#[test]
fn a_flow_line_is_drawn_by_the_formulas_of_the_sequence_flow() {
    let master = sequence_flow();
    let mut line = Shape::new(1);
    dress_as_flow(&mut line);
    for cell in ["LinePattern", "BeginArrow", "EndArrow"] {
        let of = |sheet: &Sheet| sheet.cell(cell).map(said).unwrap_or_default();
        assert!(of(&line.sheet).starts_with('='), "{cell} follows the kind");
        assert_eq!(of(&line.sheet), of(&master.sheet), "{cell}");
    }
}
