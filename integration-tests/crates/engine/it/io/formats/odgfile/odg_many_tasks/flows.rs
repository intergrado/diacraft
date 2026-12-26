//! **What a Task with the flow to the next one takes of a save is held under a figure**, on pages that a person makes. The figure says how many Tasks a page may have, so a change that makes a shape
//! cost more is seen here.

use std::fmt::Write as _;

use diacraft_engine::Session;
use diacraft_engine::test_support::odg_saves::take_last;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The Tasks that a page holds with their flows.
const TASKS: u64 = 5_000;

fn name(at: usize) -> String {
    format!("Check order {at:04} and its parts")
}

/// The words on the flow to the Task `at`: every fourth has some.
fn words(at: usize) -> Option<String> {
    at.is_multiple_of(4).then(|| format!("Approved {at}"))
}

/// A process in a `.bpmn` file with its diagram, in a pool of three lanes: Tasks of three types with their names, and a flow from each to the next.
fn of_a_bpmn_file(dir: &Dir, count: usize) -> Session {
    let (top, left) = (|at: usize| at % 3 * 200 + 60, |at: usize| 100 + at * 200);
    let mut process = String::from(r#"<laneSet id="ls">"#);
    for lane in 0..3 {
        write!(process, r#"<lane id="lane{lane}" name="Lane {lane}">"#).unwrap();
        (lane..count).step_by(3).for_each(|at| write!(process, "<flowNodeRef>t{at}</flowNodeRef>").unwrap());
        process.push_str("</lane>");
    }
    process.push_str("</laneSet>");
    let mut diagram = String::new();
    let mut shape = |id: String, [x, y, w, h]: [usize; 4], more: &str| {
        let bounds = format!(r#"<dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/>"#);
        write!(diagram, r#"<bpmndi:BPMNShape id="{id}_di" bpmnElement="{id}"{more}>{bounds}</bpmndi:BPMNShape>"#).unwrap();
    };
    shape("pool".to_owned(), [0, 0, count * 200 + 130, 600], r#" isHorizontal="true""#);
    (0..3).for_each(|lane| shape(format!("lane{lane}"), [30, lane * 200, count * 200 + 100, 200], r#" isHorizontal="true""#));
    (0..count).for_each(|at| shape(format!("t{at}"), [left(at), top(at), 100, 80], ""));
    for at in 0..count {
        let kind = ["task", "userTask", "serviceTask"][at / 3 % 3];
        write!(process, r#"<{kind} id="t{at}" name="{}"/>"#, name(at)).unwrap();
    }
    for at in 1..count {
        let said = words(at).map_or_else(String::new, |words| format!(r#" name="{words}""#));
        write!(process, r#"<sequenceFlow id="f{at}"{said} sourceRef="t{}" targetRef="t{at}"/>"#, at - 1).unwrap();
        let (from, to) = ((left(at - 1) + 100, top(at - 1) + 40), (left(at), top(at) + 40));
        let middle = (from.0 + to.0) / 2;
        let points = [from, (middle, from.1), (middle, to.1), to].map(|(x, y)| format!(r#"<di:waypoint x="{x}" y="{y}"/>"#)).concat();
        write!(diagram, r#"<bpmndi:BPMNEdge id="f{at}_di" bpmnElement="f{at}">{points}</bpmndi:BPMNEdge>"#).unwrap();
    }
    let spaces = [
        "bpmndi=\"http://www.omg.org/spec/BPMN/20100524/DI",
        "dc=\"http://www.omg.org/spec/DD/20100524/DC",
        "di=\"http://www.omg.org/spec/DD/20100524/DI",
    ];
    let spaces = spaces.map(|space| format!(" xmlns:{space}\"")).concat();
    let text = format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"{spaces} id="d" targetNamespace="x"><collaboration id="c"><participant id="pool" name="Orders" processRef="p"/></collaboration><process id="p">{process}</process><bpmndi:BPMNDiagram id="di"><bpmndi:BPMNPlane id="pl" bpmnElement="c">{diagram}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram></definitions>"#
    );
    opened(&dir.write("made.bpmn", text.as_bytes()))
}

/// What the save of a page takes for each Task with its flow, the difference of a page of 60 and one of 40, of what `what` names, and what a save may take of it.
fn of_a_task(what: &str, make: impl Fn(&Dir, usize) -> Session) -> (u64, u64) {
    let of = |count: usize| {
        let dir = Dir::new();
        let mut s = make(&dir, count);
        super::save_as(&mut s, &dir, "tasks.odg");
        let taken = take_last();
        *taken.iter().find(|taken| taken.what == what).unwrap_or_else(|| panic!("not counted: {taken:?}"))
    };
    let (small, large) = (of(40), of(60));
    ((large.used - small.used).div_ceil(20), large.cap)
}

/// A group that a person makes has no name. A save looks through every shape of its page for what names it, which more than doubles the steps of each Task.
#[test]
fn a_group_on_a_page_of_five_thousand_tasks_leaves_a_quarter_of_the_steps_of_a_save() {
    let with_a_group = |dir: &Dir, count: usize| {
        let mut s = of_a_bpmn_file(dir, count);
        let page = doc(&s).pages.get(0).unwrap().id;
        let mut drop = |x: f64| id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": x, "y": -2.0 })));
        let ids = [drop(1.0), drop(4.0)];
        run(&mut s, "shape.group", json!({ "page": page, "ids": ids }));
        s
    };
    let ((alone, _), (steps, most)) = (of_a_task("steps of the copy", of_a_bpmn_file), of_a_task("steps of the copy", with_a_group));
    assert!(steps > alone * 2, "{steps} steps a Task with its flow, and {alone} on a page with no group");
    assert!(steps * TASKS * 5 / 4 <= most, "{steps} steps a Task with its flow, of {most} for the page");
}
