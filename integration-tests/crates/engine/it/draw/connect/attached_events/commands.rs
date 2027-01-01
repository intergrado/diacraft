//! The commands that attach an event and take it off (`container.attach_edge`, `shape.drop`, `bpmn.detach_event`), and the moves by hand that do.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::attached::{Side, attached_to};
use serde_json::{Value as Json, json};

use super::files::glue_the_handle;
use super::{FREE, Held, SIDES, assert_at, attached, glued_at, middle, on_side, records, sides_of};
use crate::draw::container::container::members;
use crate::draw::container::lanes::swimlane::{codes, ids};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

fn next_undo(s: &Session) -> &str {
    s.history().unwrap().next_undo_label().unwrap()
}

/// The words `command` is refused with; it changes nothing.
#[track_caller]
fn refused(s: &mut Session, command: &str, params: &Json) -> String {
    let before = snapshot(s);
    let words = s.execute(command, params).expect_err("the command is refused").to_string();
    let now = snapshot(s);
    assert_eq!((now.document, now.undo_steps, now.revision), (before.document, before.undo_steps, before.revision), "{command} {params}: {words}");
    words
}

#[test]
fn an_event_moved_off_the_outline_is_attached_to_nothing() {
    let mut held = Held::new("bpmn.task", "bottom", 0.3);
    let was = held.place();
    held.run("shape.move", json!({"ids": [held.event], "dx": 0.0, "dy": -1.0}));
    assert_at(held.place(), (was.0, was.1 - 1.0), "it goes where it is put");
    held.is_free("moved away");
    // It stays where it is when the activity is moved.
    held.run("shape.move", json!({"ids": [held.activity], "dx": 1.0, "dy": 1.0}));
    assert_at(held.place(), (was.0, was.1 - 1.0), "it follows no more");
    held.run("edit.undo", json!({}));
    held.run("edit.undo", json!({}));
    held.is_at(Side::Bottom, 0.3, "one undo attaches it again");
}

#[test]
fn an_event_moved_along_the_outline_stays_attached_on_the_side_it_is_moved_to() {
    let mut held = Held::new("bpmn.task", "bottom", 0.3);
    held.run("shape.move", json!({"ids": [held.event], "dx": 0.4, "dy": 0.0}));
    held.is_at(Side::Bottom, 0.7, "along the same side");
    let (at, to) = (held.place(), on_side(doc(&held.s), held.activity, Side::Right, 0.5));
    held.run("shape.move", json!({"ids": [held.event], "dx": to.0 - at.0, "dy": to.1 - at.1}));
    held.is_at(Side::Right, 0.5, "to another side");
    held.run("shape.move", json!({"ids": [held.activity], "dx": 0.5, "dy": 0.5}));
    held.is_at(Side::Right, 0.5, "it follows on its new side");
}

#[test]
fn an_event_put_a_little_off_the_line_stays_attached() {
    let mut held = Held::new("bpmn.task", "right", 0.3);
    held.run("shape.move", json!({"ids": [held.event], "dx": 0.05, "dy": 0.0}));
    held.is_at(Side::Right, 0.3, "nearer than an end of a connector is glued");
    held.run("shape.move", json!({"ids": [held.event], "dx": 0.1, "dy": 0.0}));
    held.is_free("farther than that");
}

#[test]
fn an_event_moved_along_the_edge_of_an_expanded_sub_process_stays_on_the_edge() {
    let mut held = Held::new("bpmn.expanded-sub-process", "bottom", 0.8);
    let codes_of =
        |held: &Held| -> Vec<u32> { codes(doc(&held.s), held.event).into_iter().filter(|(_, to)| !to.is_empty()).map(|(code, _)| code).collect() };
    held.run("shape.move", json!({"ids": [held.event], "dx": 1.0, "dy": 0.0}));
    assert_eq!(codes_of(&held), [4, 10], "along the bottom");
    let (at, to) = (held.place(), on_side(doc(&held.s), held.activity, Side::Left, 1.0));
    held.run("shape.move", json!({"ids": [held.event], "dx": to.0 - at.0, "dy": to.1 - at.1}));
    assert_eq!(codes_of(&held), [4, 7], "to the left side");
    held.run("shape.move", json!({"ids": [held.event], "dx": -2.0, "dy": 0.0}));
    assert!(codes_of(&held).is_empty(), "away from it");
}

#[test]
fn attach_edge_puts_an_event_at_the_nearest_place_of_the_side_without_along_and_holds_along_to_the_side() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    let event = drop_shape(&mut s, "bpmn.intermediate-event", 4.2, 3.0);
    let told = run(&mut s, "container.attach_edge", json!({"id": event, "container": task, "edge": "bottom"}));
    assert_eq!(next_undo(&s), "Attach Event");
    assert_eq!(told["moved"], json!([event]), "{told}");
    assert_eq!((&told["attached_to"]["activity"], &told["attached_to"]["edge"]), (&json!(task), &json!("bottom")), "{told}");
    assert!((told["attached_to"]["along"].as_f64().unwrap() - 0.7).abs() < 1e-6, "{told}");
    assert_eq!(told["attached_to"]["point"], json!(attached_to(doc(&s), 1, event).unwrap().point), "{told}");
    assert_at(middle(doc(&s), event), (4.2, 4.625), "straight up to the side");
    run(&mut s, "container.attach_edge", json!({"id": event, "container": task, "edge": "top", "along": 9.0}));
    assert_at(middle(doc(&s), event), on_side(doc(&s), task, Side::Top, 1.0), "the right end of the top");
    // To another activity: one record, and the first has none.
    let other = drop_shape(&mut s, "bpmn.sub-process", 7.0, 5.0);
    run(&mut s, "container.attach_edge", json!({"id": event, "container": other, "edge": "left", "along": 0.375}));
    let left = records(doc(&s));
    assert_eq!((left.len(), left[0].0, left[0].1), (1, event, other), "{left:?}");
    // And to an expanded sub-process, whose member it becomes.
    let expanded = drop_shape(&mut s, "bpmn.expanded-sub-process", 4.0, 13.0);
    run(&mut s, "container.attach_edge", json!({"id": event, "container": expanded, "edge": "left", "along": 0.5}));
    assert!(records(doc(&s)).is_empty());
    assert_eq!(codes(doc(&s), event).get(&7), Some(&vec![expanded]));
}

#[test]
fn only_an_event_is_attached_to_a_task_and_only_to_an_activity() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    let (plain, gateway) = (drop_shape(&mut s, "rectangle", 7.0, 5.0), drop_shape(&mut s, "bpmn.gateway", 7.0, 8.0));
    let event = drop_shape(&mut s, "bpmn.start-event", 1.0, 1.0);
    for (id, container) in [(plain, task), (task, gateway), (event, gateway), (event, plain)] {
        let words = refused(&mut s, "container.attach_edge", &json!({"id": id, "container": container, "edge": "left"}));
        assert!(words.contains(&format!("shape {container} is not a container")), "{words}");
    }
    let words = refused(&mut s, "container.attach_edge", &json!({"id": event, "container": task, "edge": "middle"}));
    assert!(words.contains("left, right, top or bottom"), "{words}");
    for lock in ["LockMoveX", "LockMoveY"] {
        run(&mut s, "sheet.set_cell", json!({"id": event, "cell": lock, "formula": "1"}));
        let words = refused(&mut s, "container.attach_edge", &json!({"id": event, "container": task, "edge": "left", "along": 0.3}));
        assert!(words.contains("LockMove") && words.contains("not attached"), "{words}");
    }
}

#[test]
fn detach_event_takes_an_event_off_and_leaves_it_where_it_is() {
    let mut held = Held::new("bpmn.task", "bottom", 0.3);
    let was = held.place();
    let told = held.run("bpmn.detach_event", json!({"id": held.event}));
    assert_eq!(told, json!({"id": held.event, "page": 1, "detached": true}));
    assert_eq!(next_undo(&held.s), "Detach Event");
    held.is_free("detached");
    assert_eq!(held.place(), was);
    let steps = snapshot(&held.s).undo_steps;
    let told = held.run("bpmn.detach_event", json!({"id": held.event}));
    assert_eq!((&told["detached"], snapshot(&held.s).undo_steps), (&json!(false), steps), "nothing to do is no step");
    held.run("edit.undo", json!({}));
    held.is_at(Side::Bottom, 0.3, "one undo");
    let words = refused(&mut held.s, "bpmn.detach_event", &json!({"id": held.activity}));
    assert!(words.contains("no BPMN event"), "{words}");
}

#[test]
fn detach_event_takes_an_event_off_the_edge_of_an_expanded_sub_process() {
    for (edge, ..) in SIDES {
        let mut held = Held::new("bpmn.expanded-sub-process", edge, 0.8);
        let was = held.place();
        assert_eq!(held.run("bpmn.detach_event", json!({"id": held.event}))["detached"], json!(true), "{edge}");
        assert_eq!(held.place(), was, "{edge}");
        assert!(codes(doc(&held.s), held.event).values().all(Vec::is_empty), "{edge}: it names no container");
        assert!(!members(&mut held.s, held.activity).contains(&held.event), "{edge}: and none names it");
        held.run("shape.move", json!({"ids": [held.activity], "dx": 1.0, "dy": 0.0}));
        assert_eq!(held.place(), was, "{edge}: it follows no more");
    }
}

/// An event taken off a sub-process of a lane stands in the lane, as an event let go there does.
#[test]
fn detach_event_leaves_an_event_in_the_lane_round_the_sub_process() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 11.0, "length": 12.0, "thickness": 8.0, "lanes": 1}));
    let lane = ids(&made["lanes"])[0];
    let process = drop_shape(&mut s, "bpmn.expanded-sub-process", 7.0, 7.0);
    let of_process = codes(doc(&s), process)[&4].clone();
    assert_eq!(of_process[0], lane, "the fixture: a sub-process in the lane");
    let event = attached(&mut s, process, "right", 0.8);
    assert_eq!(codes(doc(&s), event)[&4], [process], "the fixture: the event names the sub-process alone");
    let mut held = Held { s, activity: process, event };
    let was = held.place();
    held.run("bpmn.detach_event", json!({ "id": event }));
    assert_eq!((held.place(), codes(doc(&held.s), event)[&4].clone()), (was, of_process), "the lane and the list of lanes");
    assert!(members(&mut held.s, lane).contains(&event) && !members(&mut held.s, process).contains(&event));
    check_session(&held.s).unwrap();
}

#[test]
fn a_drop_attaches_its_event_when_it_is_asked_to_and_not_else() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    let [_, bottom, ..] = sides_of(doc(&s), task);
    let free = drop_shape(&mut s, "bpmn.intermediate-event", 4.0, bottom);
    assert_eq!((attached_to(doc(&s), 1, free), records(doc(&s)).len()), (None, 0), "a drop on the outline attaches nothing");
    let before = snapshot(&s);
    let attach = json!({"to": task, "edge": "bottom", "along": 0.25});
    let told = run(&mut s, "shape.drop", json!({"master": "bpmn.intermediate-event", "page": 1, "x": 8.0, "y": 1.0, "attach": attach}));
    let event = id_of(&told);
    assert_eq!(told["attached_to"], json!({"activity": task, "edge": "bottom", "along": 0.25, "point": 12}), "{told}");
    assert_at(middle(doc(&s), event), on_side(doc(&s), task, Side::Bottom, 0.25), "where it is attached");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    // A drop that cannot attach drops nothing.
    for attach in [json!({"to": task}), json!({"to": 999, "edge": "left"}), json!({"to": task, "edge": "left", "by": 1}), json!(true)] {
        refused(&mut s, "shape.drop", &json!({"master": "bpmn.intermediate-event", "page": 1, "x": 8.0, "y": 1.0, "attach": attach}));
    }
}

/// The pin is what is glued, and the text handle is the event's own: it moves the name. A move off the outline, Detach from Activity and a number typed for the pin let go.
#[test]
fn an_event_whose_handle_is_put_elsewhere_stays_attached_by_its_pin_and_keeps_the_handle_there() {
    /// A command and its parameters for an event.
    type WayOff = (&'static str, fn(u32) -> Json);
    let ways_off: [WayOff; 3] = [
        ("shape.move", |event| json!({"ids": [event], "dx": 0.0, "dy": -1.0})),
        ("bpmn.detach_event", |event| json!({"id": event})),
        ("sheet.set_cell", |event| json!({"id": event, "cell": "PinX", "formula": "9 in"})),
    ];
    for (command, params) in ways_off {
        let mut held = Held::new("bpmn.task", "bottom", 0.3);
        let was = held.place();
        held.run("sheet.set_cell", json!({"id": held.event, "cell": "Controls.Row_1.X", "formula": "Width*2"}));
        held.run("shape.move", json!({"ids": [held.activity], "dx": 0.5, "dy": 0.25}));
        assert_at(held.place(), (was.0 + 0.5, was.1 + 0.25), "it goes with its activity");
        let d = doc(&held.s);
        let at = attached_to(d, 1, held.event).expect("attached still");
        assert_eq!((at.activity, at.is_by_pin, records(d).len()), (held.activity, true, 1));
        glued_at(d, 1, held.event, (held.activity, at.point), "the handle put elsewhere");
        assert_eq!(super::handle(d, held.event), ["Width*2", FREE[1]]);
        held.run(command, params(held.event));
        let d = doc(&held.s);
        assert_eq!((attached_to(d, 1, held.event), records(d).len()), (None, 0), "{command}: the glue goes");
        assert_eq!(super::handle(d, held.event), ["Width*2", FREE[1]], "{command}: the handle stays where it was put");
    }
}

/// An event of a file that is glued by its text handle lets go when the handle is put elsewhere.
#[test]
fn an_event_glued_by_its_handle_is_attached_to_nothing_once_the_handle_is_put_elsewhere() {
    let mut held = Held::new("bpmn.task", "bottom", 0.3);
    let (was, event, activity) = (held.place(), held.event, held.activity);
    let by_hand = |d: &mut Document| {
        glue_the_handle(d, event, activity, ["LOC(#)", "LOC(#)"]);
        Ok(())
    };
    held.s.edit("test edit", by_hand).unwrap();
    assert_eq!(attached_to(doc(&held.s), 1, event).map(|at| at.is_by_pin), Some(false), "the fixture");
    held.run("sheet.set_cell", json!({"id": event, "cell": "Controls.Row_1.X", "formula": "Width*2"}));
    let d = doc(&held.s);
    assert_eq!((attached_to(d, 1, event), records(d).len()), (None, 0), "the record goes");
    assert_eq!(super::handle(d, event)[0], "Width*2");
    assert_eq!(held.place(), was);
}

#[test]
fn an_event_that_is_locked_against_moving_stays_attached_where_it_is() {
    let mut s = blank_session();
    let activity = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    let event = attached(&mut s, activity, "bottom", 0.3);
    let mut held = Held { s, activity, event };
    held.run("sheet.set_cell", json!({"id": held.event, "cell": "LockMoveX", "formula": "1"}));
    let was = held.place();
    held.run("shape.move", json!({"ids": [held.activity], "dx": 0.25, "dy": -0.5}));
    assert_at(held.place(), (was.0, was.1 - 0.5), "the lock holds it left and right");
    held.is_at(Side::Bottom, 0.05, "nearer the left end of the side");
}
