//! The double click of a group: a group that a person or a file made opens no text where nothing is said about a double
//! click. The structures that a person writes into open theirs as a shape does.

use diacraft_doc::{Owner, RowKey, ShapeType};
use diacraft_engine::Session;
use diacraft_engine::draw::double_click::{DoubleClick, on_double_click};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::draw::protect::protect::box_at;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

/// Two rectangles made a group. → the `ID` of the group and of its first member.
fn grouped(s: &mut Session) -> (u32, u32) {
    let (a, b) = (box_at(s, 2.0, 2.0), box_at(s, 6.0, 2.0));
    (id_of(&run(s, "shape.group", json!({"ids": [a, b]}))), a)
}

fn is_group(s: &Session, id: u32) -> bool {
    let d = doc(s);
    d.find_shape(Owner::Page(1), id).and_then(|at| d.shape(&at)).is_some_and(|shape| shape.kind == ShapeType::Group)
}

fn verdict(s: &Session, id: u32) -> DoubleClick {
    on_double_click(doc(s), 1, id)
}

/// What a double click does on a group of one member, the group holding the `User` row `row` with `value`, as a file holds it.
fn marked(row: &str, value: &str) -> DoubleClick {
    let group = ShapeBuilder::new(1).group().row_cell("User", None, RowKey::name(row), "Value", value).child(ShapeBuilder::new(2));
    let built = DocBuilder::new().page(1, PageBuilder::new().shape(group)).build();
    on_double_click(&built, 1, 1)
}

#[test]
fn a_group_a_person_made_opens_no_text_and_a_member_of_it_opens_its_own() {
    let mut s = blank_session();
    let (group, member) = grouped(&mut s);
    assert_eq!(verdict(&s, group), DoubleClick::ShutGroup, "a group with no cell");
    assert_eq!(verdict(&s, member), DoubleClick::EditText);
    run(&mut s, "shape.set_behavior", json!({"ids": [group], "double_click": "default"}));
    assert_eq!(verdict(&s, group), DoubleClick::ShutGroup, "a group set to the default action");
    run(&mut s, "shape.set_behavior", json!({"ids": [group], "double_click": "text"}));
    assert_eq!(verdict(&s, group), DoubleClick::EditText, "a cell that says to edit the text wins");
}

#[test]
fn a_group_of_a_file_that_is_an_instance_of_its_own_master_opens_no_text() {
    let master = MasterBuilder::new().name("Arrow").shape(ShapeBuilder::new(1).group().child(ShapeBuilder::new(2)));
    let instance = ShapeBuilder::new(10).master(1).group().child(ShapeBuilder::new(11));
    let built = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build();
    assert_eq!(on_double_click(&built, 1, 10), DoubleClick::ShutGroup);
}

#[test]
fn a_row_that_says_the_group_is_a_structure_keeps_its_text_open_to_a_double_click() {
    for (row, value) in [
        ("msvStructureType", "Container"),
        ("msvStructureType", "List"),
        ("msvStructureType", "Callout"),
        ("DiaCraftOrgPosition", "1"),
        ("DiaCraftReport", "inventory"),
    ] {
        assert_eq!(marked(row, value), DoubleClick::EditText, "{row} {value}");
    }
    assert_eq!(marked("msvStructureType", "0"), DoubleClick::ShutGroup, "a row that holds 0 says no structure");
    assert_eq!(marked("Note", "Container"), DoubleClick::ShutGroup, "a row of another name");
}

#[test]
fn a_shape_that_a_data_graphic_made_a_group_keeps_its_text_open_to_a_double_click() {
    let item = ShapeBuilder::new(2).row_cell("User", None, RowKey::name("visDGCalloutItem"), "Value", "1");
    let host = ShapeBuilder::new(1).group().child(item);
    let built = DocBuilder::new().page(1, PageBuilder::new().shape(host)).build();
    assert_eq!(on_double_click(&built, 1, 1), DoubleClick::EditText);
}

#[test]
fn the_lanes_and_the_frame_of_a_flowchart_with_lanes_open_their_text() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({}));
    let lanes = made["lanes"].as_array().unwrap().iter().map(|lane| u32::try_from(lane.as_u64().unwrap()).unwrap());
    let parts = [("frame", "frame"), ("list of lanes", "lane_list")].map(|(name, key)| (name, u32::try_from(made[key].as_u64().unwrap()).unwrap()));
    for (name, id) in parts.into_iter().chain(lanes.map(|id| ("lane", id))) {
        assert_eq!(verdict(&s, id), DoubleClick::EditText, "{name} {id}");
    }
}

#[test]
fn a_container_and_a_callout_open_their_text() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let callout = id_of(&run(&mut s, "callout.insert", json!({"ids": [a]})));
    let container = id_of(&run(&mut s, "container.add", json!({"ids": [a]})));
    assert_eq!(verdict(&s, callout), DoubleClick::EditText, "a callout");
    assert_eq!(verdict(&s, container), DoubleClick::EditText, "a container");
}

#[test]
fn the_table_of_a_report_opens_its_text() {
    let mut s = blank_session();
    box_at(&mut s, 3.0, 3.0);
    let table = id_of(&run(&mut s, "report.run", json!({"report": "inventory", "place": true})));
    assert!(is_group(&s, table), "the report table is a group");
    assert_eq!(verdict(&s, table), DoubleClick::EditText);
}

/// Every group that is an instance of a master of DiaCraft's own stencils, among them the shapes of BPMN, organization charts, timelines, Gantt charts and calendars.
#[test]
fn an_instance_of_a_master_of_diacrafts_own_stencils_opens_its_text() {
    let mut s = blank_session();
    let mut groups = 0;
    for master in ["bpmn.pool", "bpmn.task", "orgchart.manager", "calendar.month", "timeline.block-timeline", "gantt.gantt-chart-frame"] {
        let id = drop_shape(&mut s, master, 4.0, 4.0);
        assert_eq!(verdict(&s, id), DoubleClick::EditText, "{master}");
        groups += usize::from(is_group(&s, id));
    }
    assert!(groups >= 3, "these masters drop as groups, {groups} of them did");
}
