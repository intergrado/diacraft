//! The order of the shapes of a page: an open call activity or sub-process covers nothing that lies in it, whatever the order in the file.

use super::{diagram, file, only, read, shape};

/// A call of the process `p2`, drawn open with that process's shapes in it, the call's shape first or last in the diagram.
fn called(is_outline_first: bool) -> String {
    let outline = r#"<d:BPMNShape id="S_c1" bpmnElement="c1" isExpanded="true"><c:Bounds x="100" y="60" width="360" height="140"/></d:BPMNShape>"#;
    let content =
        [shape("s1", (130.0, 112.0, 36.0, 36.0)), shape("t1", (220.0, 95.0, 100.0, 70.0)), shape("e1", (380.0, 112.0, 36.0, 36.0))].concat();
    let shapes = if is_outline_first { format!("{outline}{content}") } else { format!("{content}{outline}") };
    let processes = r#"<process id="p1"><callActivity id="c1" calledElement="p2"/></process><process id="p2"><startEvent id="s1"/><task id="t1"/><endEvent id="e1"/></process>"#;
    file(&format!("{processes}{}", diagram("p1", "", &shapes)))
}

/// The ids of the shapes of the only page, from the back to the front.
fn order(file: &str) -> Vec<String> {
    only(&read(file)).nodes.iter().map(|node| node.label.id.to_string()).collect()
}

#[test]
fn an_open_call_activity_is_behind_what_lies_in_it_wherever_the_file_lists_it() {
    assert_eq!(order(&called(false)), ["c1", "s1", "t1", "e1"]);
    assert_eq!(order(&called(false)), order(&called(true)));
}

#[test]
fn a_closed_call_activity_keeps_its_place() {
    let closed = called(false).replace(r#" isExpanded="true""#, "");
    assert_eq!(order(&closed), ["s1", "t1", "e1", "c1"]);
}

#[test]
fn a_call_activity_in_an_open_sub_process_is_between_it_and_its_own_content() {
    let processes = r#"<process id="p1"><subProcess id="sp"><callActivity id="c1" calledElement="p2"/></subProcess></process><process id="p2"><task id="t1"/></process>"#;
    let shapes = [
        shape("t1", (150.0, 100.0, 100.0, 70.0)),
        r#"<d:BPMNShape id="S_c1" bpmnElement="c1" isExpanded="true"><c:Bounds x="100" y="60" width="300" height="140"/></d:BPMNShape>"#.to_owned(),
        r#"<d:BPMNShape id="S_sp" bpmnElement="sp" isExpanded="true"><c:Bounds x="80" y="40" width="360" height="200"/></d:BPMNShape>"#.to_owned(),
    ]
    .concat();
    assert_eq!(order(&file(&format!("{processes}{}", diagram("p1", "", &shapes)))), ["sp", "c1", "t1"]);
}

#[test]
fn an_open_sub_process_listed_after_its_content_is_behind_it() {
    let processes = r#"<process id="p1"><subProcess id="sp"><task id="t1"/></subProcess></process>"#;
    let shapes = [
        shape("t1", (150.0, 100.0, 100.0, 70.0)),
        r#"<d:BPMNShape id="S_sp" bpmnElement="sp" isExpanded="true"><c:Bounds x="80" y="40" width="360" height="200"/></d:BPMNShape>"#.to_owned(),
    ]
    .concat();
    assert_eq!(order(&file(&format!("{processes}{}", diagram("p1", "", &shapes)))), ["sp", "t1"]);
}
