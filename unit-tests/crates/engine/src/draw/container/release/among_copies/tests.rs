//! Unit tests of the ties that a copy on another page keeps.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Sheet, Value};

use super::among_copies;

/// The sheet of a shape with these ties, as a file writes them.
fn sheet(formula: &str) -> Arc<Sheet> {
    let mut sheet = Sheet::default();
    sheet.set_cell(&CellAddr::direct("Relationships"), Cell::with_formula(formula, Some(Value::from_text("0")))).unwrap();
    Arc::new(sheet)
}

/// `DEPENDSON` with this code and these shapes.
fn call(code: u32, ids: &[u32]) -> String {
    let named: String = ids.iter().map(|id| format!(",Sheet.{id}!SheetRef()")).collect();
    format!("DEPENDSON({code}{named})")
}

/// The ties `calls` as a copy keeps them when the shapes `copied` are copied with it; `None` for the very sheet it was.
fn kept(calls: &[String], copied: &[u32]) -> Option<String> {
    let own = sheet(&format!("SUM({})", calls.join(",")));
    let map: HashMap<u32, u32> = copied.iter().map(|id| (*id, id + 100)).collect();
    let copy = among_copies(&own, &map);
    (!Arc::ptr_eq(&own, &copy)).then(|| copy.cell("Relationships").and_then(|cell| cell.formula.text()).unwrap().to_owned())
}

#[test]
fn a_lane_copied_without_its_shapes_stays_in_its_list_and_stays_a_container() {
    let lane = [call(1, &[9, 10]), call(5, &[2])];
    assert_eq!(kept(&lane, &[2, 4]).unwrap(), format!("SUM({},{})", call(1, &[]), call(5, &[2])));
}

#[test]
fn a_list_keeps_the_order_of_the_members_that_come_along() {
    let list = [call(4, &[1]), call(2, &[8, 3, 5])];
    assert_eq!(kept(&list, &[1, 8, 3, 5]), None, "each shape it names is copied");
    assert_eq!(kept(&list, &[8, 5]).unwrap(), format!("SUM({})", call(2, &[8, 5])));
}

#[test]
fn a_container_that_stood_in_another_keeps_its_members() {
    assert_eq!(kept(&[call(1, &[9]), call(4, &[1])], &[9]).unwrap(), format!("SUM({})", call(1, &[9])));
    assert_eq!(kept(&[call(1, &[]), call(4, &[1])], &[]).unwrap(), format!("SUM({})", call(1, &[])), "an empty one is a container still");
}

#[test]
fn a_shape_whose_callout_stays_behind_names_none_and_a_callout_keeps_what_it_points_at() {
    assert_eq!(kept(&[call(5, &[2]), call(1, &[9]), call(3, &[7])], &[2]).unwrap(), format!("SUM({},{})", call(5, &[2]), call(1, &[])));
    // What a callout points at is taken out by the step that frees the end of its leader.
    assert_eq!(kept(&[call(6, &[9])], &[]), None);
    assert_eq!(kept(&[call(4, &[9]), call(6, &[9])], &[]).unwrap(), format!("SUM({})", call(6, &[9])));
}

#[test]
fn a_shape_with_no_tie_left_and_a_formula_that_is_no_list_of_ties_are_left_as_they_are() {
    assert_eq!(kept(&[call(4, &[1])], &[9]), None);
    assert_eq!(kept(&[call(1, &[9, 10]), "3".to_owned()], &[9]), None);
    let bare = Arc::new(Sheet::default());
    assert!(Arc::ptr_eq(&bare, &among_copies(&bare, &HashMap::new())));
}
