//! The mark of a lane as cells: where it stands for each side of the title, and what hides it.

use diacraft_doc::Value;

use super::*;

const SIZE: (f64, f64) = (6.0, 1.25);

fn value(cell: Option<&Cell>) -> f64 {
    cell.and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap()
}

/// The least and the greatest `X` and `Y` of the rows of `section`.
fn extent(section: &Section) -> (f64, f64, f64, f64) {
    let all = |name: &str| section.rows.iter().map(|row| value(row.cells.get(name))).collect::<Vec<_>>();
    let least = |list: &[f64]| list.iter().copied().fold(f64::INFINITY, f64::min);
    let most = |list: &[f64]| list.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (xs, ys) = (all("X"), all("Y"));
    (least(&xs), least(&ys), most(&xs), most(&ys))
}

fn hidden(title: (Side, f64), size: (f64, f64), k: f64, many: bool) -> bool {
    value(lane_mark(1, title, size, k, many).cells.get("NoShow")) != 0.0
}

#[test]
fn the_mark_stands_at_the_bottom_middle_of_the_body_whatever_side_the_title_is_on() {
    for (side, middle, bottom) in [(Side::Left, 3.25, 0.0), (Side::Right, 2.75, 0.0), (Side::Top, 3.0, 0.0), (Side::Bottom, 3.0, 0.5)] {
        for k in [1.0, 2.0] {
            let section = lane_mark(1, (side, 0.5), SIZE, k, true);
            let half = LINE / 2.0;
            let (x0, y0, x1, y1) = extent(&section);
            let want = (middle - (0.075 - half) * k, bottom + (0.02 + half) * k, middle + (0.075 - half) * k, bottom + (0.27 - half) * k);
            for (got, want) in [(x0, want.0), (y0, want.1), (x1, want.2), (y1, want.3)] {
                assert!((got - want).abs() < 1.0e-6, "{side:?} at {k} to 1: got {got}, want {want}");
            }
            assert_eq!(section.rows.iter().filter(|row| row.row_type.as_deref() == Some("MoveTo")).count(), 3, "three bars");
            assert_eq!((section.ix, value(section.cells.get("NoFill"))), (Some(1), 1.0));
        }
    }
}

#[test]
fn the_mark_hides_while_the_row_is_off_and_in_a_body_that_is_too_small() {
    let left = (Side::Left, 0.5);
    assert!(!hidden(left, SIZE, 1.0, true) && hidden(left, SIZE, 1.0, false));
    // The body is the lane without its title: 0.35 in high and 0.2 in wide at least, on the paper.
    for (title, size, k, want) in [
        (left, (6.0, 0.36), 1.0, false),
        (left, (6.0, 0.34), 1.0, true),
        (left, (0.71, 1.25), 1.0, false),
        (left, (0.69, 1.25), 1.0, true),
        ((Side::Top, 0.5), (0.21, 0.86), 1.0, false),
        ((Side::Top, 0.5), (0.21, 0.84), 1.0, true),
        (left, (6.0, 0.69), 2.0, true),
        (left, (6.0, 0.71), 2.0, false),
    ] {
        assert_eq!(hidden(title, size, k, true), want, "{title:?} {size:?} at {k} to 1");
    }
}

/// The values beside the formulas are what the formulas work out to, so a lane is drawn right before the page is calculated again.
#[test]
fn the_values_of_the_mark_are_what_its_formulas_give() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    s.execute("page.scale", &serde_json::json!({ "paper": 1.0, "drawing": 2.0 })).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    s.execute("shape.drop", &serde_json::json!({ "master": "bpmn.pool", "stencil": "bpmn", "page": page, "x": 5.5, "y": 4.25 })).unwrap();
    let told = s.execute("swimlane.info", &serde_json::json!({})).unwrap();
    let lane = u32::try_from(told["structures"][0]["lanes"][0]["id"].as_u64().unwrap()).unwrap();
    s.execute("shape.run_action", &serde_json::json!({ "id": lane, "row": "Row_1" })).unwrap();
    let mut worked = s.document().unwrap().clone();
    let at = worked.find_shape(diacraft_doc::Owner::Page(page), lane).unwrap();
    let mark = |doc: &Document| doc.shape(&at).unwrap().sheet.sections.iter().find(|section| is_mark(section)).unwrap().clone();
    let held = mark(&worked);
    let report = diacraft_calc::commit(&mut worked, &diacraft_calc::Budget::default(), crate::measure::eval_options());
    assert!(!report.budget_exhausted);
    let given = mark(&worked);
    assert_eq!(value(held.cells.get("NoShow")), value(given.cells.get("NoShow")));
    for (a, b) in held.rows.iter().zip(given.rows.iter()) {
        for name in ["X", "Y"] {
            let (a, b) = (value(a.cells.get(name)), value(b.cells.get(name)));
            assert!((a - b).abs() < 1.0e-6, "{name}: held {a}, worked out {b}");
        }
    }
}

#[test]
fn a_shape_that_is_no_lane_keeps_its_outline_when_its_row_changes() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let id = u32::try_from(
        s.execute("shape.drop", &serde_json::json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0})).unwrap()["id"].as_u64().unwrap(),
    )
    .unwrap();
    s.execute(
        "shapedata.define",
        &serde_json::json!({"id": id, "fields": [{"name": "BpmnMultiInstance", "label": "Bpmn Multi Instance", "type": "boolean", "value": false}]}),
    )
    .unwrap();
    let formula = "NOT(Prop.BpmnMultiInstance)";
    s.execute("sheet.set_cell", &serde_json::json!({"id": id, "page": 1, "cell": "Geometry1.NoShow", "formula": formula})).unwrap();
    s.execute("shapedata.set", &serde_json::json!({"id": id, "row": "BpmnMultiInstance", "value": true})).unwrap();
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let outline = doc.shape(&at).unwrap().sheet.sections.iter().find(|section| section.name.as_str() == "Geometry" && section.ix == Some(0));
    assert!(outline.is_some(), "the outline of a shape that is no lane stays");
    assert_eq!(outline.and_then(|section| section.cells.get("NoShow")).and_then(|cell| cell.formula.text()), Some(formula));
}
