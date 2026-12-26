//! Drawings with a list of resources and with activities, made row by row.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, SectionKey, Value};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

/// `doc` with the User rows `rows` on its own sheet, each with its value.
pub(super) fn with_rows(mut doc: Document, rows: &[(&str, &str)]) -> Document {
    let sheet = Arc::make_mut(&mut doc.sheet);
    for (row, value) in rows {
        let cell = Cell::constant(Value::from_text(value)).with_unit("STR");
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell).unwrap();
    }
    doc
}

/// A blank drawing whose own sheet has the User rows `rows`, each with its value.
pub(super) fn drawing(rows: &[(&str, &str)]) -> Document {
    with_rows(Document::new_blank(), rows)
}

/// The User rows of the drawing's own sheet with their values, in the order of their names.
pub(super) fn rows_of(doc: &Document) -> Vec<(String, String)> {
    let section = doc.sheet.section(&SectionKey::new("User", None));
    let rows = section.into_iter().flat_map(|section| section.rows.iter()).filter(|row| !row.del);
    let mut rows: Vec<(String, String)> = rows
        .map(|row| {
            let value = row.cells.get("Value").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
            (row.name.as_deref().unwrap_or_default().to_owned(), value.unwrap_or_default())
        })
        .collect();
    rows.sort();
    rows
}

/// A task with the Shape Data rows `rows`, each with its value.
pub(super) fn task(id: u32, rows: &[(&str, &str)]) -> ShapeBuilder {
    let task = ShapeBuilder::new(id).row_cell("User", None, RowKey::name("msvShapeCategories"), "Value", "Task").row_cell(
        "Property",
        None,
        RowKey::name("BpmnElementType"),
        "Value",
        "Sub-Process",
    );
    rows.iter().fold(task, |task, (row, value)| {
        task.row_cell("Property", None, RowKey::name(row), "Value", value).row_cell("Property", None, RowKey::name(row), "Type", "4")
    })
}

/// Page 0 with task 1 and the group 2, which holds task 3, and the background page 4 with task 1. Each has Clerk in one role, and the list holds Clerk and Finance. A shape that is no activity
/// has a row of the same name.
pub(super) fn three_tasks() -> Document {
    let plain = ShapeBuilder::new(5).row_cell("Property", None, RowKey::name("BpmnConsulted"), "Value", "Clerk");
    let group = ShapeBuilder::new(2).group().child(task(3, &[("BpmnInformed", "Finance; clerk")]));
    let front = PageBuilder::new().shape(task(1, &[("BpmnResponsible", "Clerk"), ("BpmnConsulted", "Boss")])).shape(group).shape(plain);
    let back = PageBuilder::new().background().shape(task(1, &[("BpmnAccountable", "Clerk")]));
    let doc = DocBuilder::new().page(0, front).page(4, back).build();
    with_rows(doc, &[("BpmnResources", "Clerk;Finance"), ("BpmnResource_1", "Clerk"), ("BpmnResource_2", "Finance")])
}
