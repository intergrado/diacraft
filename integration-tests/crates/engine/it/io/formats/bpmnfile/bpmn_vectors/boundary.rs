//! A boundary event of a BPMN file comes in attached to its activity: on a task, a collapsed and an expanded sub-process, with a diagram and without one.

use diacraft_engine::draw::attached::{Side, attached_to};
use serde_json::json;

use super::{Opened, defs, diagram, open, process, shape, shape_with};
use crate::draw::connect::attached_events::records;
use crate::draw::container::container::members;
use crate::run;

/// A task, a collapsed sub-process and an expanded one, each with events on it: two on the task.
const BODY: &str = r#"<bpmn:task id="t"/><bpmn:subProcess id="c"/><bpmn:subProcess id="x"><bpmn:task id="inner"/></bpmn:subProcess>
    <bpmn:boundaryEvent id="low" attachedToRef="t"><bpmn:timerEventDefinition/></bpmn:boundaryEvent>
    <bpmn:boundaryEvent id="high" attachedToRef="t" cancelActivity="false"><bpmn:messageEventDefinition/></bpmn:boundaryEvent>
    <bpmn:boundaryEvent id="side" attachedToRef="c"><bpmn:errorEventDefinition/></bpmn:boundaryEvent>
    <bpmn:boundaryEvent id="wide" attachedToRef="x"><bpmn:escalationEventDefinition/></bpmn:boundaryEvent>"#;

/// `BODY` with its places: `low` on the lower edge of the task, `high` on its upper, `side` on the right of the collapsed sub-process, `wide` on the lower edge of the expanded one.
fn placed() -> Opened {
    let shapes = [
        shape("t", [100.0, 100.0, 100.0, 80.0]),
        shape("low", [132.0, 162.0, 36.0, 36.0]),
        shape("high", [110.0, 82.0, 36.0, 36.0]),
        shape_with("c", [300.0, 100.0, 100.0, 80.0], r#"isExpanded="false""#),
        shape("side", [382.0, 122.0, 36.0, 36.0]),
        shape_with("x", [500.0, 100.0, 300.0, 200.0], r#"isExpanded="true""#),
        shape("inner", [560.0, 160.0, 100.0, 80.0]),
        shape("wide", [600.0, 282.0, 36.0, 36.0]),
    ];
    open(&defs(&format!(r#"<bpmn:process id="p">{BODY}</bpmn:process>{}"#, diagram(&shapes.concat()))))
}

fn move_by(o: &mut Opened, of: &str, dx: f64, dy: f64) {
    let id = o.of(of);
    run(&mut o.s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
}

/// The shape of `event` is attached to that of `activity` on `side`.
#[track_caller]
fn attached_on(o: &Opened, event: &str, activity: &str, side: Side) {
    let at = attached_to(o.doc(), 1, o.of(event)).unwrap_or_else(|| panic!("{event} is attached to nothing"));
    assert_eq!((at.activity, at.side), (o.of(activity), side), "{event}");
}

/// The event `of` follows its activity by (`dx`, `dy`).
#[track_caller]
fn follows(o: &mut Opened, event: &str, activity: &str, (dx, dy): (f64, f64)) {
    let was = o.nums(event, ["PinX", "PinY"]);
    move_by(o, activity, dx, dy);
    let is = o.nums(event, ["PinX", "PinY"]);
    assert!((is[0] - was[0] - dx).abs() < 1.0e-6 && (is[1] - was[1] - dy).abs() < 1.0e-6, "{event}: {was:?} to {is:?}");
}

#[test]
fn a_boundary_event_of_a_file_with_a_diagram_is_attached_and_goes_with_its_activity() {
    let mut o = placed();
    assert_eq!(o.noted("bpmn_boundary_unattached").0, 0, "{}", o.result["imported"]);
    attached_on(&o, "low", "t", Side::Bottom);
    attached_on(&o, "high", "t", Side::Top);
    attached_on(&o, "side", "c", Side::Right);
    assert_eq!(records(o.doc()).len(), 3, "a record for each event on a task or a collapsed sub-process");
    let (wide, x) = (o.of("wide"), o.of("x"));
    assert!(members(&mut o.s, x).contains(&wide), "a member of the expanded sub-process");
    follows(&mut o, "low", "t", (1.0, 0.5));
    follows(&mut o, "high", "t", (-0.5, 0.25));
    follows(&mut o, "side", "c", (0.25, -0.5));
    follows(&mut o, "wide", "x", (0.5, 0.5));
}

#[test]
fn an_event_off_the_outline_of_its_activity_is_attached_and_stays_where_the_file_puts_it() {
    // Its middle is a quarter of an inch under the lower edge of the task.
    let shapes = [shape("t", [100.0, 100.0, 100.0, 80.0]), shape("late", [132.0, 186.0, 36.0, 36.0])].concat();
    let body = r#"<bpmn:task id="t"/><bpmn:boundaryEvent id="late" attachedToRef="t"><bpmn:timerEventDefinition/></bpmn:boundaryEvent>"#;
    let mut o = open(&defs(&format!(r#"<bpmn:process id="p">{body}</bpmn:process>{}"#, diagram(&shapes))));
    attached_on(&o, "late", "t", Side::Bottom);
    let ([_, y], [_, ty, high]) = (o.nums("late", ["PinX", "PinY"]), o.nums("t", ["PinX", "PinY", "Height"]));
    assert!((y - (ty - high / 2.0 - 0.25)).abs() < 1.0e-6, "the file's picture is kept: {y}");
    follows(&mut o, "late", "t", (1.0, 1.0));
}

#[test]
fn a_boundary_event_of_a_file_with_no_diagram_is_attached() {
    let mut o = open(&process(BODY));
    assert_eq!(o.noted("bpmn_boundary_unattached").0, 0, "{}", o.result["imported"]);
    // A sub-process that holds steps is drawn closed where the file has no diagram, so `x` takes its event by a record too.
    for (event, activity) in [("low", "t"), ("high", "t"), ("side", "c"), ("wide", "x")] {
        attached_on(&o, event, activity, Side::Bottom);
    }
    follows(&mut o, "low", "t", (1.0, 0.5));
    follows(&mut o, "wide", "x", (0.5, 0.5));
}

#[test]
fn a_reference_that_names_nothing_leaves_the_event_drawn_counted_and_loose() {
    let body = r#"<bpmn:task id="t"/><bpmn:boundaryEvent id="lost" attachedToRef="none"><bpmn:timerEventDefinition/></bpmn:boundaryEvent>"#;
    let shapes = [shape("t", [100.0, 100.0, 100.0, 80.0]), shape("lost", [132.0, 162.0, 36.0, 36.0])].concat();
    let o = open(&defs(&format!(r#"<bpmn:process id="p">{body}</bpmn:process>{}"#, diagram(&shapes))));
    o.assert_noted("bpmn_boundary_unattached", 1, &["lost"]);
    o.assert_noted("bpmn_reference_unresolved", 1, &["lost: attachedToRef"]);
    assert_eq!(attached_to(o.doc(), 1, o.of("lost")), None);
    assert!(records(o.doc()).is_empty());
}
