//! The one fix that an issue of a BPMN drawing offers (`check-diagram.md`): for each rule that has one, the fix `process.issues` gives, what running it does, and that
//! the next check has the issue no more; when an issue has none; and that a lock refuses a fix in the command's words.

use std::collections::HashSet;

use diacraft_engine::validate::fixes::{Fix, fixes};
use diacraft_engine::validate::rule_sets::bpmn::bpmn;
use diacraft_engine::validate::rule_sets::{diacraft_bpmn, shipped};
use serde_json::{Value, json};

use super::bpmn_rules::bench::{ASSOCIATION, Bench, MESSAGE, PAGE, Pool, SEQUENCE};
use crate::draw::shapes::edit::id_of;
use crate::run;

#[test]
fn every_rule_of_the_table_is_in_a_shipped_set_and_has_one_fix() {
    let sets: Vec<_> = shipped().iter().map(|set| (set.make)()).collect();
    let mut seen = HashSet::new();
    for (set_name, rule_name, _) in fixes() {
        let held = sets.iter().any(|set| &*set.name_u == *set_name && set.rules.iter().any(|rule| &*rule.name_u == *rule_name));
        assert!(held, "no shipped set {set_name} holds {rule_name}");
        assert!(seen.insert((set_name, rule_name)), "{rule_name} of {set_name} stands twice");
    }
}

/// The two fixes that were there, and each fix of a BPMN drawing, with the button the person sees behind each action.
#[test]
fn the_table_gives_each_action_to_the_rules_of_the_brief() {
    let of = |fix: Fix| fixes().iter().filter(|(.., held)| *held == fix).map(|(_, rule, _)| *rule).collect::<Vec<_>>();
    assert_eq!(of(Fix::SelectBoth), ["OverlappingShapes"]);
    let delete = of(Fix::DeleteConnector);
    assert_eq!(delete, ["LooseConnector", "UngluedConnector", "SameSourceAndTarget", "NoTargetOrSource", "NoTargetOrSourceAssociation"]);
    assert_eq!(of(Fix::ChangeToMessageFlow), ["SequenceFlowCrossingPoolBoundary"]);
    assert_eq!(of(Fix::ChangeToSequenceFlow), ["MessageFlowSamePool"]);
    assert_eq!(
        of(Fix::SelectAll),
        ["DuplicateFlow", "DuplicateLaneName", "DuplicatePhaseName", "DuplicateLinkCatch", "DuplicatePoolName", "DuplicateElementName"]
    );
    assert_eq!(of(Fix::EditText), ["LinkEventWithoutName"]);
    assert_eq!(of(Fix::CreatePage), ["SubProcessWithoutPage"]);
    let actions: Vec<&str> =
        [Fix::DeleteConnector, Fix::ChangeToMessageFlow, Fix::ChangeToSequenceFlow, Fix::SelectBoth, Fix::SelectAll, Fix::EditText, Fix::CreatePage]
            .map(Fix::action)
            .to_vec();
    assert_eq!(
        actions,
        ["delete_connector", "change_to_message_flow", "change_to_sequence_flow", "select_both", "select_all", "edit_text", "create_page"]
    );
}

// ------------------------------------------------------------------------------------------------------------------------------- the drawings

/// A blank drawing with the two BPMN rule sets, and what `draw` draws on it.
fn drawing<T>(draw: impl FnOnce(&mut Bench) -> T) -> (Bench, T) {
    let mut b = Bench::new();
    for from in ["bpmn", "diacraft_bpmn"] {
        run(b.session(), "process.import_rules", json!({"from": from}));
    }
    let made = draw(&mut b);
    (b, made)
}

fn listed(b: &mut Bench, name_u: &str) -> Vec<Value> {
    let answer = run(b.session(), "process.issues", json!({}));
    answer["issues"].as_array().unwrap().iter().filter(|issue| issue["name_u"] == name_u).cloned().collect()
}

/// Checks the drawing and gives the issues of the rule `name_u`, in the order of the list.
fn raised(b: &mut Bench, name_u: &str) -> Vec<Value> {
    run(b.session(), "process.check_diagram", json!({}));
    listed(b, name_u)
}

/// The one issue of the rule `name_u` after a check.
fn one(b: &mut Bench, name_u: &str) -> Value {
    let mut found = raised(b, name_u);
    assert_eq!(found.len(), 1, "{name_u}: {found:?}");
    found.remove(0)
}

/// Runs the command of the fix of `issue`, as the window does for a plain command.
fn mend(b: &mut Bench, issue: &Value) -> Value {
    let fix = &issue["fix"];
    let command = fix["command"].as_str().unwrap_or_else(|| panic!("no fix: {issue}"));
    run(b.session(), command, fix["params"].clone())
}

/// The fix of the one issue of `name_u` is one undo step named `step` that leaves the drawing so that the next check has the issue no more, and one Undo takes it back.
fn mends(b: &mut Bench, name_u: &str, action: &str, step: &str) {
    let issue = one(b, name_u);
    assert_eq!(issue["fix"]["action"], action, "{issue}");
    let before = b.session().history().unwrap().undo_len();
    mend(b, &issue);
    let history = b.session().history().unwrap();
    assert_eq!((history.undo_len(), history.next_undo_label()), (before + 1, Some(step)), "{name_u}");
    // The list is the check's until the next one.
    assert_eq!(listed(b, name_u).len(), 1, "the issue stays listed");
    run(b.session(), "edit.undo", json!({}));
    let again = one(b, name_u);
    mend(b, &again);
    assert!(raised(b, name_u).is_empty(), "{name_u} is mended");
}

// ---- connectors --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_loose_flow_an_association_and_a_flow_on_one_shape_offer_delete_connector() {
    for (rule, kind, from_self) in
        [("NoTargetOrSource", SEQUENCE, false), ("NoTargetOrSourceAssociation", ASSOCIATION, false), ("SameSourceAndTarget", SEQUENCE, true)]
    {
        let (mut b, ()) = drawing(|b| {
            let task = b.task((5.0, 5.0));
            if from_self {
                b.flow(kind, task, task);
            } else {
                b.flow(kind, task, (8.0, 2.0));
            }
        });
        mends(&mut b, rule, "delete_connector", "Delete");
    }
}

/// Two pools and a task in each, and a sequence flow between the two.
fn flow_between_pools(b: &mut Bench) -> [u32; 3] {
    b.pool((5.5, 6.5));
    b.pool((5.5, 3.0));
    let (one, two) = (b.task((3.5, 6.5)), b.task((6.5, 3.0)));
    [one, two, b.flow(SEQUENCE, one, two)]
}

#[test]
fn a_sequence_flow_between_pools_offers_change_to_message_flow() {
    let (mut b, [.., flow]) = drawing(flow_between_pools);
    let issue = one(&mut b, "SequenceFlowCrossingPoolBoundary");
    assert_eq!(
        issue["fix"],
        json!({"action": "change_to_message_flow", "command": "shapedata.set", "params": {"id": flow, "page": PAGE, "row": "BpmnConnectingObjectType", "value": "Message Flow"}})
    );
    mends(&mut b, "SequenceFlowCrossingPoolBoundary", "change_to_message_flow", "Shape Data");
}

/// A message flow from a task of a pool to a task of the same pool offers the other change.
#[test]
fn a_message_flow_in_one_pool_offers_change_to_sequence_flow() {
    let (mut b, ()) = drawing(|b| {
        b.pool((5.5, 6.5));
        let (one, two) = (b.task((3.5, 6.5)), b.task((6.5, 6.5)));
        b.flow(MESSAGE, one, two);
    });
    mends(&mut b, "MessageFlowSamePool", "change_to_sequence_flow", "Shape Data");
}

/// No message flow may join a gateway, so no fix is offered for a sequence flow from a gateway of one pool to a task of another.
#[test]
fn a_flow_between_pools_from_a_gateway_has_no_fix() {
    let (mut b, ()) = drawing(|b| {
        b.pool((5.5, 6.5));
        b.pool((5.5, 3.0));
        let (gateway, task) = (b.gateway((3.5, 6.5)), b.task((6.5, 3.0)));
        b.flow(SEQUENCE, gateway, task);
    });
    let issue = one(&mut b, "SequenceFlowCrossingPoolBoundary");
    assert!(issue["fix"].is_null(), "{issue}");
}

/// The offer is asked when the list is asked for, not at the check: after the drawing changed so that the change no longer fits, there is none.
#[test]
fn an_offer_of_a_change_is_gone_when_the_drawing_no_longer_fits_it() {
    let (mut b, [_, two, flow]) = drawing(flow_between_pools);
    let issue = one(&mut b, "SequenceFlowCrossingPoolBoundary");
    assert_eq!(issue["fix"]["action"], "change_to_message_flow");
    // Both tasks in one pool: no message flow joins them.
    b.run("shape.move", json!({"ids": [two], "dx": 0.0, "dy": 3.5}));
    let gone = listed(&mut b, "SequenceFlowCrossingPoolBoundary");
    assert!(gone.len() == 1 && gone[0]["fix"].is_null(), "{gone:?}");
    run(b.session(), "edit.undo", json!({}));
    assert_eq!(listed(&mut b, "SequenceFlowCrossingPoolBoundary")[0]["fix"]["action"], "change_to_message_flow", "it fits again");
    // A flow that already is a message flow is not offered one.
    b.set(flow, "BpmnConnectingObjectType", "Message Flow");
    let changed = listed(&mut b, "SequenceFlowCrossingPoolBoundary");
    assert!(changed.len() == 1 && changed[0]["fix"].is_null(), "{changed:?}");
}

// ---- doubles -----------------------------------------------------------------------------------------------------------------------------------

/// The fix of the first issue of `name_u` selects the shapes `group`, which the query it names answers, on the page of the issue.
fn selects_the_group(b: &mut Bench, name_u: &str, group: &[u32]) {
    let found = raised(b, name_u);
    let issue = found.iter().find(|issue| issue["shape"] == json!(group[0])).unwrap_or_else(|| panic!("{name_u}: {found:?}"));
    assert_eq!(issue["fix"], json!({"action": "select_all", "command": "process.issue_shapes", "params": {"issue": issue["id"]}}));
    let answer = mend(b, issue);
    assert_eq!(answer["page"], json!(PAGE));
    let number = |shape: &Value| u32::try_from(shape.as_u64().unwrap()).unwrap();
    let mut shapes: Vec<u32> = answer["shapes"].as_array().unwrap().iter().map(number).collect();
    shapes.sort_unstable();
    let mut want = group.to_vec();
    want.sort_unstable();
    assert_eq!(shapes, want, "{name_u}: the shapes of the same group, and no other");
}

#[test]
fn flows_that_join_the_same_two_shapes_select_their_own_group() {
    let (mut b, [first, second]) = drawing(|b| {
        let (one, two, three) = (b.task((2.0, 6.0)), b.task((5.0, 6.0)), b.task((8.0, 6.0)));
        let first = [b.flow(SEQUENCE, one, two), b.flow(SEQUENCE, one, two)];
        [first, [b.flow(SEQUENCE, two, three), b.flow(SEQUENCE, two, three)]]
    });
    selects_the_group(&mut b, "DuplicateFlow", &first);
    selects_the_group(&mut b, "DuplicateFlow", &second);
}

/// Gives the shapes their texts, and the shapes.
fn named<const N: usize>(b: &mut Bench, shapes: [u32; N], words: [&str; N]) -> [u32; N] {
    for (shape, words) in shapes.iter().zip(words) {
        b.run("shape.set_text", json!({"id": shape, "text": words}));
    }
    shapes
}

#[test]
fn lanes_of_one_name_select_each_other_and_not_the_lanes_of_the_other_name() {
    let (mut b, lanes) = drawing(|b| {
        let pool = b.pool((5.5, 7.0));
        let mut lanes = vec![pool.lane];
        for _ in 0..3 {
            let last = lanes[lanes.len() - 1];
            lanes.push(id_of(&b.run("swimlane.insert", json!({"lane": last}))));
        }
        let lanes: [u32; 4] = lanes.try_into().unwrap();
        named(b, lanes, ["Sales", "Stock", "Sales", "Stock"])
    });
    selects_the_group(&mut b, "DuplicateLaneName", &[lanes[0], lanes[2]]);
    selects_the_group(&mut b, "DuplicateLaneName", &[lanes[1], lanes[3]]);
}

/// The two phases of a pool, both named `name`.
fn two_phases(b: &mut Bench, pool: Pool, name: &str) -> [u32; 2] {
    b.run("swimlane.insert_phase", json!({"phase": pool.lane}));
    let info = b.run("swimlane.info", json!({}));
    let made = info["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == pool.frame).unwrap();
    let phases = [id_of(&made["phases"][0]), id_of(&made["phases"][1])];
    named(b, phases, [name, name])
}

#[test]
fn phases_of_one_name_select_each_other() {
    let (mut b, phases) = drawing(|b| {
        let pool = b.pool((5.5, 7.0));
        two_phases(b, pool, "Plan")
    });
    selects_the_group(&mut b, "DuplicatePhaseName", &phases);
}

#[test]
fn catching_link_events_of_one_name_select_each_other() {
    let (mut b, links) = drawing(|b| {
        let links = [3.0, 6.0].map(|x| b.event("Intermediate", "Link", (x, 6.0)));
        named(b, links, ["Pay", "Pay"])
    });
    selects_the_group(&mut b, "DuplicateLinkCatch", &links);
}

#[test]
fn pools_of_one_name_select_each_other_and_not_the_pools_of_the_other_name() {
    let (mut b, pools) = drawing(|b| {
        let pools = [7.5, 6.0, 4.5, 3.0].map(|y| b.pool((5.5, y)).frame);
        named(b, pools, ["Supplier", "Customer", "Supplier", "Customer"])
    });
    selects_the_group(&mut b, "DuplicatePoolName", &[pools[0], pools[2]]);
    selects_the_group(&mut b, "DuplicatePoolName", &[pools[1], pools[3]]);
}

#[test]
fn elements_of_one_name_select_each_other_and_not_the_elements_of_the_other_name() {
    let (mut b, tasks) = drawing(|b| {
        let tasks = [(2.0, 6.0), (5.0, 6.0), (2.0, 3.0), (5.0, 3.0)].map(|at| b.task(at));
        named(b, tasks, ["Check", "Check", "Pay", "Pay"])
    });
    selects_the_group(&mut b, "DuplicateElementName", &tasks[..2]);
    selects_the_group(&mut b, "DuplicateElementName", &tasks[2..]);
    // A shape deleted leaves no double: the next check has none.
    b.run("shape.delete", json!({"ids": [tasks[0]]}));
    assert_eq!(raised(&mut b, "DuplicateElementName").len(), 2, "the Pay tasks are still doubled");
    b.run("shape.delete", json!({"ids": [tasks[2]]}));
    assert!(raised(&mut b, "DuplicateElementName").is_empty());
}

// ---- text and pages ----------------------------------------------------------------------------------------------------------------------------

/// Edit Text is a window command: a program sends it to a window. Text given to the event leaves no issue.
#[test]
fn a_link_event_without_a_name_offers_edit_text() {
    let (mut b, event) = drawing(|b| b.event("Intermediate", "Link", (5.0, 5.0)));
    let issue = one(&mut b, "LinkEventWithoutName");
    assert_eq!(issue["fix"], json!({"action": "edit_text", "command": "window.editText", "params": {"id": event}}));
    b.run("shape.set_text", json!({"id": event, "text": "Pay"}));
    assert!(raised(&mut b, "LinkEventWithoutName").is_empty());
}

#[test]
fn a_sub_process_without_a_page_offers_create_its_page_until_it_has_one() {
    let (mut b, sub) = drawing(|b| b.collapsed((5.0, 5.0)));
    let issue = one(&mut b, "SubProcessWithoutPage");
    assert_eq!(issue["fix"], json!({"action": "create_page", "command": "process.create_subprocess", "params": {"id": sub, "page": PAGE}}));
    mend(&mut b, &issue);
    // With its page the sub-process is not offered another one, though the list is the check's until the next one.
    let after = listed(&mut b, "SubProcessWithoutPage");
    assert!(after.len() == 1 && after[0]["fix"].is_null(), "{after:?}");
    run(b.session(), "edit.undo", json!({}));
    mends(&mut b, "SubProcessWithoutPage", "create_page", "New Sub-Process");
}

// ---- locks and files ---------------------------------------------------------------------------------------------------------------------------

/// A lock stands against a fix as it stands against the command, in the command's words.
#[test]
fn a_lock_refuses_a_fix_in_the_words_of_its_command() {
    let (mut b, loose) = drawing(|b| {
        let task = b.task((5.0, 5.0));
        b.flow(SEQUENCE, task, (8.0, 2.0))
    });
    let issue = one(&mut b, "NoTargetOrSource");
    b.run("layer.add", json!({"name": "Held"}));
    b.run("layer.assign", json!({"ids": [loose], "layers": ["Held"]}));
    b.run("layer.set", json!({"layer": "Held", "lock": true}));
    let fix = &issue["fix"];
    let refused = b.session().execute(fix["command"].as_str().unwrap(), &fix["params"]).unwrap_err().to_string();
    assert!(refused.contains("locked"), "{refused}");
}

/// A rule of a set of the same name, whatever its `ID` and words, gets the same button.
#[test]
fn a_rule_of_the_same_name_in_a_set_of_the_same_name_has_the_fix() {
    let mut b = Bench::new();
    let mut set = bpmn();
    for rule in &mut set.rules {
        rule.id += 100;
        rule.description = "Another program's words.".into();
    }
    b.session().import_rule_sets(vec![set, diacraft_bpmn()]).unwrap();
    let task = b.task((5.0, 5.0));
    b.flow(SEQUENCE, task, (8.0, 2.0));
    let issue = one(&mut b, "NoTargetOrSource");
    assert_eq!((issue["description"].as_str(), issue["fix"]["action"].as_str()), (Some("Another program's words."), Some("delete_connector")));
}
