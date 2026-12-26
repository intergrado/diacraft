//! Unit tests of Create from Selection on drawings that no command makes: an event whose handle is glued to a Task, and pages of very many connectors.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Connect, Document, RowKey, Shape, Value};
use diacraft_testkit::fixtures::blank_document;

use super::super::move_plan::plan_move;
use super::super::takes::move_takes;
use super::{MoveOut, MovedOut, move_out};
use crate::draw::attached::{Side, attach as attach_event, attached_to};
use crate::draw::container::swimlane::{Create, create};
use crate::draw::container::{Dir, EditWork, tie_members};
use crate::draw::page_index::{InUse, KeptPageIndex};
use crate::draw::{End, EndGlue, Problem, Which, add_connector, connector_info, drop_shape, page_mut, shape_frame, shape_mut};
use crate::stencil::find_master;

/// A shape with these cells, each a number.
fn shape(id: u32, cells: &[(&str, f64)]) -> Shape {
    let mut shape = Shape::new(id);
    for (name, value) in cells {
        shape.counted_sheet().set_cell(&CellAddr::direct(name), Cell::constant(Value::from_number(*value).unwrap())).unwrap();
    }
    shape
}

/// A box of 1 by 0.75 in with its pin at its middle.
fn process(id: u32, x: f64, y: f64) -> Shape {
    shape(id, &[("PinX", x), ("PinY", y), ("Width", 1.0), ("Height", 0.75), ("LocPinX", 0.5), ("LocPinY", 0.375)])
}

/// The row of an end glued to the whole of a shape.
fn glued(from: u32, which: Which, to: u32) -> Connect {
    Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(which.x_cell())),
        to_sheet: to,
        to_cell: Some(Arc::from("PinX")),
        to_part: Some(3),
        ..Connect::default()
    }
}

/// Two processes, 1 and 2, and `n` connectors in a chain, each with its end on the next and the first with its begin on the shape 1.
fn chain(n: u32) -> Document {
    let mut doc = blank_document();
    let page = page_mut(&mut doc, 1).unwrap();
    for (id, x) in [(1, 3.5), (2, 5.5)] {
        page.shapes.push(Arc::new(process(id, x, 6.0)));
    }
    for at in 0..n {
        let (id, x) = (at + 3, f64::from(at % 100) / 20.0);
        page.shapes.push(Arc::new(shape(id, &[("BeginX", x), ("BeginY", 1.0), ("EndX", x + 0.5), ("EndY", 2.0)])));
        if at == 0 {
            page.connects.push(glued(id, Which::Begin, 1));
        }
        if at + 1 < n {
            page.connects.push(glued(id, Which::End, id + 1));
        }
    }
    doc
}

/// Create from Selection on shapes of the first page.
fn moved(doc: &mut Document, ids: &[u32]) -> Result<MovedOut, Problem> {
    move_out(doc, &MoveOut { page: 1, ids, name: None, master: None, above: [0, 0], follow: true })
}

fn drop_at(doc: &mut Document, master: &str, x: f64, y: f64) -> u32 {
    drop_shape(doc, 1, find_master(master).unwrap(), x, y).unwrap().id
}

/// Glues the text handle of the event to a point of the activity: the `Connect` row, and the two cells of the handle when `follows` says so.
fn attach(doc: &mut Document, event: u32, activity: u32, follows: bool) {
    let page = page_mut(doc, 1).unwrap();
    page.connects.push(Connect {
        from_sheet: event,
        from_cell: Some(Arc::from("Controls.Row_1")),
        from_part: Some(100),
        to_sheet: activity,
        to_cell: Some(Arc::from("Connections.X1")),
        to_part: Some(100),
        ..Connect::default()
    });
    let at = u32::try_from(page.shapes.iter().position(|shape| shape.id == event).unwrap()).unwrap();
    for (cell, point) in [("X", "X1"), ("Y", "Y1")] {
        let formula = if follows { format!("Sheet.{activity}!Connections.{point}*1") } else { "Width*0.5".to_owned() };
        let addr = CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell);
        shape_mut(doc, 1, &[at]).unwrap().counted_sheet().set_cell(&addr, Cell::with_formula(&formula, None)).unwrap();
    }
}

#[test]
fn spp_r26_an_event_glued_to_a_task_goes_with_it_and_gives_the_tasks_place() {
    for follows in [true, false] {
        let mut doc = blank_document();
        let [task, next, last] = [2.0, 4.0, 8.0].map(|x| drop_at(&mut doc, "bpmn.task", x, 5.0));
        let event = drop_at(&mut doc, "bpmn.intermediate-event", 2.0, 4.6);
        let flow = add_connector(&mut doc, 1, &End::Shape { id: event, point: None }, &End::Shape { id: last, point: None }).unwrap().id;
        attach(&mut doc, event, task, follows);
        let done = moved(&mut doc, &[task, next]).unwrap();
        assert_eq!(done.moved.iter().any(|(from, _)| *from == event), follows, "a handle that does not follow the Task attaches nothing");
        let left = shape_frame(&doc, 1, done.id).unwrap();
        // With the event left behind no flow crosses, and the shape stands midway.
        assert_eq!(((left.pin_x - 3.0).abs() < 1.0e-6, (left.pin_x - 2.0).abs() < 1.0e-6), (!follows, follows), "at {}", left.pin_x);
        assert!((left.pin_y - 5.0).abs() < 1.0e-6, "at {}", left.pin_y);
        let begin = if follows { done.id } else { event };
        assert_eq!(connector_info(&doc, 1, flow).begin.map(EndGlue::shape), Some(begin));
    }
}

/// An event that a command attached is glued by its pin, to the task it goes with on the page made too.
#[test]
fn spp_r26_an_event_glued_by_its_pin_goes_with_its_task_and_stays_glued_to_it() {
    let mut doc = blank_document();
    let [task, next] = [2.0, 4.0].map(|x| drop_at(&mut doc, "bpmn.task", x, 5.0));
    let event = drop_at(&mut doc, "bpmn.intermediate-event", 2.0, 1.0);
    attach_event(&mut doc, 1, event, task, Side::Bottom, Some(0.3)).unwrap();
    let done = moved(&mut doc, &[task, next]).unwrap();
    let there = |id: u32| done.moved.iter().find(|(from, _)| *from == id).map(|(_, to)| *to);
    let at = attached_to(&doc, done.target, there(event).expect("the event goes along")).expect("attached on the page made");
    assert_eq!((Some(at.activity), at.side, at.is_by_pin), (there(task), Side::Bottom, true));
    assert!((at.along - 0.3).abs() < 1.0e-6, "{at:?}");
}

#[test]
fn spp_v28_the_connectors_of_a_page_are_looked_at_a_bounded_number_of_times() {
    const N: u32 = 10_000;
    let doc = chain(N);
    let taken = move_takes(&doc, 1, &[1, 2]).unwrap();
    crate::tally::draw::reset();
    let plan = plan_move(&doc, 1, &taken).unwrap();
    let looks = crate::tally::draw::moving_lines_looked_at();
    assert!(looks <= 3 * N as usize, "{looks} looks at {N} connectors");
    assert_eq!(plan.named, [1, 2], "the last has a free end, so all of them stay");
    let crossing: Vec<_> = plan.crossings.iter().map(|crossing| (crossing.line, crossing.which, crossing.on, crossing.counts)).collect();
    assert_eq!(crossing, [(3, Which::Begin, 1, false)], "the first is glued again, and joins no two shapes");
}

#[test]
fn spp_v28_a_chain_of_ten_thousand_connectors_moves_or_is_refused_in_words() {
    let mut doc = chain(10_000);
    match moved(&mut doc, &[1, 2]) {
        Ok(done) => {
            assert_eq!((done.moved.len(), done.reglued.clone()), (2, vec![(3, Which::Begin)]));
            assert_eq!(connector_info(&doc, 1, 3).begin, Some(EndGlue::Whole { shape: done.id }));
        }
        Err(problem) => assert!(!problem.message.is_empty()),
    }
}

#[test]
fn spp_r28_a_thousand_connectors_are_glued_again_in_one_pass() {
    const N: u32 = 1_000;
    let mut doc = blank_document();
    let page = page_mut(&mut doc, 1).unwrap();
    for (id, x) in [(1, 2.0), (2, 4.0), (3, 8.0)] {
        page.shapes.push(Arc::new(process(id, x, 6.0)));
    }
    for id in 4..4 + N {
        page.shapes.push(Arc::new(shape(id, &[("BeginX", 2.5), ("BeginY", 6.0), ("EndX", 7.5), ("EndY", 6.0)])));
        page.connects.push(glued(id, Which::Begin, 1));
        page.connects.push(glued(id, Which::End, 3));
    }
    crate::tally::draw::reset();
    let done = moved(&mut doc, &[1, 2]).unwrap();
    assert_eq!(done.reglued.len(), N as usize);
    let passes = crate::tally::draw::end_placing_passes();
    assert!(passes <= 2, "{passes} passes over the page for {N} ends");
    for id in [4, 3 + N] {
        let info = connector_info(&doc, 1, id);
        assert_eq!((info.begin, info.end), (Some(EndGlue::Whole { shape: done.id }), Some(EndGlue::Whole { shape: 3 })));
    }
}

#[test]
fn spp_r55_sixteen_flowcharts_of_512_parts_are_copied_within_the_budget_of_one_edit() {
    const LANES: usize = 256;
    // An edit of a session has the session's index of the page in use; with none, each question where a shape stands reads all 8,000.
    let pages = KeptPageIndex::default();
    let _pages_in_use = InUse::enter(&pages);
    let mut doc = blank_document();
    let mut steps = Vec::new();
    for n in 0..16 {
        let left = f64::from(n) * 120.0;
        let request = Create {
            dir: Dir::Down,
            lanes: LANES,
            phases: LANES,
            left,
            top: 110.0,
            length: 110.0,
            thickness: 0.4,
            lane_label: "Lane",
            phase_label: "Phase",
            lane_labels: &[],
            thicknesses: &[],
            margin: None,
            phase_band: None,
            above: 0,
        };
        let made = create(&mut doc, 1, request).unwrap();
        let step = drop_at(&mut doc, "process", left + 2.0, 109.8);
        tie_members(&mut doc, 1, &[(made.lanes[0], step)]).unwrap();
        steps.push(step);
    }
    let _budget = EditWork::enter();
    let done = moved(&mut doc, &steps).unwrap();
    assert_eq!(done.lanes.len(), 16);
    // The frame, the two lists, the lanes and the phases of each, and its step.
    assert_eq!(doc.page(done.target).unwrap().shapes.len(), 16 * (3 + 2 * LANES + 1));
}
