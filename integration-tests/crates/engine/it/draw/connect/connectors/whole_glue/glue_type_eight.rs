//! Whole-shape glue by commands and AutoConnect, and the rule for a drop on a connector.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::{glue, square};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

const MILESTONE: &str = "timeline.pin-milestone";
const MASTERS: [&str; 5] = [MILESTONE, "timeline.block-interval", "cause-effect.fish-frame", "icon-sets.boxes", "house-of-quality.row"];

fn rectangle_and_master(master: &str) -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = square(&mut s, (1.0, 5.0));
    let b = drop_shape(&mut s, master, 8.0, 5.0);
    assert!(diacraft_engine::draw::takes_points_only(doc(&s), 1, b), "{master} takes only points by hand");
    (s, a, b)
}

fn assert_whole(s: &Session, connector: u32, from: u32, to: u32, master: &str) {
    assert_eq!(glue(doc(s), connector), [Some((from, 3)), Some((to, 3))], "{master}: connector {connector}");
}

fn add(s: &mut Session, from: u32, to: u32, master: &str) -> u32 {
    let params = json!({"page": 1, "from": {"id": from}, "to": {"id": to}});
    let made = s.execute("connector.add", &params).unwrap_or_else(|e| panic!("{master}: {params}: {e}"));
    id_of(&made)
}

fn arrow_connector(made: &Value) -> u32 {
    u32::try_from(made["connector"].as_u64().unwrap_or_else(|| panic!("no connector in {made}"))).unwrap()
}

fn adds_both_ways(s: &mut Session, a: u32, b: u32, what: &str) {
    for (from, to) in [(a, b), (b, a)] {
        let made = add(s, from, to, what);
        assert_whole(s, made, from, to, what);
    }
}

fn reconnects(s: &mut Session, a: u32, b: u32, what: &str) {
    let c = id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"x": 4.0, "y": 2.0}})));
    let params = json!({"page": 1, "id": c, "end": "end", "target": {"id": b}});
    s.execute("connector.reconnect", &params).unwrap_or_else(|e| panic!("{what}: {params}: {e}"));
    assert_whole(s, c, a, b, what);
}

fn autoconnects_both_ways(s: &mut Session, a: u32, b: u32, what: &str) {
    for (from, to, direction) in [(a, b, "right"), (b, a, "left")] {
        let params = json!({"page": 1, "from": from, "to": to, "direction": direction});
        let made = s.execute("connector.autoconnect", &params).unwrap_or_else(|e| panic!("{what}: {params}: {e}"));
        assert_whole(s, arrow_connector(&made), from, to, what);
    }
}

pub(super) fn commands_join_whole(s: &mut Session, a: u32, b: u32, what: &str) {
    adds_both_ways(s, a, b, what);
    reconnects(s, a, b, what);
    autoconnects_both_ways(s, a, b, what);
}

#[test]
fn connector_add_joins_either_end_to_a_shape_of_glue_type_eight_with_no_structure_type() {
    for master in MASTERS {
        let (mut s, a, b) = rectangle_and_master(master);
        adds_both_ways(&mut s, a, b, master);
    }
}

#[test]
fn reconnect_joins_the_whole_of_a_shape_of_glue_type_eight_with_no_structure_type() {
    for master in MASTERS {
        let (mut s, a, b) = rectangle_and_master(master);
        reconnects(&mut s, a, b, master);
    }
}

#[test]
fn autoconnect_joins_either_end_to_a_shape_of_glue_type_eight_with_no_structure_type() {
    for master in MASTERS {
        let (mut s, a, b) = rectangle_and_master(master);
        autoconnects_both_ways(&mut s, a, b, master);
    }
}

#[test]
fn an_arrow_joins_the_whole_of_the_milestone_or_sub_process_it_makes() {
    for master in [MILESTONE, "bpmn.expanded-sub-process"] {
        let mut s = blank_session();
        let a = square(&mut s, (1.0, 5.0));
        let params = json!({"page": 1, "from": a, "direction": "right", "master": master});
        let made = s.execute("connector.autoconnect", &params).unwrap_or_else(|e| panic!("{master}: {params}: {e}"));
        assert_eq!(made["created"], json!(true), "{master}: {made}");
        assert_whole(&s, arrow_connector(&made), a, id_of(&made), master);
    }
}

#[test]
fn connector_commands_join_the_whole_of_stencil_containers() {
    for master in ["bpmn.expanded-sub-process", "bpmn.group", "uml-class.package", "uml-usecase.subject"] {
        let (mut s, a, b) = rectangle_and_master(master);
        commands_join_whole(&mut s, a, b, master);
    }
}

#[test]
fn connector_commands_join_the_whole_of_a_container_a_list_and_a_callout() {
    let mut s = blank_session();
    let a = square(&mut s, (1.0, 7.0));
    let container = id_of(&run(&mut s, "container.add", json!({"page": 1, "x": 7.0, "y": 5.0, "width": 2.0, "height": 2.0})));
    let list = square(&mut s, (8.0, 3.0));
    run(&mut s, "sheet.add_section", json!({"page": 1, "id": list, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"page": 1, "id": list, "section": "User", "name": "msvStructureType"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": list, "cell": "User.msvStructureType", "formula": "\"List\""}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": list, "cell": "GlueType", "formula": "8"}));
    let callout = id_of(&run(&mut s, "callout.insert", json!({"page": 1, "x": 8.0, "y": 7.0, "style": "box_line"})));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": callout, "cell": "GlueType", "formula": "8"}));
    for (b, what) in [(container, "container"), (list, "list"), (callout, "callout")] {
        assert!(diacraft_engine::draw::takes_points_only(doc(&s), 1, b), "{what} takes only points by hand");
        commands_join_whole(&mut s, a, b, what);
    }
}

#[test]
fn a_milestone_and_a_container_dropped_on_a_connector_leave_it_whole_and_say_why() {
    for master in [MILESTONE, "bpmn.group"] {
        let mut s = blank_session();
        run(&mut s, "page.set_routing", json!({"page": 1, "split": true}));
        let (a, b) = (square(&mut s, (1.0, 5.0)), square(&mut s, (10.0, 5.0)));
        let c = add(&mut s, a, b, master);
        let made = run(&mut s, "shape.drop", json!({"page": 1, "master": master, "x": 5.5, "y": 5.0}));
        assert!(made.get("split").is_none(), "{master}: {made}");
        let words = format!(
            "the connector under the shape was not split: shape {} takes glue at its connection points only: name one, or give a place",
            id_of(&made)
        );
        assert!(made["notes"].as_array().is_some_and(|notes| notes.iter().any(|note| note.as_str() == Some(words.as_str()))), "{master}: {made}");
        assert_eq!(doc(&s).page(1).unwrap().shapes.len(), 4, "{master}: just the two squares, the connector and the drop");
        assert_whole(&s, c, a, b, master);
    }
}
