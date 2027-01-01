//! Overlapping shapes in a pool and in a cross-functional flowchart. The lanes lie under the phases, and that is no fault of the drawing.

use std::sync::Arc;

use diacraft_doc::{Document, Validation};
use diacraft_engine::validate::{self, rule_sets};
use serde_json::{Value as Json, json};

use crate::draw::container::container::{boxed, ties};
use crate::draw::container::flow_ties::untied;
use crate::draw::container::lanes::lane_ties::Lanes;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, run};

/// The shapes that the DiaCraft Rule Set raises an issue on, in the order of their `ID`s: `OverlappingShapes` alone, as no connector is drawn here.
pub(super) fn overlapping(drawing: &Document) -> Vec<u32> {
    let mut held = Validation::default();
    held.import_rule_set(rule_sets::diacraft()).unwrap();
    let mut drawing = drawing.clone();
    drawing.validation = Arc::new(held);
    let checked = validate::run(&drawing, None);
    assert_eq!((checked.cut, checked.notes.as_slice()), (None, &[][..]), "the check ran to its end");
    let mut on: Vec<u32> = checked.validation.issues.iter().map(|issue| issue.shape.expect("an issue on a shape")).collect();
    on.sort_unstable();
    on
}

/// The pools and the flowcharts that are checked, each with what it is.
fn charts() -> [(&'static str, Lanes); 5] {
    let mut plain_pool = blank_session();
    drop_shape(&mut plain_pool, "bpmn.pool", 5.0, 6.0);
    [
        ("a pool without phases", Lanes::read(plain_pool)),
        ("a pool of one phase", Lanes::pool(2, 1)),
        ("a pool of two phases", Lanes::pool(2, 2)),
        ("a flowchart of one phase", Lanes::plain(1)),
        ("a flowchart of three phases", Lanes::plain(3)),
    ]
}

/// A rectangle in the first lane, in the first phase where there is one, its middle `x` inches from the left end of the lane. → its `ID`
///
/// It has an outline of its own. `overlap_groups.rs` holds the shapes whose outline is in their parts, as a BPMN Task's is.
fn a_rectangle(chart: &mut Lanes, x: f64) -> u32 {
    let (left, top, _, bottom) = boxed(doc(&chart.s), chart.lanes[0]);
    drop_shape(&mut chart.s, "rectangle", left + x, f64::midpoint(top, bottom))
}

/// Ties the shape to the first lane and to the list of lanes alone, and to no phase.
fn take_out_of_the_phases(chart: &mut Lanes, id: u32) {
    let mut write = |shape: u32, ties: String| run(&mut chart.s, "sheet.set_cell", json!({"id": shape, "cell": "Relationships", "formula": ties}));
    write(id, format!("SUM(DEPENDSON(4,Sheet.{}!SheetRef(),Sheet.{}!SheetRef()))", chart.lanes[0], chart.list));
    let phase_list = chart.phase_list;
    for phase in &chart.phases {
        write(*phase, format!("SUM(DEPENDSON(5,Sheet.{}!SheetRef()))", phase_list.unwrap()));
    }
    for phase in &chart.phases {
        assert!(!ties(doc(&chart.s), *phase).contains(&format!("Sheet.{id}!")), "the fixture: the phase {phase} does not name the shape");
    }
}

#[test]
fn a_pool_and_a_flowchart_do_not_overlap_themselves_nor_what_stands_in_their_lanes() {
    for (what, mut chart) in charts() {
        assert_eq!(overlapping(doc(&chart.s)), [0_u32; 0], "{what}, empty");
        let id = a_rectangle(&mut chart, 2.0);
        assert_eq!(overlapping(doc(&chart.s)), [0_u32; 0], "{what} with the rectangle {id}");
        take_out_of_the_phases(&mut chart, id);
        assert_eq!(overlapping(doc(&chart.s)), [0_u32; 0], "{what} with the rectangle {id}, which its lane holds and no phase");
    }
}

#[test]
fn two_shapes_of_a_lane_that_lie_over_each_other_overlap_and_the_lane_and_the_phase_do_not() {
    for (what, mut chart) in charts() {
        let pair = [a_rectangle(&mut chart, 2.0), a_rectangle(&mut chart, 2.3)];
        assert_eq!(overlapping(doc(&chart.s)), pair, "{what}");
        run(&mut chart.s, "process.import_rules", json!({"from": "diacraft"}));
        run(&mut chart.s, "process.check_diagram", json!({}));
        let issues: Json = run(&mut chart.s, "process.issues", json!({}));
        let both = run(&mut chart.s, "process.issue_shapes", json!({"issue": issues["issues"][0]["id"]}));
        assert_eq!(both["shapes"], json!(pair), "{what}: Select Both selects the two");
    }
}

#[test]
fn a_shape_that_lies_over_a_pool_or_a_flowchart_and_is_in_nothing_of_it_overlaps_it() {
    for (what, mut chart) in charts() {
        let id = a_rectangle(&mut chart, 2.0);
        let on = overlapping(&untied(doc(&chart.s), &[id]));
        assert!(on.contains(&id), "{what}: the rectangle {id} is found, {on:?}");
        assert!(on.iter().any(|id| chart.parts().contains(id)), "{what}: and what it lies over is, {on:?}");
    }
}

#[test]
fn two_flowcharts_that_lie_over_each_other_overlap() {
    let mut first = Lanes::plain(2);
    let made = run(&mut first.s, "swimlane.create", json!({"x": 3.0, "y": 5.0, "length": 6.0, "thickness": 1.5, "lanes": 1, "phases": 1}));
    let second: Vec<u32> = ["frame", "lane_list", "phase_list"].iter().map(|part| u32::try_from(made[part].as_u64().unwrap()).unwrap()).collect();
    let on = overlapping(doc(&first.s));
    assert!(on.iter().any(|id| first.parts().contains(id)) && on.iter().any(|id| second.contains(id)), "a part of each is found: {on:?}");
}
