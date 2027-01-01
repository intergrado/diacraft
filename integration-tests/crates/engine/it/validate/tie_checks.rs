//! What the shipped checks find on a pool whose shapes and flows carry their ties: a sound
//! process in a pool of two lanes and one phase, with an expanded sub-process and its flows. A shape is counted once, and no check finds a fault that it did not find before the flows had ties.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_doc::{Document, Validation};
use diacraft_engine::validate::{self, rule_sets};
use serde_json::{Value as Json, json};

use crate::draw::container::flow_ties::untied;
use crate::draw::container::lanes::lane_ties::Lanes;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::run;
use crate::support::glue_target::on_shape;

/// The process: a start event, a Task and a gateway-free flow on into a sub-process, a Task and the end, in two lanes. → (the pool, the flows)
fn a_sound_process() -> (Lanes, Vec<u32>) {
    let mut pool = Lanes::pool(2, 1);
    run(&mut pool.s, "shape.set_text", json!({"id": pool.lanes[1], "text": "Warehouse"}));
    let (x, top) = pool.crossing(0, 0);
    let (_, bottom) = pool.crossing(1, 0);
    let start = drop_shape(&mut pool.s, "bpmn.start-event", x - 3.0, top);
    let task = drop_shape(&mut pool.s, "bpmn.task", x - 1.5, top);
    let sub = drop_shape(&mut pool.s, "bpmn.expanded-sub-process", x + 0.2, bottom);
    run(&mut pool.s, "shape.size", json!({"ids": [sub], "width": 2.4, "height": 1.0}));
    // It dropped larger than a lane is thick, so it joined none: it is put in the second lane now that it fits.
    run(&mut pool.s, "container.add_member", json!({"ids": [sub]}));
    let inner_start = drop_shape(&mut pool.s, "bpmn.start-event", x - 0.6, bottom);
    let inner_end = drop_shape(&mut pool.s, "bpmn.end-event", x + 1.0, bottom);
    let last = drop_shape(&mut pool.s, "bpmn.task", x + 2.2, bottom);
    // The pool ends a little past here (M5).
    let end = drop_shape(&mut pool.s, "bpmn.end-event", x + 3.0, bottom);
    for id in [inner_start, inner_end] {
        run(&mut pool.s, "container.add_member", json!({"ids": [id], "container": sub}));
    }
    let flows = [(start, task), (task, sub), (sub, last), (last, end), (inner_start, inner_end)].map(|(from, to)| {
        let flow = drop_shape(&mut pool.s, "bpmn.sequence-flow", 30.0, -3.0);
        for (end, shape) in [("begin", from), ("end", to)] {
            let target = on_shape(&pool.s, 1, shape);
            run(&mut pool.s, "connector.reconnect", json!({"id": flow, "end": end, "target": target}));
        }
        flow
    });
    (pool, flows.to_vec())
}

/// The rule sets that a BPMN drawing is checked against: the two of a new one, and the DiaCraft Rule Set, which the first check of a drawing with no set puts in, as one read from a BPMN file is.
/// They go in as Import Rules From puts them in: the import numbers the sets, and the rules of a set whose rules have no numbers of their own.
fn sets() -> Validation {
    let mut held = Validation::default();
    for set in [rule_sets::bpmn::bpmn(), rule_sets::diacraft_bpmn(), rule_sets::diacraft()] {
        held.import_rule_set(set).unwrap();
    }
    held
}

/// What each rule of each set finds on the drawing, as `set/rule` to the shapes (or the page) of its issues.
fn found(drawing: &Document) -> BTreeMap<String, Vec<u32>> {
    let held = sets();
    let mut drawing = drawing.clone();
    drawing.validation = Arc::new(held.clone());
    let checked = validate::run(&drawing, None);
    assert_eq!(checked.cut, None, "the checks ran to their end: {:?}", checked.notes);
    let mut out: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for issue in &checked.validation.issues {
        let set = held.rule_sets.iter().find(|set| set.id == issue.rule_set).expect("the set of an issue");
        let rule = set.rules.iter().find(|rule| rule.id == issue.rule).expect("the rule of an issue");
        out.entry(format!("{}/{}", set.name_u, rule.name_u)).or_default().push(issue.shape.or(issue.page).expect("an issue is on a shape or a page"));
    }
    for on in out.values_mut() {
        on.sort_unstable();
    }
    out
}

#[test]
fn a_sound_process_in_a_pool_with_ties_raises_no_issue_a_shape_is_counted_once_and_no_check_finds_more_than_before() {
    let (pool, flows) = a_sound_process();
    let with = found(doc(&pool.s));
    let table: Vec<(&str, &[u32])> = Vec::new();
    let found_now: Vec<(&str, &[u32])> = with.iter().map(|(rule, on)| (rule.as_str(), on.as_slice())).collect();
    assert_eq!(found_now, table, "no check raises anything on a sound process");
    for (rule, on) in &with {
        let once: BTreeSet<u32> = on.iter().copied().collect();
        assert_eq!(once.len(), on.len(), "{rule} names a shape twice: {on:?}");
    }
    let before = found(&untied(doc(&pool.s), &flows));
    for (rule, on) in &with {
        // The one rule that says a sequence flow crosses pools is raised by a flow that names no pool, so the drawing without ties has it, and the one with ties has not.
        let was: BTreeSet<u32> = before.get(rule).into_iter().flatten().copied().collect();
        assert!(on.iter().all(|id| was.contains(id)), "{rule} finds on {on:?} what it did not find before the flows had ties: {was:?}");
    }
    assert!(
        before.contains_key("BPMN 2.0/SequenceFlowCrossingPoolBoundary"),
        "the fixture tells the two drawings apart: without ties a flow is in no pool: {before:?}"
    );
}

/// What the window shows as the container of each shape of the same pool: the innermost a person would name, never the list of lanes or the phase.
#[test]
fn each_shape_of_the_pool_is_counted_in_one_container_a_person_would_name() {
    let (mut pool, flows) = a_sound_process();
    let ids: Vec<u32> = doc(&pool.s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    let answer: Json = run(&mut pool.s, "container.info", json!({ "ids": ids }));
    let parts: BTreeSet<u64> = pool.parts().into_iter().map(u64::from).collect();
    let list = u64::from(pool.list);
    let phases: BTreeSet<u64> = pool.phases.iter().copied().map(u64::from).collect();
    for held in answer["held_by"].as_array().expect("held_by") {
        let named = held["container"].as_u64();
        assert!(named.is_none_or(|c| c != list && !phases.contains(&c)), "never the list of lanes or the phase: {held}");
    }
    let of = |id: u32| answer["held_by"].as_array().unwrap().iter().find(|h| h["id"] == id).map(|h| h["container"].clone());
    let lanes = [u64::from(pool.lanes[0]), u64::from(pool.lanes[1])];
    assert_eq!(of(flows[0]), Some(json!(lanes[0])), "a flow within one lane: the lane");
    assert_eq!(of(flows[1]), Some(Json::Null), "a flow from lane to lane names no one container");
    assert!(
        of(flows[4]).is_some_and(|c| !c.is_null() && !parts.contains(&c.as_u64().unwrap())),
        "a flow of the sub-process: the sub-process, {answer}"
    );
}
