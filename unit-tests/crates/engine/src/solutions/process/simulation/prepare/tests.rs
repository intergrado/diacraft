//! A page and a scenario made ready to run, and what refuses them.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Connect, Connects, Owner, RowKey, Value};
use diacraft_sim::{Distribution, FlowId, Kind, NodeId, ProcessId, ResourceId, Run, TimeUnit, Timing, Trigger};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use super::*;
use crate::Session;
use crate::draw::{page_mut, shape_mut};
use crate::solutions::process::simulation::fixtures::{cost, data, drop_on, join, role, run, session, simulation, with};

/// A start event, a task and an end event with two flows, by their `ID`s in this order.
fn process() -> (Session, [u32; 5]) {
    let mut s = session();
    let [start, task, end] = [("start-event", 1.0), ("task", 3.5), ("end-event", 6.0)].map(|(master, x)| drop_on(&mut s, 1, master, x, 5.0));
    let (into, out) = (join(&mut s, start, task), join(&mut s, task, end));
    (s, [start, task, end, into, out])
}

fn message<T: std::fmt::Debug>(refused: Result<T, Problem>) -> String {
    refused.unwrap_err().message
}

#[test]
fn a_page_without_a_scenario_is_made_ready_with_the_values_of_its_shapes() {
    let (mut s, [start, task, end, into, out]) = process();
    run(&mut s, "simulation.rows_add", json!({"ids": [task]}));
    run(&mut s, "shapedata.set", json!({"id": task, "row": "BpmnProcessingTime", "value": "10 min"}));
    let ready = prepare(s.document().unwrap(), 1, None, Level::Time).unwrap();
    let shape = |id: u32| Place::Shape { page: 1, id };
    assert_eq!(ready.places, [start, task, end, into, out].map(shape));
    assert_eq!(ready.scenario.nodes[1].time, Some(Timing { draw: Distribution::Constant(10.0), unit: TimeUnit::Minute }));
    assert_eq!(ready.scenario.nodes[0].arrivals, None);
    assert!(ready.notes.is_empty(), "{:?}", ready.notes);
}

#[test]
fn a_place_is_that_of_the_element_the_flow_or_the_resource_and_the_whole_has_none() {
    let (s, [start, _, _, into, _]) = process();
    let mut ready = prepare(s.document().unwrap(), 1, None, Level::Validation).unwrap();
    ready.places.push(Place::Resource(9));
    let shape = |id: u32| Some(Place::Shape { page: 1, id });
    assert_eq!(ready.place(At::Node(NodeId(0))), shape(start));
    assert_eq!(ready.place(At::Flow(FlowId(0))), shape(into));
    assert_eq!(ready.place(At::Resource(ResourceId(0))), Some(Place::Resource(9)));
    assert_eq!((ready.place(At::Model), ready.place(At::Process(ProcessId(0)))), (None, None));
    assert_eq!(ready.place(At::Resource(ResourceId(1))), None);
    assert_eq!(ready.place(At::Resource(ResourceId(u32::MAX))), None);
}

/// The process with the scenarios `scenarios`, as a file has them.
fn holding(scenarios: &str) -> (Document, [u32; 5]) {
    let (s, ids) = process();
    let held = format!(r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{scenarios}</bpsim:BPSimData>"#);
    (with(s.document().unwrap().clone(), &data("1", &held)), ids)
}

#[test]
fn a_page_a_scenario_and_the_results_of_a_run_that_cannot_be_run_are_refused_in_words() {
    let (doc, _) = holding(r#"<bpsim:Scenario id="S1" name="Today"/><bpsim:Scenario id="S2" name="Results of Today" result="S1"/>"#);
    let refused = |page: u32, scenario: Option<&str>| message(prepare(&doc, page, scenario, Level::Validation));
    assert_eq!(refused(9, None), "There is no page 9.");
    assert_eq!(refused(1, Some("S9")), "The drawing has no scenario S9.");
    assert_eq!(refused(1, Some("S2")), "Results of Today holds the results of a run. Choose another scenario.");
    assert!(prepare(&doc, 1, Some("S1"), Level::Validation).is_ok());
}

/// A program names any scenario, and a file gives a scenario any name.
#[test]
fn a_refusal_repeats_no_control_character_of_the_scenario_asked_for_or_of_a_name_in_the_file() {
    let (doc, _) = holding(r#"<bpsim:Scenario id="S1" name="Today"/><bpsim:Scenario id="S2" name="Results&#10;of&#9;Today" result="S1"/>"#);
    let refused = |scenario: &str| message(prepare(&doc, 1, Some(scenario), Level::Validation));
    for (scenario, start) in [("S\n9\u{7}", "The drawing has no scenario S"), ("S2", "Results")] {
        let words = refused(scenario);
        assert!(words.starts_with(start) && !words.chars().any(char::is_control), "{words:?}");
    }
}

/// Broken values of the third level are nobody's at the first.
#[test]
fn a_need_that_is_not_read_is_told_at_the_level_that_reads_needs() {
    let (s, [_, task, ..]) = process();
    let held = simulation(&[role(&format!("p1.s{task}.r1"), "a guess") + &cost(&format!("p1.s{task}"))]);
    let doc = with(s.document().unwrap().clone(), &data("1", &held));
    let notes = |level: Level| prepare(&doc, 1, Some("S1"), level).unwrap().notes;
    assert!(notes(Level::Validation).is_empty() && notes(Level::Time).is_empty());
    let told = notes(Level::Resources);
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].at, Place::Shape { page: 1, id: task });
}

#[test]
fn a_drawing_is_the_same_after_it_was_made_ready() {
    let (s, _) = process();
    let before = s.document().unwrap().clone();
    prepare(s.document().unwrap(), 1, None, Level::Resources).unwrap();
    assert_eq!(*s.document().unwrap(), before);
}

/// `doc` with the event `event` attached to the task `task` by its text handle.
fn attached(mut doc: Document, event: u32, task: u32) -> Document {
    let place = doc.find_shape(Owner::Page(1), event).unwrap().path;
    for cell in ["X", "Y"] {
        let formula = format!("PAR(PNT(Sheet.{task}!Connections.X1,Sheet.{task}!Connections.Y1))");
        let addr = CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell);
        let sheet = Arc::make_mut(&mut shape_mut(&mut doc, 1, &place).unwrap().sheet);
        sheet.set_cell(&addr, Cell::with_formula(&formula, Some(Value::from_text("0")))).unwrap();
    }
    let glued = Connect {
        from_sheet: event,
        from_cell: Some(Arc::from("Controls.Row_1")),
        to_sheet: task,
        to_cell: Some(Arc::from("Connections.X1")),
        ..Connect::default()
    };
    let page = page_mut(&mut doc, 1).unwrap();
    page.connects = Connects::from_vec(page.connects.iter().cloned().chain([glued]).collect());
    doc
}

#[test]
fn a_timer_on_the_edge_of_a_task_ends_its_work_and_the_token_goes_the_way_of_the_timer() {
    let (mut s, [start, task, ..]) = process();
    let (late, told) = (drop_on(&mut s, 1, "intermediate-event", 3.5, 4.0), drop_on(&mut s, 1, "end-event", 6.0, 2.0));
    join(&mut s, late, told);
    run(&mut s, "shapedata.set", json!({"id": late, "row": "BpmnTriggerOrResult", "value": "Timer"}));
    for (id, key, value) in [(start, "arrivals", json!(1)), (task, "time", json!(30)), (late, "interval", json!(20))] {
        run(&mut s, "simulation.set", json!({"ids": [id], key: value}));
    }
    let doc = attached(s.document().unwrap().clone(), late, task);
    let ready = prepare(&doc, 1, Some("S1"), Level::Time).unwrap();
    assert_eq!(ready.model.nodes[3].kind, Kind::Boundary { on: NodeId(1), trigger: Trigger::Timer, interrupts: true });
    let mut going = Run::new(ready.model, ready.scenario, Level::Time).unwrap();
    while going.progress().ended.is_none() {
        going.step(1_000);
    }
    let results = going.results();
    let completed = [1, 2, 4].map(|at: usize| results.nodes[at].completed);
    assert_eq!(completed, [0, 0, 1], "the task, the end after it and the end after the timer");
    assert_eq!(results.at, diacraft_sim::Ticks::of(20.0, TimeUnit::Minute));
}

/// The page 1 with `count` tasks in a row, each joined to the next, as a file of another program may hold them.
fn row_of(count: u32) -> Document {
    let task = |id: u32| {
        let shape = ShapeBuilder::new(id).row_cell("Property", None, RowKey::name("BpmnElementType"), "Value", "Sub-Process");
        shape.row_cell("User", None, RowKey::name("msvShapeCategories"), "Value", "Task")
    };
    let flow = |id: u32| {
        let shape = ["BeginX", "BeginY", "EndX", "EndY"].iter().fold(ShapeBuilder::new(id), |shape, cell| shape.cell(cell, "1"));
        shape.row_cell("Property", None, RowKey::name("BpmnConnectingObjectType"), "Value", "Sequence Flow")
    };
    let shapes = (1..=count).map(task).chain((1..count).map(|at| flow(count + at)));
    let mut doc = DocBuilder::new().page(1, shapes.fold(PageBuilder::new(), PageBuilder::shape)).build();
    let glued = |flow: u32, cell: &str, to: u32| Connect {
        from_sheet: flow,
        from_cell: Some(Arc::from(cell)),
        to_sheet: to,
        to_cell: Some(Arc::from("PinX")),
        ..Connect::default()
    };
    let rows = (1..count).flat_map(|at| [glued(count + at, "BeginX", at), glued(count + at, "EndX", at + 1)]).collect();
    page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(rows);
    doc
}

/// The steps that making a model of [`row_of`] `count` tasks takes.
fn steps_of(count: u32) -> usize {
    let doc = row_of(count);
    let before = crate::tally::core::model_steps();
    let ready = prepare(&doc, 1, None, Level::Resources).unwrap();
    assert_eq!((ready.model.nodes.len(), ready.model.flows.len()), (count as usize, count as usize - 1), "{:?}", ready.notes.first());
    crate::tally::core::model_steps() - before
}

#[test]
fn the_work_on_a_page_grows_with_its_elements() {
    let (half, all) = (steps_of(2_500), steps_of(5_000));
    assert!(all <= 2 * half + 100, "{half} steps for half the page and {all} for all of it");
    assert!(all < 10 * 5_000, "{all} steps for 5,000 elements");
}
