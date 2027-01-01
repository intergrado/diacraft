//! **What a Task with the flow to the next one takes of a save and of a read is held under a figure**, on the two pages that a person makes: one drawn, and one opened from a `.bpmn` file. The figure says how many
//! Tasks a page may have, so a change that makes a shape cost more is seen here.

use std::fmt::Write as _;
use std::ops::Range;

use diacraft_engine::Session;
use diacraft_engine::test_support::odg_saves::take_last;
use serde_json::json;

use super::caps::move_one;
use super::{MOST_TASKS, TASK};
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

/// The Tasks of a row of the page that is drawn.
const ROW: usize = 40;

/// The Tasks of the two pages that are counted. The Task that is moved is the one in the middle of each, of one type on both, in one lane, and with no words on the flow to it, so that the two saves write
/// the same things. (Where a flow with words moves along, the save writes its file once more if that is within the caps.)
const COUNTED: [usize; 2] = [60, 132];

/// What a read of the file saved takes of the items that a read may take.
const READ: &str = "items of a read of the file";

/// What the index of a first save says that the drawing weighs, by the growth of the model: a figure for the memory, which no cap on items holds.
const WEIGHED: &str = "items of the drawing written";

/// What a save holds at once. The reads in it take what the memory leaves them: all of it on a small page, and a part on a large one. So two small pages do not say it of a large one, which `whole` saves.
const HELD: &str = "bytes of memory held at once";

/// The figures of the memory, which do not grow in a line up to the largest page.
pub(super) const OF_THE_MEMORY: [&str; 2] = [WEIGHED, HELD];

/// What a save or a read took of one cap: which it was, what the cap is on, what was taken and what may be.
type Took = (&'static str, &'static str, u64, u64);

/// The place of the Task `at` across and down: rows that go right and left in turn, every second Task lower, so that a flow in a row has two bends. No flow crosses the page back to its left side: the Tasks
/// dropped after it would stand on it, and a Task that is dropped on a flow parts it in two.
fn place(at: usize) -> (f64, f64) {
    let (row, along) = (at / ROW, at % ROW);
    let along = if row.is_multiple_of(2) { along } else { ROW - 1 - along };
    (1.0 + along as f64 * 1.5, 1.0 + row as f64 * 4.0 + (at % 2) as f64 * 2.0)
}

fn name(at: usize) -> String {
    format!("Check order {at:04} and its parts")
}

/// The words on the flow to the Task `at`: every fourth has some.
fn words(at: usize) -> Option<String> {
    at.is_multiple_of(4).then(|| format!("Approved {at}"))
}

/// Draws the Tasks `tasks` on `page` with their names, of three types, and a flow from each to the next. Answers with the shapes of the page in their order, and where the last Task is among them.
fn draw(s: &mut Session, page: u32, tasks: Range<usize>) -> (Vec<u32>, usize) {
    let (mut shapes, mut last): (Vec<u32>, _) = (Vec::new(), None);
    for at in tasks {
        let (x, y) = place(at);
        let id = id_of(&run(s, "shape.drop", json!({ "master": TASK, "page": page, "x": x, "y": y })));
        let kind = ["None", "User", "Service"][at % 3];
        for (cell, value) in [("BpmnId", format!("t{at}")), ("BpmnTaskType", kind.to_owned())] {
            run(s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": format!("Prop.{cell}.Value"), "formula": format!("\"{value}\"") }));
        }
        run(s, "shape.set_text", json!({ "page": page, "id": id, "text": name(at) }));
        let before = last.replace(shapes.len()).map(|before| shapes[before]);
        shapes.push(id);
        shapes.extend(before.map(|before| join(s, page, [before, id], at)));
    }
    (shapes, last.unwrap())
}

/// Draws the flow to the Task `at`.
fn join(s: &mut Session, page: u32, [from, to]: [u32; 2], at: usize) -> u32 {
    let asked =
        json!({ "from": { "id": from }, "to": { "id": to }, "page": page, "context": "tool", "stencil": "bpmn", "master": "bpmn.sequence-flow" });
    let flow = id_of(&run(s, "connector.add", asked));
    if let Some(words) = words(at) {
        run(s, "shape.set_text", json!({ "page": page, "id": flow, "text": words }));
    }
    flow
}

/// A page that is drawn, one Task after the other.
pub(super) fn drawn(_: &Dir, count: usize) -> Session {
    let mut s = pinned();
    let page = doc(&s).pages.get(0).unwrap().id;
    draw(&mut s, page, 0..count);
    s
}

/// The same page, of which each row is drawn on a page of its own and moved over. Each step of a drawing takes a time by the shapes of its page, so a page of thousands is made in minutes this way, and in
/// hours the other way.
pub(super) fn drawn_in_pieces(_: &Dir, count: usize) -> Session {
    let mut s = pinned();
    let page = doc(&s).pages.get(0).unwrap().id;
    let mut before = None;
    for start in (0..count).step_by(ROW) {
        let own = u32::try_from(run(&mut s, "page.add", json!({ "like": page }))["id"].as_u64().unwrap()).unwrap();
        let (shapes, last) = draw(&mut s, own, start..count.min(start + ROW));
        let moved = run(&mut s, "shape.transfer_page", json!({ "page": own, "to": page, "ids": shapes }));
        run(&mut s, "page.delete", json!({ "id": own }));
        let ids: Vec<u32> = moved["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect();
        assert_eq!(ids.len(), shapes.len(), "each shape of the row is moved: {moved}");
        if let Some(before) = before.replace(ids[last]) {
            join(&mut s, page, [before, ids[0]], start);
        }
    }
    s
}

/// The same process in a `.bpmn` file with its diagram, in a pool of three lanes.
pub(super) fn of_a_bpmn_file(dir: &Dir, count: usize) -> Session {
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

/// What the first save of a page of `count` Tasks takes of each cap, a read of the file it made, and the save after one Task was moved in that file.
fn taken(count: usize, make: impl Fn(&Dir, usize) -> Session) -> Vec<Took> {
    let dir = Dir::new();
    let mut s = make(&dir, count);
    let last = |save: &'static str| take_last().into_iter().map(move |taken| (save, taken.what, taken.used, taken.cap));
    super::save_as(&mut s, &dir, "tasks.odg");
    let mut taken: Vec<Took> = last("the first save").collect();
    let limits = diacraft_odg::Limits::default();
    let (read, report) = diacraft_odg::read_partial(&dir.read("tasks.odg"), &limits);
    read.unwrap();
    taken.push(("a read", READ, report.work.items, limits.max_items as u64));
    taken.push(("a read", "nodes of the trees held at once", report.index.read_cost().tree_nodes, limits.max_read_xml_nodes as u64));
    let mut again = opened(&dir.path("tasks.odg"));
    move_one(&mut again);
    run(&mut again, "file.save", json!({}));
    taken.extend(last("a save after a move"));
    taken
}

/// What a page of `tasks` Tasks takes of each cap, by what each Task that the larger of the two pages has more takes with its flow.
fn of_a_page(tasks: u64, make: impl Fn(&Dir, usize) -> Session) -> Vec<Took> {
    let [(small, few), (large, many)] = COUNTED.map(|count| (taken(count, &make), count as u64));
    let grown = |(small, large): (&Took, &Took)| {
        let each = large.2.saturating_sub(small.2).div_ceil(many - few);
        let all = large.2 + each * (tasks - many);
        eprintln!("{}, {}: {each} for a Task with its flow, {all} of {} for {tasks} Tasks", large.0, large.1, large.3);
        (large.0, large.1, all, large.3)
    };
    small.iter().zip(&large).map(grown).collect()
}

/// A page of `tasks` Tasks passes no cap of a save that grows in a line with the page, nor one of a read of its file.
fn there_is_room_for(tasks: u32, make: impl Fn(&Dir, usize) -> Session) {
    let taken = of_a_page(u64::from(tasks), make);
    let past: Vec<_> = taken.iter().filter(|(_, what, used, cap)| !OF_THE_MEMORY.contains(what) && used > cap).collect();
    assert!(taken.iter().any(|(_, what, used, _)| *what == READ && *used > 0), "the read is counted: {taken:?}");
    assert!(past.is_empty(), "past what may be taken for {tasks} Tasks: {past:?}");
}

#[test]
fn a_page_that_is_drawn_has_room_for_five_thousand_tasks_with_their_flows() {
    there_is_room_for(MOST_TASKS, drawn);
}

#[test]
fn a_page_of_a_bpmn_file_has_room_for_as_many_tasks_as_a_file_is_said_to_hold() {
    there_is_room_for(MOST_TASKS, of_a_bpmn_file);
}

/// The large pages are measured on ones that are drawn in pieces, so such a page takes of every cap what one takes that is drawn in one go, to a thirtieth. (The two files hold as many elements and are of one size.
/// A shape that is moved to another page holds a little more in the drawing, and so asks for one to three hundredths more steps and memory.)
#[test]
fn a_page_drawn_in_pieces_takes_what_a_page_drawn_in_one_go_takes() {
    let (one, pieces) = (taken(ROW * 3, drawn), taken(ROW * 3, drawn_in_pieces));
    let others: Vec<_> = one.iter().zip(&pieces).filter(|(one, pieces)| one.2.abs_diff(pieces.2) * 30 > one.2).collect();
    assert!(one.len() == pieces.len() && others.is_empty(), "{others:?}");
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
    let steps = |make: &dyn Fn(&Dir, usize) -> Session| {
        let taken = of_a_page(u64::from(MOST_TASKS), make);
        taken.iter().find(|(_, what, ..)| *what == "steps of the copy").map(|(_, _, used, cap)| (*used, *cap)).unwrap()
    };
    let ((alone, _), (grouped, most)) = (steps(&of_a_bpmn_file), steps(&with_a_group));
    assert!(grouped > alone * 2, "{grouped} steps, and {alone} on a page with no group");
    assert!(grouped * 5 / 4 <= most, "{grouped} steps of {most}");
}

#[cfg(target_os = "linux")]
mod whole {
    //! The two pages as large as they may be, saved, opened, changed and saved again, each in a process of its own: the counts above say that they pass no cap, and not that they are saved.

    use super::super::held::{child_of_a_page, saves_say_what_they_hold};
    use super::{Dir, MOST_TASKS, drawn_in_pieces, move_one, of_a_bpmn_file};

    /// Where the tests that are run as a child stand.
    const HERE: &str = "io::formats::odgfile::odg_many_tasks::flows::whole";

    #[test]
    #[ignore = "a child process of the tests below"]
    fn child_that_draws() {
        child_of_a_page(|count| drawn_in_pieces(&Dir::new(), count), move_one);
    }

    #[test]
    #[ignore = "a child process of the tests below"]
    fn child_with_a_bpmn_file() {
        child_of_a_page(|count| of_a_bpmn_file(&Dir::new(), count), move_one);
    }

    #[test]
    #[ignore = "some ten minutes and 3 GB without optimisation"]
    fn a_page_of_five_thousand_tasks_that_is_drawn_is_saved_and_saved_again() {
        saves_say_what_they_hold(&format!("{HERE}::child_that_draws"), MOST_TASKS as usize);
    }

    #[test]
    #[ignore = "some ten minutes and 3 GB without optimisation"]
    fn a_page_of_five_thousand_tasks_from_a_bpmn_file_is_saved_and_saved_again() {
        saves_say_what_they_hold(&format!("{HERE}::child_with_a_bpmn_file"), MOST_TASKS as usize);
    }
}
