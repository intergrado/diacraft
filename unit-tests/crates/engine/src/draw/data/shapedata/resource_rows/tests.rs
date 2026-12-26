use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, RowKey, Value};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::draw::shapedata::{Kind, apply_at, read_at};

const ROW: &str = "BpmnConsulted";

/// Shape 1 with the row Consulted, a variable list that holds `Boss`, in a drawing whose list is Finance and Case Clerk. It is a task, or for `false` no BPMN shape.
fn drawing(is_task: bool) -> Document {
    let row = || RowKey::name(ROW);
    let mut shape = ShapeBuilder::new(1).row_cell("Property", None, row(), "Value", "Boss").row_cell("Property", None, row(), "Type", "4").row_cell(
        "Property",
        None,
        row(),
        "Format",
        "Boss",
    );
    if is_task {
        shape = shape.row_cell("User", None, RowKey::name("msvShapeCategories"), "Value", "Task").row_cell(
            "Property",
            None,
            RowKey::name("BpmnElementType"),
            "Value",
            "Sub-Process",
        );
    }
    let mut doc = DocBuilder::new().page(0, PageBuilder::new().shape(shape)).build();
    let sheet = Arc::make_mut(&mut doc.sheet);
    for (row, value) in [("BpmnResource_1", "Finance"), ("BpmnResource_2", "Case Clerk")] {
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), Cell::constant(Value::from_text(value))).unwrap();
    }
    doc
}

/// What typing `value` into the row makes of it: its value and its list, or the refusal in words.
fn typed(is_task: bool, value: &str) -> Result<(String, String), String> {
    let mut doc = drawing(is_task);
    let at = ShapeRef { owner: Owner::Page(0), path: vec![0] };
    let spec = FieldSpec { row: Some(ROW.to_owned()), value: Some(value.to_owned()), ..FieldSpec::default() };
    apply_at(&mut doc, &at, &[spec], false, false).map_err(|problem| problem.message)?;
    let field = read_at(&doc, &at).unwrap().fields.into_iter().find(|field| field.row == ROW).unwrap();
    assert_eq!(field.kind, Kind::VariableList);
    Ok((field.value, field.format))
}

fn held(value: &str, format: &str) -> Result<(String, String), String> {
    Ok((value.to_owned(), format.to_owned()))
}

#[test]
fn names_of_the_list_are_written_as_it_spells_them_and_each_once() {
    assert_eq!(typed(true, "finance; case clerk;FINANCE"), held("Finance;Case Clerk", "Boss"));
    assert_eq!(typed(true, ""), held("", "Boss"));
}

#[test]
fn a_name_that_the_list_lacks_is_refused_and_one_that_is_there_already_stays() {
    let words = "The drawing has no resource named Lawyer. Add it under Process › Resources.";
    assert_eq!(typed(true, "Finance;Lawyer"), Err(words.to_owned()));
    assert_eq!(typed(true, "Boss"), held("Boss", "Boss"));
}

#[test]
fn a_row_of_the_same_name_on_another_shape_is_a_variable_list_as_any() {
    assert_eq!(typed(false, "Lawyer"), held("Lawyer", "Boss;Lawyer"));
}
