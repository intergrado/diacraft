//! Whether BPMN allows a flow, asked by the command `bpmn.may_join`: of drawings made by hand, of the same drawings saved and opened again, and of a page past the limits.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::process_graph::{drop_at, id_at, put_in, tasks};
use crate::support::native_common::Dir;
use crate::{run, snapshot};

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s
}

fn asked(s: &mut Session, params: Value) -> Value {
    run(s, "bpmn.may_join", params)
}

/// The reason for each of `pairs`, for a flow of the kind `kind`; `null` for one that is allowed.
fn reasons(s: &mut Session, kind: &str, pairs: &[[u64; 2]]) -> Vec<Value> {
    pairs.iter().map(|[from, to]| asked(s, json!({"from": from, "to": to, "kind": kind}))["reason"].clone()).collect()
}

/// `s` saved as a `.vsdx` drawing and opened again.
fn opened_again(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({"path": path}));
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": path}));
    opened
}

#[test]
fn a_flow_that_would_pass_the_edge_of_a_sub_process_is_refused_in_the_drawing_and_in_its_file() {
    let (mut s, dir) = (blank(), Dir::new());
    let sub_process = drop_at(&mut s, "expanded-sub-process", "Handle", 5.0, 5.0);
    let [inside, outside] = [("Look", 5.0), ("Order", 1.0)].map(|(name, at)| drop_at(&mut s, "task", name, at, at));
    put_in(&mut s, inside, sub_process);
    let pairs = [[outside, sub_process], [outside, inside], [sub_process, inside]];
    let expected = [json!(null), json!("crosses_subprocess"), json!("crosses_subprocess")];
    assert_eq!(reasons(&mut s, "sequence", &pairs), expected);
    assert_eq!(reasons(&mut opened_again(&mut s, &dir, "sub-process.vsdx"), "sequence", &pairs), expected);
}

#[test]
fn a_message_flow_is_refused_for_the_same_reasons_in_the_drawing_and_in_its_file() {
    let (mut s, dir) = (blank(), Dir::new());
    let frames = [8.0, 3.0].map(|y| drop_at(&mut s, "pool", "", 5.0, y));
    let told = run(&mut s, "swimlane.info", json!({"page": 1}));
    let lanes = frames.map(|frame| {
        let structure = told["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == frame).unwrap();
        id_at(&structure["lanes"][0], "id")
    });
    let mut put = |master: &str, x: f64, pool: usize| {
        let id = drop_at(&mut s, master, "", x, [8.0, 3.0][pool]);
        put_in(&mut s, id, lanes[pool]);
        id
    };
    let (task, other) = (put("task", 3.0, 0), put("task", 5.0, 0));
    let [start, starts_by_message] = [2.5, 3.5].map(|x| put("start-event", x, 1));
    let (end, gateway) = (put("end-event", 4.5, 1), put("gateway", 6.0, 1));
    run(&mut s, "shapedata.set", json!({"id": starts_by_message, "row": "BpmnTriggerOrResult", "value": "Message"}));
    let targets = [
        (other, json!("same_pool")),
        (frames[0], json!("same_pool")),
        (frames[1], json!(null)),
        (start, json!("event_without_message")),
        (starts_by_message, json!(null)),
        (end, json!("message_into_end")),
        (gateway, json!("not_a_message_end")),
    ];
    let pairs: Vec<[u64; 2]> = targets.iter().map(|(to, _)| [task, *to]).collect();
    let expected: Vec<Value> = targets.into_iter().map(|(_, reason)| reason).collect();
    assert_eq!(reasons(&mut s, "message", &pairs), expected);
    assert_eq!(reasons(&mut opened_again(&mut s, &dir, "pools.vsdx"), "message", &pairs), expected);
}

#[test]
fn the_answer_names_the_flow_or_says_why_there_is_none_and_the_drawing_stays_as_it_is() {
    let mut s = blank();
    let [task, end, note] = [("task", 1.0), ("end-event", 3.0), ("text-annotation", 5.0)].map(|(master, x)| drop_at(&mut s, master, "", x, 5.0));
    let plain = id_at(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 5.0})), "id");
    let before = snapshot(&s);
    let allowed = |flow: Value| json!({"page": 1, "allowed": true, "flow": flow, "reason": null, "words": null});
    let refused = json!({
        "page": 1, "allowed": false, "flow": "sequence", "reason": "out_of_end",
        "words": "No sequence flow leaves an end event. For a message to another pool, set its result to Message and draw a message flow."
    });
    for (params, expected) in [
        (json!({"from": task, "to": end}), allowed(json!("sequence"))),
        (json!({"from": end, "to": task}), refused.clone()),
        (json!({"from": end}), refused.clone()),
        (json!({"from": end, "kind": "sequence", "page": 1}), refused),
        (json!({"from": task}), allowed(json!("sequence"))),
        (json!({"to": task}), allowed(json!("sequence"))),
        (json!({}), allowed(json!("sequence"))),
        (json!({"from": end, "to": note}), allowed(json!("association"))),
        (json!({"from": end, "to": plain}), allowed(json!(null))),
        (json!({"from": plain, "to": task, "kind": "message"}), allowed(json!(null))),
    ] {
        assert_eq!(asked(&mut s, params.clone()), expected, "{params}");
    }
    assert_eq!(snapshot(&s), before, "a question changes nothing");
}

#[test]
fn a_question_that_has_no_answer_is_refused_in_words() {
    let mut s = Session::isolated();
    assert!(s.execute("bpmn.may_join", &json!({})).is_err(), "no drawing is open");
    run(&mut s, "file.new", json!({}));
    let task = drop_at(&mut s, "task", "", 3.0, 5.0);
    for (params, words) in [
        (json!({"from": task, "kind": "association"}), "`kind` must be `sequence` or `message`, not `association`"),
        (json!({"from": task, "to": 999, "page": 1}), "999"),
        (json!({"from": task, "page": 9}), "no page 9"),
    ] {
        let refused = s.execute("bpmn.may_join", &params).unwrap_err().to_string();
        assert!(refused.contains(words), "{params}: {refused}");
    }
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("5001.vsdx", &tasks(5_001))}));
    let refused = s.execute("bpmn.may_join", &json!({"from": 1, "to": 2})).unwrap_err().to_string();
    assert!(refused.contains("This page has more than 5,000 BPMN elements."), "{refused}");
}
