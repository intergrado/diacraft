use std::sync::Arc;

use diacraft_doc::{Issue, Kept, Rule, RuleSet};
use serde_json::{Value, json};

use crate::Session;
use crate::tally::core::{graphs_read, issues_looked_at, reset, rules_indexed};

/// A drawing with two rule sets of three rules each and 500 issues over two of the rules.
fn drawing_with_issues() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.edit("Rules and issues", |doc| {
        let v = Arc::make_mut(&mut doc.validation);
        for set in 1..=2_u32 {
            let rules = (1..=3).map(|id| Rule { id, name_u: Arc::from(format!("Rule{id}")), ..Rule::default() }).collect();
            let name: Arc<str> = Arc::from(format!("Set {set}"));
            v.rule_sets.push(Arc::new(RuleSet {
                id: set,
                name: Arc::clone(&name),
                name_u: name,
                description: Arc::from(""),
                enabled: true,
                hidden: None,
                rules,
                kept: Kept::default(),
            }));
        }
        for id in 1..=500_u32 {
            let rule_set = 1 + id % 2;
            v.issues.push(Arc::new(Issue { id, rule_set, rule: rule_set, ..Issue::default() }));
        }
        Ok(())
    })
    .unwrap();
    s
}

/// The `issues` of rule `rule` of the set `set` in a `process.rule_sets` answer.
fn counted(answer: &Value, set: usize, rule: usize) -> Option<u64> {
    answer["rule_sets"][set]["rules"][rule]["issues"].as_u64()
}

#[test]
fn the_issues_of_every_rule_are_counted_in_one_pass_over_the_issues() {
    let mut s = drawing_with_issues();
    reset();
    let answer = s.execute("process.rule_sets", &json!({})).unwrap();
    assert_eq!(issues_looked_at(), 500);
    assert_eq!((counted(&answer, 0, 0), counted(&answer, 1, 1), counted(&answer, 0, 1)), (Some(250), Some(250), Some(0)));
}

#[test]
fn the_rule_of_each_listed_issue_is_looked_up_in_an_index_read_once() {
    let mut s = drawing_with_issues();
    reset();
    let answer = s.execute("process.issues", &json!({})).unwrap();
    assert_eq!(rules_indexed(), 6);
    assert_eq!(answer["issues"].as_array().map(Vec::len), Some(500));
    assert_eq!(answer["issues"][0]["name_u"], json!("Rule2"));
}

/// The answer of `id`, which must succeed.
fn done(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// The `ID` of the BPMN shape `master` dropped with its middle at `(x, y)`.
fn dropped(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let made = done(s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// Two pools with a task in each and two sequence flows from the one task to the other, checked against the BPMN rules.
fn two_flows_between_pools() -> Session {
    let mut s = Session::new();
    done(&mut s, "file.new", json!({}));
    done(&mut s, "process.import_rules", json!({"from": "bpmn"}));
    dropped(&mut s, "bpmn.pool", 4.25, 8.0);
    dropped(&mut s, "bpmn.pool", 4.25, 5.0);
    let (one, two) = (dropped(&mut s, "bpmn.task", 3.0, 8.0), dropped(&mut s, "bpmn.task", 5.0, 5.0));
    for _ in 0..2 {
        let flow = dropped(&mut s, "bpmn.association", 8.0, 1.0);
        for (end, shape) in [("begin", one), ("end", two)] {
            done(&mut s, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": shape}}));
        }
        done(&mut s, "shapedata.set", json!({"id": flow, "row": "BpmnConnectingObjectType", "value": "Sequence Flow"}));
    }
    done(&mut s, "process.check_diagram", json!({}));
    s
}

#[test]
fn a_page_is_read_as_a_process_once_for_all_the_offers_to_change_its_flows() {
    let mut s = two_flows_between_pools();
    reset();
    let answer = done(&mut s, "process.issues", json!({}));
    let offers = answer["issues"].as_array().unwrap().iter().filter(|issue| issue["fix"]["action"] == "change_to_message_flow").count();
    assert_eq!((offers, graphs_read()), (2, 1), "{answer}");
}
