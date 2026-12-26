use super::*;
use crate::{CellEdit, Owner, Page, ShapeRef, SharedVec, Value, WriteOrigin};

const AT_POINT: &str = "PNTX(LOCTOLOC(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y3),Sheet.1!Width,Width))";
const AT_ANOTHER_POINT: &str = "PNTX(LOCTOLOC(PNT(Sheet.1!Connections.X4,Sheet.1!Connections.Y4),Sheet.1!Width,Width))";

fn formula(text: &str) -> CellEdit {
    CellEdit::Formula { formula: Arc::new(diacraft_formula::parse(text)), value: Some(Value::from_text("1")) }
}

fn record(from: u32, from_cell: &str, to_cell: &str) -> Connect {
    Connect { from_sheet: from, from_cell: Some(Arc::from(from_cell)), to_sheet: 1, to_cell: Some(Arc::from(to_cell)), ..Connect::default() }
}

/// A page of the activity 1 and the shape 2, whose handle holds the formulas `x` and `y` and whose element type is `kind`.
fn page_of(kind: &str, (x, y): (&str, &str), records: Vec<Connect>) -> Document {
    let mut page = Page::new(0, "Page");
    for id in [1, 2] {
        page.shapes.push(Arc::new(Shape::new(id)));
    }
    page.connects = Connects::from_vec(records);
    let mut doc = Document::new_blank();
    doc.pages = SharedVec::from_vec(vec![Arc::new(page)]);
    let event = SheetRef::Shape(ShapeRef::top(Owner::Page(0), 1));
    let kind_cell = CellAddr::in_row("Property", None, RowKey::name("BpmnElementType"), "Value");
    doc.write_cell(&event, &kind_cell, CellEdit::Value(Value::from_text(kind)), WriteOrigin::Automation).unwrap();
    for (cell, text) in [("X", x), ("Y", y)] {
        doc.write_cell(&event, &CellAddr::in_row("Control", None, RowKey::name(HANDLE_ROW), cell), formula(text), WriteOrigin::Automation).unwrap();
    }
    doc
}

fn records_left(doc: &mut Document) -> usize {
    drop_loose(doc);
    doc.page(0).unwrap().connects.len()
}

#[test]
fn a_record_whose_handle_names_its_point_in_both_cells_is_kept() {
    let mut doc = page_of("Event", (AT_POINT, AT_POINT), vec![record(2, HANDLE_CELL, "Connections.X3")]);
    assert_eq!(records_left(&mut doc), 1);
    let glue = HandleGlue::of_connect(doc.page(0).unwrap().connects.iter().next().unwrap()).unwrap();
    assert_eq!((glue.to, glue.row()), (1, Some(3)));
}

#[test]
fn a_record_whose_handle_holds_other_formulas_is_dropped() {
    for (x, y) in [("Width*0.5", "Height*-0.302"), (AT_POINT, "Height*-0.302"), (AT_ANOTHER_POINT, AT_ANOTHER_POINT)] {
        let mut doc = page_of("Event", (x, y), vec![record(2, HANDLE_CELL, "Connections.X3")]);
        assert_eq!(records_left(&mut doc), 0, "{x} and {y}");
    }
}

#[test]
fn a_record_of_another_handle_or_of_a_shape_that_is_no_event_is_kept() {
    let mut gateway = page_of("Gateway", ("Width*0.5", "Height"), vec![record(2, HANDLE_CELL, "Connections.X3")]);
    assert_eq!(records_left(&mut gateway), 1, "no event");
    let other = [record(2, "Controls.Row_2", "Connections.X3"), record(2, HANDLE_CELL, "PinX"), record(2, "BeginX", "Connections.X3")];
    let mut event = page_of("Event", ("Width*0.5", "Height"), other.to_vec());
    assert_eq!(records_left(&mut event), 3, "another handle, the whole of a shape and an end of a line");
    let mut away = page_of("Event", ("Width*0.5", "Height"), vec![record(9, HANDLE_CELL, "Connections.X3")]);
    assert_eq!(records_left(&mut away), 1, "a shape the page does not hold");
}

#[test]
fn an_event_with_many_records_keeps_the_ones_its_handle_stands_at() {
    let rows = (1..=300).map(|row| record(2, HANDLE_CELL, &format!("Connections.X{}", row % 5 + 1))).collect();
    let mut doc = page_of("Event", (AT_POINT, AT_POINT), rows);
    assert_eq!(records_left(&mut doc), 60);
}

#[test]
fn a_point_is_the_same_in_any_letter_case() {
    let mut doc = page_of("Event", (AT_POINT, AT_POINT), vec![record(2, "controls.row_1", "CONNECTIONS.x3")]);
    assert_eq!(records_left(&mut doc), 1);
}

/// A record of the event 2 to the point `to_cell` of the shape 1, with the part `to_part`.
fn record_to(to_cell: &str, to_part: u32) -> Connect {
    Connect { from_part: Some(HANDLE_PART), to_part: Some(to_part), ..record(2, HANDLE_CELL, to_cell) }
}

/// The number that the record left on the page gives its point, `None` with no record left.
fn number_of_the_point(mut doc: Document) -> Option<u32> {
    drop_loose(&mut doc);
    HandleGlue::of_connect(doc.page(0)?.connects.iter().next()?)?.row()
}

#[test]
fn a_record_is_kept_whose_handle_holds_the_same_point_in_both_cells() {
    let point = "LOC(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y3))";
    assert_eq!(number_of_the_point(page_of("Event", (point, point), vec![record_to("Connections.X3", 102)])), Some(3));
}

#[test]
fn a_point_with_a_name_is_held_by_its_name_and_told_by_its_part() {
    let point = |row: &str| format!("LOC(PNT(Sheet.1!Connections.{row}.X,Sheet.1!Connections.{row}.Y))");
    for row in ["Row_1", "Tally"] {
        let point = point(row);
        // The record names the row, or numbers it.
        for to_cell in [format!("Connections.{row}.X"), "Connections.X3".to_owned()] {
            let doc = page_of("Event", (point.as_str(), point.as_str()), vec![record_to(&to_cell, 102)]);
            assert_eq!(number_of_the_point(doc), Some(3), "{to_cell} and {point}");
        }
    }
    // Another name is another point, and so is a point of another shape.
    let (other, away) = (point("Tally"), "LOC(PNT(Sheet.9!Connections.Tally.X,Sheet.9!Connections.Tally.Y))");
    for (formula, to_cell) in [(other.as_str(), "Connections.Row_1.X"), (away, "Connections.X3"), (away, "Connections.Tally.X")] {
        let doc = page_of("Event", (formula, formula), vec![record_to(to_cell, 102)]);
        assert_eq!(number_of_the_point(doc), None, "{to_cell} and {formula}");
    }
}
