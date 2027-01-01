//! The two `User` rows of an activity that other shapes and other programs read, `BpmnNumIconsVisible` and `msvShapeCategories`, follow its kind: 1 and
//! "Collapsed Sub-Process" while it is a sub-process, 0 and "Task" as a Task.

use super::activity::choose;
use super::figures::{FILES, reopened};
use super::*;
use crate::stencil::flowchart_tests::Dir;

/// The three masters that convert, with the menu row that gives each the other kind.
const CONVERTS: [(&str, &str); 3] = [("bpmn.task", "CollapsedSubProcess"), ("bpmn.sub-process", "Task"), ("bpmn.call-activity", "Task")];

/// What the two rows hold for a kind, by the word of `BpmnActivityType`.
fn rows_of(kind: &str) -> (f64, String) {
    if kind == "Sub-Process" { (1.0, "Collapsed Sub-Process".to_owned()) } else { (0.0, "Task".to_owned()) }
}

/// What `sheet.cell` answers of a cell of the shape.
fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    let page = first_page(s);
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": name }))
}

/// The values of the two `User` rows of a shape.
fn user_rows(s: &mut Session, id: u32) -> (f64, String) {
    let icons = cell(s, id, "User.BpmnNumIconsVisible")["value"].clone();
    let category = cell(s, id, "User.msvShapeCategories")["value"].clone();
    (
        icons.as_f64().unwrap_or_else(|| panic!("{icons} is no number")),
        category.as_str().unwrap_or_else(|| panic!("{category} is no text")).to_owned(),
    )
}

/// The word of the shape's `BpmnActivityType`.
fn kind_of(s: &mut Session, id: u32) -> String {
    cell(s, id, "Prop.BpmnActivityType")["value"].as_str().unwrap().to_owned()
}

/// Whether a formula of the shape finds `word` among its categories.
fn has_category(s: &mut Session, id: u32, word: &str) -> bool {
    let page = first_page(s);
    let asks = format!("IF(HASCATEGORY(\"{word}\"),\"yes\",\"no\")");
    run(s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "Prop.BpmnDocumentation", "formula": asks }));
    cell(s, id, "Prop.BpmnDocumentation")["value"] == "yes"
}

#[test]
fn a_converted_activity_holds_the_marker_count_and_the_category_of_its_kind() {
    for (master, other) in CONVERTS {
        let (mut s, shape) = one(master);
        let dropped = kind_of(&mut s, shape);
        assert_eq!(user_rows(&mut s, shape), rows_of(&dropped), "{master}: as dropped");
        let back = if other == "Task" { "CollapsedSubProcess" } else { "Task" };
        for item in [other, back] {
            choose(&mut s, shape, item);
            let kind = if item == "Task" { "Task" } else { "Sub-Process" };
            assert_eq!(kind_of(&mut s, shape), kind, "{master}: {item}");
            assert_eq!(user_rows(&mut s, shape), rows_of(kind), "{master}: after {item}");
        }
        run(&mut s, "edit.undo", json!({}));
        let kind = kind_of(&mut s, shape);
        assert_ne!(kind, dropped, "{master}: one step back");
        assert_eq!(user_rows(&mut s, shape), rows_of(&kind), "{master}: after an undo");
    }
}

/// The Shape Data window writes the row too.
#[test]
fn an_activity_type_set_in_the_shape_data_moves_the_two_rows() {
    for (master, _) in CONVERTS {
        let (mut s, shape) = one(master);
        for kind in ["Sub-Process", "Task", "Sub-Process"] {
            set_data(&mut s, shape, "BpmnActivityType", json!(kind));
            assert_eq!(user_rows(&mut s, shape), rows_of(kind), "{master}: {kind}");
        }
    }
}

/// The category is what a container, a list and a formula ask a shape for.
#[test]
fn other_shapes_find_a_converted_activity_by_the_category_of_its_kind() {
    for (master, _) in CONVERTS {
        let (mut s, shape) = one(master);
        for (item, has, lacks) in [("CollapsedSubProcess", "Collapsed Sub-Process", "Task"), ("Task", "Task", "Collapsed Sub-Process")] {
            choose(&mut s, shape, item);
            let page = first_page(&s);
            assert_eq!(draw::container::shape_categories(s.document().unwrap(), page, shape).unwrap(), [has], "{master}: {item}");
            assert!(has_category(&mut s, shape, has), "{master}: {item}: HASCATEGORY finds {has}");
            assert!(!has_category(&mut s, shape, lacks), "{master}: {item}: HASCATEGORY finds no {lacks}");
        }
    }
}

/// The rows are the master's formulas: a conversion writes none on the shape, so the next one moves them again.
#[test]
fn a_conversion_writes_neither_row_on_the_shape() {
    for (master, other) in CONVERTS {
        let (mut s, shape) = one(master);
        choose(&mut s, shape, other);
        for row in ["User.BpmnNumIconsVisible", "User.msvShapeCategories"] {
            assert_eq!(cell(&mut s, shape, row)["origin"], "inherited", "{master}: {row}");
        }
    }
}

/// The Expanded Sub-Process never converts, and its rows stay as dropped.
#[test]
fn an_expanded_sub_process_keeps_its_two_rows() {
    let (mut s, shape) = one("bpmn.expanded-sub-process");
    assert_eq!(user_rows(&mut s, shape), (0.0, "Expanded Sub-Process".to_owned()));
}

#[test]
fn a_converted_activity_keeps_the_rows_of_its_kind_in_each_file_and_converts_again() {
    let dir = Dir::new();
    for (master, other) in CONVERTS {
        for name in FILES {
            let (mut s, shape) = one(master);
            choose(&mut s, shape, other);
            let (mut again, shape) = reopened(&mut s, &dir, name);
            let kind = if other == "Task" { "Task" } else { "Sub-Process" };
            assert_eq!(user_rows(&mut again, shape), rows_of(kind), "{master}: {name}");
            let (back, kind) = if other == "Task" { ("CollapsedSubProcess", "Sub-Process") } else { ("Task", "Task") };
            choose(&mut again, shape, back);
            assert_eq!(user_rows(&mut again, shape), rows_of(kind), "{master}: {name}: converted again");
        }
    }
}
