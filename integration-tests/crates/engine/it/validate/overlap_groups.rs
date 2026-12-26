//! Overlapping shapes that are groups: a group is measured by what the page shows of it, its own closed outlines and those of its members at every
//! depth, as one area. `overlap_ties.rs` holds the pairs that are never one.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::container::container::boxed;
use crate::draw::container::flow_ties::untied;
use crate::draw::container::lanes::lane_ties::Lanes;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::validate::check_diagram::square;
use crate::validate::overlap_parts::overlapping;
use crate::{blank_session, run};

const NONE: [u32; 0] = [];

/// The shapes `ids` as one group, → its `ID`.
pub(super) fn group(s: &mut Session, ids: &[u32]) -> u32 {
    u32::try_from(run(s, "shape.group", json!({"ids": ids}))["id"].as_u64().unwrap()).unwrap()
}

/// `ids` in the order the check names them.
pub(super) fn named(ids: &[u32]) -> Vec<u32> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids
}

#[test]
fn two_tasks_over_each_other_overlap_on_a_bare_page() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    let second = drop_shape(&mut s, "bpmn.task", 4.3, 5.2);
    drop_shape(&mut s, "bpmn.task", 8.0, 5.0);
    assert_eq!(overlapping(doc(&s)), named(&[first, second]));
}

#[test]
fn two_tasks_of_a_lane_that_lie_over_each_other_overlap() {
    let mut chart = Lanes::plain(1);
    let (left, top, _, bottom) = boxed(doc(&chart.s), chart.lanes[0]);
    let y = f64::midpoint(top, bottom);
    let pair = [drop_shape(&mut chart.s, "bpmn.task", left + 2.0, y), drop_shape(&mut chart.s, "bpmn.task", left + 2.3, y)];
    assert_eq!(overlapping(doc(&chart.s)), named(&pair));
}

#[test]
fn a_task_over_a_pool_that_does_not_hold_it_overlaps_it() {
    let mut chart = Lanes::pool(2, 1);
    let (left, top, _, bottom) = boxed(doc(&chart.s), chart.lanes[0]);
    let task = drop_shape(&mut chart.s, "bpmn.task", left + 2.0, f64::midpoint(top, bottom));
    assert_eq!(overlapping(doc(&chart.s)), NONE, "the lane holds it");
    let on = overlapping(&untied(doc(&chart.s), &[task]));
    assert!(on.contains(&task), "the task {task} is found, {on:?}");
    assert!(on.iter().any(|id| chart.parts().contains(id)), "and what it lies over is, {on:?}");
}

#[test]
fn a_group_in_a_group_is_measured_by_its_deepest_member() {
    let mut s = blank_session();
    let pair = [square(&mut s, 1.0, 1.0), square(&mut s, 3.0, 1.0)];
    let inner = group(&mut s, &pair);
    let third = square(&mut s, 5.0, 1.0);
    let outer = group(&mut s, &[inner, third]);
    let probe = square(&mut s, 1.5, 1.5);
    assert_eq!(overlapping(doc(&s)), named(&[outer, probe]));
}

#[test]
fn two_members_of_one_group_are_not_a_pair() {
    let mut s = blank_session();
    let both = [square(&mut s, 1.0, 1.0), square(&mut s, 1.5, 1.5)];
    group(&mut s, &both);
    assert_eq!(overlapping(doc(&s)), NONE);
}

/// A group of two squares, their centres at (1.5, 1.5) and (4.5, 1.5).
fn long_group(s: &mut Session, second: (f64, f64)) -> u32 {
    let members = [square(s, 1.0, 1.0), square(s, second.0, second.1)];
    group(s, &members)
}

#[test]
fn a_turned_group_is_measured_where_its_members_lie() {
    let mut s = blank_session();
    let turned = long_group(&mut s, (4.0, 1.0));
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 90.0}));
    // The pin of the group is at (3, 1.5): the members stand at (3, 0) and (3, 3).
    let probe = square(&mut s, 2.5, 3.0);
    assert_eq!(overlapping(doc(&s)), named(&[turned, probe]));
    let elsewhere = square(&mut s, 7.0, 1.0);
    assert_eq!(overlapping(doc(&s)), named(&[turned, probe]), "a square where no member lies any more is not found: {elsewhere}");
}

#[test]
fn a_flipped_group_is_measured_where_its_members_lie() {
    let mut s = blank_session();
    let flipped = long_group(&mut s, (4.0, 2.0));
    // Over where the second member goes to: its centre is at (1.5, 2.5) after the flip.
    let probe = square(&mut s, 1.2, 2.6);
    assert_eq!(overlapping(doc(&s)), NONE, "no member lies there before the flip");
    run(&mut s, "shape.flip", json!({"ids": [flipped], "axis": "horizontal"}));
    assert_eq!(overlapping(doc(&s)), named(&[flipped, probe]));
}

#[test]
fn a_cube_is_measured_with_its_top_and_its_side() {
    let mut s = blank_session();
    // Its box is 1.5 by 1 in: the front face ends 0.2 in short of its right side, where the side face is.
    let cube = drop_shape(&mut s, "cube", 4.0, 4.0);
    let probe = square(&mut s, 4.6, 3.5);
    assert_eq!(overlapping(doc(&s)), named(&[cube, probe]));
}

/// A group of two squares far apart, with a square over the second of them. → the group, the second square, the probe
fn group_with_a_probe(s: &mut Session) -> (u32, u32, u32) {
    let first = square(s, 1.0, 1.0);
    let second = square(s, 5.0, 1.0);
    let made = group(s, &[first, second]);
    let probe = square(s, 5.5, 1.5);
    (made, second, probe)
}

#[test]
fn a_member_that_shows_no_outline_counts_for_nothing() {
    let mut s = blank_session();
    let (made, member, probe) = group_with_a_probe(&mut s);
    assert_eq!(overlapping(doc(&s)), named(&[made, probe]), "shown");
    run(&mut s, "sheet.set_cell", json!({"id": member, "cell": "Geometry1.NoShow", "formula": "1"}));
    assert_eq!(overlapping(doc(&s)), NONE);
}

#[test]
fn a_member_on_hidden_layers_only_counts_for_nothing() {
    let mut s = blank_session();
    let (made, member, probe) = group_with_a_probe(&mut s);
    run(&mut s, "layer.add", json!({"page": 1, "name": "Away"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [member], "layers": ["Away"]}));
    assert_eq!(overlapping(doc(&s)), named(&[made, probe]), "a shown layer");
    run(&mut s, "layer.set", json!({"page": 1, "layer": "Away", "visible": false}));
    assert_eq!(overlapping(doc(&s)), NONE);
}

/// A BPMN Group is drawn round elements and need not hold them.
#[test]
fn a_bpmn_group_drawn_round_shapes_is_no_overlap_with_them() {
    let mut s = blank_session();
    let held = [drop_shape(&mut s, "bpmn.task", 3.0, 5.0), drop_shape(&mut s, "rectangle", 5.0, 5.0)];
    let frame = drop_shape(&mut s, "bpmn.group", 4.0, 5.0);
    for (cell, value) in [("Width", "6 in"), ("Height", "3 in")] {
        run(&mut s, "sheet.set_cell", json!({"id": frame, "cell": cell, "formula": value}));
    }
    assert_eq!(overlapping(&untied(doc(&s), &held)), NONE);
}
