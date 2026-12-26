//! Files made to take more than they may, or to lead a reader in a circle.

use std::fmt::Write;

use diacraft_bpmn::ErrorKind;
use diacraft_bpmn::model::{End, Form, Kind, Task};
use diacraft_bpmn::notes::{class, xpdl_class};

use crate::support::{
    assert_told, block, flow, ids, kind, link, one_process, only, open, package, process, refused, step, steps_and_flows, task, task_of, try_open,
};

/// A package whose process holds a block on the first of `count` sets, each of which holds a block on the next.
fn nested_sets(count: usize) -> String {
    let mut sets = String::new();
    for at in 1..=count {
        let inner = if at < count { block(&format!("b{at}"), &format!("S{}", at + 1)) } else { task("last") };
        write!(sets, r#"<ActivitySet Id="S{at}">{}</ActivitySet>"#, steps_and_flows(&inner, "")).unwrap();
    }
    package(&process("p", &format!("<ActivitySets>{sets}</ActivitySets>{}", steps_and_flows(&block("b", "S1"), ""))))
}

/// A package with a pool whose lanes are `count`, each in the next.
fn nested_lanes(count: usize) -> String {
    let lanes: String = (1..=count).map(|at| format!(r#"<Lane Id="L{at}" ParentLane="L{}"/>"#, at + 1)).collect();
    package(&format!(r#"<Pools><Pool Id="P"><Lanes>{lanes}<Lane Id="L{}"/></Lanes></Pool></Pools>"#, count + 1))
}

#[test]
fn v32_a_file_past_a_limit_is_refused_in_words_that_name_it() {
    assert_eq!(refused(&nested_sets(70)), "sub-processes are nested more than 32 levels deep");
    assert_eq!(refused(&nested_sets(33)), "sub-processes are nested more than 32 levels deep");
    for count in [16, 32] {
        let drawing = open(&nested_sets(count));
        assert_eq!(ids(&drawing), ["b"]);
        assert_told(&drawing, &[(class::SUBPROCESS_CONTENT_HIDDEN, 1, &["b"])]);
    }
    let steps = |count: usize| (0..count).map(|at| task(&format!("t{at}"))).collect::<String>();
    assert_eq!(refused(&one_process(&steps(20_001), "")), "the file has more than 20000 steps, artifacts and data shapes");
    let lanes: String = (0..300).map(|at| format!(r#"<Lane Id="L{at}"/>"#)).collect();
    assert_eq!(refused(&package(&format!(r#"<Pools><Pool Id="P"><Lanes>{lanes}</Lanes></Pool></Pools>"#))), "a pool has more than 128 lanes");
    let flows: String = (1..1_000).map(|at| flow(&format!("f{at}"), &format!("t{}", at - 1), &format!("t{at}"))).collect();
    let drawing = open(&one_process(&steps(1_000), &flows));
    assert_eq!((only(&drawing).nodes.len(), only(&drawing).links.len()), (1_000, 999));
    assert_told(&drawing, &[]);
}

#[test]
fn each_other_count_has_its_limit_too() {
    let flows: String = (0..20_001).map(|_| flow("", "a", "a")).collect();
    assert_eq!(refused(&one_process(&task("a"), &flows)), "the file has more than 20000 transitions, message flows and associations");
    let processes = "<WorkflowProcess/>".repeat(1_025);
    assert_eq!(refused(&package(&format!("<WorkflowProcesses>{processes}</WorkflowProcesses>"))), "the file has more than 1024 processes");
    let sets = "<ActivitySet/>".repeat(20_001);
    assert_eq!(refused(&package(&process("p", &format!("<ActivitySets>{sets}</ActivitySets>")))), "the file has more than 20000 activity sets");
    assert_eq!(refused(&nested_lanes(17)), "lanes are nested more than 16 levels deep");
    assert_eq!(only(&open(&nested_lanes(15))).pools[0].lanes.len(), 1);
    let points = r#"<Coordinates XCoordinate="1" YCoordinate="1"/>"#.repeat(200_001);
    let path = format!("<ConnectorGraphicsInfos><ConnectorGraphicsInfo>{points}</ConnectorGraphicsInfo></ConnectorGraphicsInfos>");
    let long = format!(r#"<Transition Id="f" From="a" To="a">{path}</Transition>"#);
    assert_eq!(refused(&one_process(&task("a"), &long)), "the connectors have more than 200000 points");
}

#[test]
fn a_file_too_deep_too_long_or_too_full_is_refused() {
    let deep = "<Object>".repeat(200) + &"</Object>".repeat(200);
    assert_eq!(refused(&package(&deep)), "its elements are nested more than 128 levels deep");
    let long = "i".repeat(1 << 20);
    assert_eq!(refused(&one_process(&task(&long), "")), "an attribute holds more than 262144 bytes");
    let full = one_process(&"<Activity/>".repeat(1_000_000), "");
    let refusal = try_open(&full).unwrap_err();
    assert_eq!((refusal.kind, refusal.words.as_str()), (ErrorKind::TooLarge, "the file has more than 1000000 items of XML"));
    let fits = "i".repeat(200 << 10);
    let drawing = open(&one_process(&task(&fits), &flow(&fits, &fits, "none")));
    assert_eq!(ids(&drawing), [fits.as_str()]);
    assert_eq!(drawing.notes.get(class::REFERENCE_UNRESOLVED).unwrap().cases[0].chars().count(), 60);
}

#[test]
fn what_refers_to_itself_or_in_a_circle_is_read_once() {
    // Two processes that call each other.
    let call = |id: &str, of: &str| step(id, &format!(r#"<Implementation><SubFlow Id="{of}"/></Implementation>"#));
    let one = |id: &str, of: &str| format!(r#"<WorkflowProcess Id="{id}">{}</WorkflowProcess>"#, steps_and_flows(&call(&format!("in-{id}"), of), ""));
    let drawing = open(&package(&format!("<WorkflowProcesses>{}{}</WorkflowProcesses>", one("p", "q"), one("q", "p"))));
    assert_eq!(ids(&drawing), ["in-p", "in-q"]);
    assert!(only(&drawing).nodes.iter().all(|node| matches!(node.kind, Kind::Activity { form: Form::CallOfProcess, .. })));
    assert_told(&drawing, &[]);

    // A task that is of its own kind, two that are each of the other's, and a flow from a step to itself.
    let of = |id: &str, of: &str| task_of(id, &format!(r#"<TaskReference TaskRef="{of}"/>"#));
    let drawing = open(&one_process(&(of("a", "a") + &of("b", "c") + &of("c", "b")), &flow("f", "a", "a")));
    for id in ["a", "b", "c"] {
        assert!(matches!(kind(&drawing, id), Kind::Activity { form: Form::Task { task: Task::Plain, .. }, .. }));
    }
    assert_eq!((link(&drawing, "f").from, link(&drawing, "f").to), (End::Node(0), End::Node(0)));
    assert_told(&drawing, &[]);

    // An event on itself, and an association that joins itself.
    let event = step("e", r#"<Event><IntermediateEvent Trigger="Timer" Target="e"/></Event>"#);
    let file = one_process(&event, "")
        .replace("<WorkflowProcesses>", r#"<Associations><Association Id="x" Source="x" Target="e"/></Associations><WorkflowProcesses>"#);
    let drawing = open(&file);
    assert_eq!((ids(&drawing), only(&drawing).links.len()), (vec!["e"], 0));
    assert_told(&drawing, &[(class::BOUNDARY_UNATTACHED, 1, &["e"]), (class::REFERENCE_UNRESOLVED, 2, &["x: Source", "e: Target"])]);

    // A lane in itself.
    let drawing = open(&package(r#"<Pools><Pool Id="P"><Lanes><Lane Id="L" ParentLane="L"><NestedLane LaneId="L"/></Lane></Lanes></Pool></Pools>"#));
    assert_eq!(only(&drawing).pools[0].lanes.len(), 1);
    assert_told(&drawing, &[]);
}

#[test]
fn a_circle_of_sets_that_no_step_opens_is_told_once() {
    let set = |id: &str, of: &str| format!(r#"<ActivitySet Id="{id}">{}</ActivitySet>"#, steps_and_flows(&block(&format!("b{id}"), of), ""));
    let sets = set("A", "B") + &set("B", "A") + &set("C", "C") + &set("D", "A");
    let drawing = open(&package(&process("p", &format!("<ActivitySets>{sets}</ActivitySets>{}", steps_and_flows(&task("t"), "")))));
    assert_eq!(ids(&drawing), ["t"]);
    // The set `D`, which no block names, leads to `A` and `B`.
    assert_told(&drawing, &[(class::NOT_DEPICTED, 2, &["D", "C"])]);
}

#[test]
fn pools_without_a_frame_and_names_that_find_nothing_are_each_passed_over() {
    // Pools that ask for no border are none of the drawing's, so its limit of pools does not end the read of them.
    let pools = r#"<Pool BoundaryVisible="0"><Lanes><Lane/></Lanes></Pool>"#.repeat(50_000);
    let drawing = open(&package(&format!("<Pools>{pools}</Pools>")));
    assert!(only(&drawing).pools.is_empty());
    assert_told(&drawing, &[(xpdl_class::NOTHING_TO_DRAW, 1, &[])]);

    // What names nothing is told with the id of the lane, which is long.
    let long = "i".repeat(200 << 10);
    let inner = r#"<NestedLane LaneId="x"/>"#.repeat(100_000);
    let drawing = open(&package(&format!(r#"<Pools><Pool><Lanes><Lane Id="{long}">{inner}</Lane></Lanes></Pool></Pools>"#)));
    assert_eq!(only(&drawing).pools[0].lanes.len(), 1);
    assert_told(&drawing, &[(class::REFERENCE_UNRESOLVED, 100_000, &[&long[..60]])]);
}
