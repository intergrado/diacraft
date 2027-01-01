//! The text annotations, their leaders and the groups of a drawing in the file.

use super::*;

#[test]
fn v11_a_note_is_joined_by_its_line_or_by_its_leader_and_a_group_has_a_value() {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let [mind, tied] = ["Mind this", "Tied"].map(|text| d.drop(1, "text-annotation", text));
    let see = d.flow(1, "association", "see", [mind, t]);
    run(&mut d.s, "callout.attach", json!({"page": 1, "id": tied, "target": u}));
    let group = d.drop(1, "group", "Review.Q1");
    let out = d.export();

    let texts: Vec<String> = out.all("textAnnotation").iter().map(|note| note.child("text").unwrap().text()).collect();
    assert_eq!(texts, ["Mind this", "Tied"]);
    let ids = [format!("flow_1_{see}"), format!("artifact_1_{tied}_line")];
    let joined: Vec<_> = out.all("association").into_iter().map(|el| (el.attr("id").unwrap(), ends(el), el.attr("associationDirection"))).collect();
    // Each stands in the drawing order: the line of the leader with its annotation, before the connector that was drawn after it.
    let (by_line, by_leader) = ([format!("artifact_1_{mind}"), format!("activity_1_{t}")], [format!("artifact_1_{tied}"), format!("activity_1_{u}")]);
    assert_eq!(joined, [(ids[1].as_str(), by_leader, Some("None")), (ids[0].as_str(), by_line, Some("None"))]);
    assert_eq!(ids.each_ref().map(|id| out.edge(id).attr("diacraft:name")), [Some("see"), None]);
    let group = out.with_id(&format!("artifact_1_{group}"));
    let value = out.with_id(group.attr("categoryValueRef").unwrap());
    assert_eq!((group.local(), value.local(), value.attr("value")), ("group", "categoryValue", Some("Review.Q1")));
    assert_eq!(out.classes(), [""; 0]);

    let mut again = out.opened();
    for text in ["Mind this", "Tied", "Review.Q1", "T", "U"] {
        again.told(1, text);
    }
}

/// A group without a text names no value.
#[test]
fn a_group_without_a_text_has_no_value() {
    let mut d = Drawing::new();
    d.drop(1, "task", "T");
    let group = d.drop(1, "group", "");
    let out = d.export();
    assert_eq!(out.with_id(&format!("artifact_1_{group}")).attr("categoryValueRef"), None);
    assert!(out.all("category").is_empty());
}

/// The leader of a note that is tied to something that the file lacks is no association, and the note stays.
#[test]
fn a_note_tied_to_a_shape_that_is_left_out_has_no_line() {
    let mut d = Drawing::new();
    let hidden = d.drop(1, "task", "Gone");
    let other = d.rectangle(1, "Other");
    for target in [hidden, other] {
        let note = d.drop(1, "text-annotation", "Note");
        run(&mut d.s, "callout.attach", json!({"page": 1, "id": note, "target": target}));
    }
    d.hide(1, &[hidden]);
    let out = d.export();
    assert_eq!((out.all("textAnnotation").len(), out.all("association").len()), (2, 0));
    assert_eq!(out.noted("bpmn_write_flows_left_out").0, 0, "a leader is no flow");
}

/// A note in a pool stands in the process of the pool, and its leader to a step of another process in the collaboration.
#[test]
fn a_leader_to_another_process_stands_in_the_collaboration() {
    let mut d = Drawing::new();
    let (shop, desk) = d.pool(1, "Shop", 16.0);
    let step = d.put(1, desk, "task", "T");
    let outside = d.drop(1, "task", "U");
    let notes = [step, outside].map(|target| {
        let note = d.put(1, desk, "text-annotation", "Note");
        run(&mut d.s, "callout.attach", json!({"page": 1, "id": note, "target": target}));
        format!("artifact_1_{note}")
    });
    let out = d.export();
    let process = format!("process_1_{shop}");
    assert_eq!(notes.each_ref().map(|note| out.holder(note).attr("id")), [Some(process.as_str()); 2]);
    let held = notes.each_ref().map(|note| out.holder(&format!("{note}_line")).attr("id"));
    assert_eq!(held, [Some(process.as_str()), Some("collaboration_1")]);
}
