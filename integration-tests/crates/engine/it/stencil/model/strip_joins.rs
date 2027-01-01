//! What the AutoConnect strip offers is what AutoConnect joins: for every built-in stencil, every master `stencil.quick` offers is made beside a
//! rectangle and joined to it. The strip passes over masters of the container role and parts of a structure.

use diacraft_engine::Session;
use diacraft_engine::draw::is_unjoined_master;
use diacraft_engine::stencil::{find_master, find_stencil};
use serde_json::{Value, json};

use crate::run;

/// Every built-in stencil that has masters of its own, by the ids `stencil.list` gives.
fn stencil_ids(s: &mut Session) -> Vec<String> {
    let listed = run(s, "stencil.list", json!({}));
    let ids: Vec<String> = ["stencils", "available"]
        .iter()
        .flat_map(|key| listed[*key].as_array().unwrap())
        .filter_map(|one| one["id"].as_str())
        .filter(|id| find_stencil(id).is_some_and(|stencil| !stencil.masters().is_empty()))
        .map(str::to_owned)
        .collect();
    assert!(ids.len() > 150, "{}", ids.len());
    ids
}

/// The masters the strip offers while the stencil `id` is in front, and the stencil they are of.
fn offered(s: &mut Session, id: &str) -> (String, Vec<String>) {
    let answer = run(s, "stencil.quick", json!({ "stencil": id }));
    let from = answer["offer"]["stencil"].as_str().unwrap().to_owned();
    let masters = answer["offer"]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect();
    (from, masters)
}

/// A new drawing with a rectangle for each master the strip offers, each in a place of its own, and the arrow of each to make and join that master. → what failed, in words.
fn joined_from_the_strip(stencil: &str) -> Vec<String> {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let (from, masters) = offered(&mut s, stencil);
    let mut failed = Vec::new();
    for (at, master) in masters.iter().enumerate() {
        let x = 4.0 + 8.0 * at as f64;
        let rectangle = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": 4.0 }));
        let joined = s.execute(
            "connector.autoconnect",
            &json!({ "page": 1, "from": rectangle["id"], "direction": "right", "master": master, "stencil": from }),
        );
        match joined {
            Ok(answer) if answer["connector"].is_null() => failed.push(format!("{stencil}: {master} is not joined: {answer}")),
            Ok(_) => {}
            Err(why) => failed.push(format!("{stencil}: {master}: {why}")),
        }
    }
    failed
}

/// The stencils of one of `parts` parts of them: the parts run side by side.
fn every_offered_master_is_made_and_joined(part: usize, parts: usize) {
    let mut s = Session::isolated();
    let ids = stencil_ids(&mut s);
    let failed: Vec<String> = ids.iter().skip(part).step_by(parts).flat_map(|id| joined_from_the_strip(id)).collect();
    assert!(failed.is_empty(), "offered and not joined:\n{}", failed.join("\n"));
}

#[test]
fn every_master_the_strip_offers_is_made_and_joined_in_the_first_quarter_of_the_stencils() {
    every_offered_master_is_made_and_joined(0, 4);
}

#[test]
fn every_master_the_strip_offers_is_made_and_joined_in_the_second_quarter_of_the_stencils() {
    every_offered_master_is_made_and_joined(1, 4);
}

#[test]
fn every_master_the_strip_offers_is_made_and_joined_in_the_third_quarter_of_the_stencils() {
    every_offered_master_is_made_and_joined(2, 4);
}

#[test]
fn every_master_the_strip_offers_is_made_and_joined_in_the_last_quarter_of_the_stencils() {
    every_offered_master_is_made_and_joined(3, 4);
}

#[test]
fn autoconnect_joins_a_container_master_that_the_strip_passes_over() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let rect = run(&mut s, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 4.0, "y": 4.0}));
    let group = "bpmn.group";
    let made = run(&mut s, "connector.autoconnect", json!({"page": 1, "from": rect["id"], "direction": "right", "master": group}));
    assert_eq!(made["end"], json!({"id": made["id"], "point": null}), "{made}");
    assert!(made["connector"].is_u64(), "{made}");
    run(&mut s, "stencil.add_quick", json!({"stencil": "bpmn", "master": group, "at": 0}));
    let (stencil, ids) = offered(&mut s, "bpmn");
    assert_eq!(stencil, "bpmn");
    assert!(!ids.iter().any(|id| id == group), "{ids:?}");
    for id in [group, "timeline.line-milestone", "uml-class.member", "uml-class.separator", "rectangle"] {
        assert!(find_master(id).is_some(), "{id}");
        assert!(!is_unjoined_master(id), "{id}");
    }
}

/// A stencil whose masters feed the strip nothing offers the masters of another stencil.
#[test]
fn a_stencil_with_no_master_to_join_offers_what_a_stencil_that_feeds_the_strip_offers() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let quick: Value = run(&mut s, "stencil.quick", json!({ "stencil": "cross-functional" }));
    assert_ne!(quick["offer"]["stencil"], "cross-functional", "{quick}");
    assert!(!quick["offer"]["masters"].as_array().unwrap().is_empty(), "{quick}");
}

#[test]
fn the_timeline_stencil_offers_a_milestone_in_its_autoconnect_strip() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let (stencil, ids) = offered(&mut s, "timeline");
    assert_eq!(stencil, "timeline");
    assert!(ids.iter().any(|id| id.ends_with("-milestone")), "{ids:?}");
}
