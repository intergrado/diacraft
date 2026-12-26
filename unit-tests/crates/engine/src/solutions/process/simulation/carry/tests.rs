use diacraft_doc::{Cell, CellAddr, RowKey, Value};

use super::*;

fn drawing(rows: &[&str], simulation: bool) -> Document {
    let mut doc = Document::empty();
    for row in rows {
        let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
        Arc::make_mut(&mut doc.sheet).set_cell(&addr, Cell::constant(Value::from_text("x")).with_unit("STR")).unwrap();
    }
    if simulation {
        assert!(doc.set_diacraft_child_as_given(CHILD, Some(Vec::new())));
    }
    doc
}

#[test]
fn a_copy_of_a_drawing_with_a_simulation_holds_the_rows_of_its_resources_and_no_other() {
    let rows = ["BpmnResources", "BpmnResource_1", "BpmnResourceNext", "Scale"];
    let held = resource_sheet(&drawing(&rows, true)).unwrap();
    let kept: Vec<&str> = held.section(&SectionKey::new("User", None)).unwrap().rows.iter().filter_map(|row| row.name.as_deref()).collect();
    assert_eq!(kept, ["BpmnResources", "BpmnResource_1", "BpmnResourceNext"]);
    assert!(resource_sheet(&drawing(&rows, false)).is_none(), "a drawing with no simulation costs a copy nothing");
}

#[test]
fn a_drawing_with_no_entry_of_the_shapes_has_no_data_for_a_fragment() {
    let doc = drawing(&[], true);
    let shapes = BTreeSet::from([(1, 2)]);
    assert!(data_of(&doc, &shapes, false).is_none());
    assert!(matches!(values_of(&Document::empty(), &shapes), Values::Absent));
}

#[test]
fn what_was_left_out_is_said_in_one_line() {
    assert_eq!(no_scenario(1, "Today"), "The simulation values of 1 shape were left out: this drawing has no scenario named Today.");
    assert_eq!(no_scenario(3, "Two clerks"), "The simulation values of 3 shapes were left out: this drawing has no scenario named Two clerks.");
    assert_eq!(no_resource("Finance"), "The need for Finance was left out: this drawing has no resource named Finance.");
}
