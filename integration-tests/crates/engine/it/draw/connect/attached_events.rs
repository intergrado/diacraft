//! An event attached to an activity of a BPMN page (`docs/commands/containers.md`): where it is put on each side of each activity, and that it stays there when the activity is moved,
//! given another size, turned and flipped. `copies.rs` holds copies and deletes, `commands.rs` the commands and what takes an event off, `files.rs` the files, and `pin_form.rs` the formulas of the pin.
//! Lengths are inches.

pub(crate) mod commands;
pub(crate) mod copies;
pub(crate) mod files;
pub(crate) mod pin_form;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::attached::{Side, attached_events, attached_to};
use diacraft_engine::draw::connection_points;
use serde_json::{Value as Json, json};

use crate::draw::container::container::members;
use crate::draw::container::lanes::swimlane::{codes, ids};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::{blank_session, check_session, run};

/// The formulas of the text handle of an event that is attached to nothing.
pub(crate) const FREE: [&str; 2] = ["Width*0.5", "Height*-0.302"];

/// The sides, and the point of a task that is nearest to a place 0.3 along each.
const SIDES: [(&str, Side, u32); 4] = [("left", Side::Left, 2), ("right", Side::Right, 8), ("top", Side::Top, 4), ("bottom", Side::Bottom, 12)];

/// A drawing with an event that is attached to an activity.
pub(crate) struct Held {
    pub(crate) s: Session,
    pub(crate) activity: u32,
    pub(crate) event: u32,
}

type P = (f64, f64);

impl Held {
    /// The activity `master` at (4, 5) and an intermediate event `along` inches along its side `edge`.
    pub(crate) fn new(master: &str, edge: &str, along: f64) -> Held {
        let mut s = blank_session();
        let activity = drop_shape(&mut s, master, 4.0, 5.0);
        let event = attached(&mut s, activity, edge, along);
        Held { s, activity, event }
    }

    pub(crate) fn run(&mut self, command: &str, params: Json) -> Json {
        run(&mut self.s, command, params)
    }

    /// Holds that the event is attached to the activity by its record and the formulas of its pin, `along` inches along `side`, that its middle is there, and that its name is under it.
    #[track_caller]
    pub(crate) fn is_at(&self, side: Side, along: f64, what: &str) {
        let d = doc(&self.s);
        let at = attached_to(d, 1, self.event).unwrap_or_else(|| panic!("{what}: the event is attached to nothing"));
        assert_eq!((at.activity, at.side), (self.activity, side), "{what}: {at:?}");
        assert!((at.along - along).abs() < 1e-6, "{what}: {at:?}, not {along} along");
        assert_eq!(records(d), [(self.event, self.activity, format!("Connections.X{}", at.point))], "{what}: one record");
        glued_at(d, 1, self.event, (self.activity, at.point), what);
        assert_eq!(handle(d, self.event), FREE, "{what}: the text handle");
        check_session(&self.s).unwrap_or_else(|e| panic!("{what}: {e}"));
    }

    /// Holds that the event is attached to nothing: no record, a pin of plain numbers, and the handle where it is on such an event.
    #[track_caller]
    pub(crate) fn is_free(&self, what: &str) {
        let d = doc(&self.s);
        assert_eq!(attached_to(d, 1, self.event), None, "{what}");
        assert!(records(d).is_empty(), "{what}: no record");
        assert_eq!(handle(d, self.event), FREE, "{what}: the handle");
        assert_eq!(pin(d, 1, self.event), [None, None], "{what}: the pin");
        check_session(&self.s).unwrap_or_else(|e| panic!("{what}: {e}"));
    }

    pub(crate) fn place(&self) -> P {
        middle(doc(&self.s), self.event)
    }
}

/// The list of lanes that the lane is in.
fn list_of(s: &Session, lane: u32) -> u32 {
    codes(doc(s), lane)[&5][0]
}

/// Drops an intermediate event and attaches it to `activity`.
pub(crate) fn attached(s: &mut Session, activity: u32, edge: &str, along: f64) -> u32 {
    let event = drop_shape(s, "bpmn.intermediate-event", 8.0, 1.0);
    run(s, "container.attach_edge", json!({"id": event, "container": activity, "edge": edge, "along": along}));
    event
}

/// The middle of a shape whose local pin is its middle.
pub(crate) fn middle(d: &Document, id: u32) -> P {
    (num(d, id, "PinX"), num(d, id, "PinY"))
}

/// The middle of a shape of page `page`, which a file may number otherwise than a new drawing does.
pub(crate) fn middle_on(d: &Document, page: u32, id: u32) -> P {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap());
    let number = |cell: &str| {
        let found = Resolver::new(d).resolve(&sheet, &CellAddr::direct(cell))?;
        found.value.cell?.value.as_ref()?.number()
    };
    (number("PinX").unwrap(), number("PinY").unwrap())
}

/// The left, bottom, right and top of a shape that is not turned.
pub(crate) fn sides_of(d: &Document, id: u32) -> [f64; 4] {
    let ((x, y), (w, h)) = (middle(d, id), (num(d, id, "Width"), num(d, id, "Height")));
    [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
}

/// The place `along` inches along the side `side` of a shape that is not turned.
pub(crate) fn on_side(d: &Document, id: u32, side: Side, along: f64) -> P {
    let [left, bottom, right, top] = sides_of(d, id);
    match side {
        Side::Left => (left, bottom + along),
        Side::Right => (right, bottom + along),
        Side::Top => (left + along, top),
        Side::Bottom => (left + along, bottom),
    }
}

/// The records of page 1 from the pins and the text handles of shapes: the event, the activity and the point.
pub(crate) fn records(d: &Document) -> Vec<(u32, u32, String)> {
    let rows = d.page(1).unwrap().connects.iter().filter(|row| matches!(row.from_cell.as_deref(), Some("PinX" | "Controls.Row_1")));
    rows.map(|row| (row.from_sheet, row.to_sheet, row.to_cell.as_deref().unwrap_or("").to_owned())).collect()
}

/// The formulas of `PinX` and `PinY` that a shape of page `page` holds itself, `None` for a plain number.
pub(crate) fn pin(d: &Document, page: u32, id: u32) -> [Option<String>; 2] {
    let sheet = &d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap().sheet;
    ["PinX", "PinY"].map(|cell| sheet.cell(cell).and_then(|cell| cell.formula.text().map(str::to_owned)))
}

/// Holds that both formulas of the pin of `event` name the connection point `point` of `activity`, each with its part of the point and a distance at its end, and that they say where the event is on the
/// page. → the two distances.
#[track_caller]
pub(crate) fn glued_at(d: &Document, page: u32, event: u32, (activity, point): (u32, u32), what: &str) -> P {
    let place = connection_points(d, page, activity).into_iter().find(|found| found.index + 1 == point).unwrap();
    let glue =
        format!("LOCTOPAR(PNT(Sheet.{activity}!Connections.X{point},Sheet.{activity}!Connections.Y{point}),Sheet.{activity}!EventXFMod,EventXFMod)");
    let [x, y] = pin(d, page, event);
    let distance = |formula: Option<String>, part: &str| {
        let formula = formula.unwrap_or_else(|| panic!("{what}: a plain number in the pin of {event}"));
        let end = formula.strip_prefix(&format!("{part}({glue})")).unwrap_or_else(|| panic!("{what}: {formula}"));
        // A plus and the number with its own sign: `+0.2DL`, `+-0.3DL`.
        let number = end.strip_prefix('+').and_then(|end| end.strip_suffix("DL")).filter(|number| !number.starts_with('+'));
        number.and_then(|number| number.parse::<f64>().ok()).unwrap_or_else(|| panic!("{what}: {formula}"))
    };
    let off = (distance(x, "PNTX"), distance(y, "PNTY"));
    assert_at((place.x + off.0, place.y + off.1), middle_on(d, page, event), what);
    off
}

/// The formulas of `X` and `Y` of the text handle of an event, its own or its master's.
pub(crate) fn handle(d: &Document, event: u32) -> [String; 2] {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), event).unwrap());
    let resolver = Resolver::new(d);
    ["X", "Y"].map(|cell| {
        let found = resolver.resolve(&sheet, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell));
        found.and_then(|found| found.formula.cell.and_then(|cell| cell.formula.text().map(str::to_owned))).unwrap_or_default()
    })
}

#[track_caller]
pub(crate) fn assert_at(got: P, want: P, what: &str) {
    assert!((got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6, "{what}: {got:?}, not {want:?}");
}

#[test]
fn an_event_is_attached_to_each_side_of_a_task_and_of_a_collapsed_sub_process() {
    for master in ["bpmn.task", "bpmn.sub-process", "bpmn.call-activity"] {
        for (edge, side, point) in SIDES {
            let held = Held::new(master, edge, 0.3);
            let what = format!("{master}, {edge}");
            held.is_at(side, 0.3, &what);
            let d = doc(&held.s);
            assert_at(held.place(), on_side(d, held.activity, side, 0.3), &what);
            assert_eq!(attached_events(d, 1, held.activity), [held.event], "{what}");
            if master == "bpmn.task" {
                assert_eq!(attached_to(d, 1, held.event).unwrap().point, point, "{what}: the nearest point");
            }
        }
    }
}

#[test]
fn an_event_on_an_edge_of_an_expanded_sub_process_is_its_member_under_both_codes() {
    for (code, (edge, side, _)) in (7..).zip(SIDES) {
        let mut held = Held::new("bpmn.expanded-sub-process", edge, 0.8);
        let d = doc(&held.s);
        assert_at(held.place(), on_side(d, held.activity, side, 0.8), edge);
        assert_eq!((attached_to(d, 1, held.event), records(d)), (None, vec![]), "{edge}: no record of the handle");
        let named = codes(d, held.event);
        assert_eq!(named.keys().copied().collect::<Vec<_>>(), [4, code], "{edge}: {named:?}");
        assert!(named.values().all(|to| *to == [held.activity]), "{edge}: {named:?}");
        assert_eq!(members(&mut held.s, held.activity), [held.event], "{edge}: one member");
        // It goes with the sub-process, once.
        let was = held.place();
        held.run("shape.move", json!({"ids": [held.activity], "dx": 0.5, "dy": 0.25}));
        assert_at(held.place(), (was.0 + 0.5, was.1 + 0.25), edge);
    }
}

#[test]
fn an_attached_event_goes_where_its_activity_is_moved() {
    for (edge, side, _) in SIDES {
        let mut held = Held::new("bpmn.task", edge, 0.3);
        let (was, before) = (held.place(), doc(&held.s).clone());
        held.run("shape.move", json!({"ids": [held.activity], "dx": 1.0, "dy": -0.5}));
        assert_at(held.place(), (was.0 + 1.0, was.1 - 0.5), edge);
        held.is_at(side, 0.3, edge);
        held.run("edit.undo", json!({}));
        assert_eq!(doc(&held.s), &before, "{edge}: one undo takes both back");
        held.run("edit.redo", json!({}));
        assert_at(held.place(), (was.0 + 1.0, was.1 - 0.5), edge);
        // Both selected: the event goes as far as its activity, and not twice.
        held.run("shape.move", json!({"ids": [held.activity, held.event], "dx": 0.5, "dy": 0.5}));
        assert_at(held.place(), (was.0 + 1.5, was.1), edge);
        held.is_at(side, 0.3, edge);
    }
}

#[test]
fn an_attached_event_keeps_its_side_and_its_distance_when_a_side_of_the_activity_is_dragged() {
    let drags =
        [[-0.5, 0.0, 0.0, 0.0], [0.0, -0.5, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0], [0.0, 0.0, 0.0, 0.5], [0.4, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, -0.4]];
    for (edge, side, _) in SIDES {
        for by in drags {
            let mut held = Held::new("bpmn.task", edge, 0.3);
            let [left, bottom, right, top] = sides_of(doc(&held.s), held.activity);
            let (x, y) = (left + by[0], bottom + by[1]);
            let size = (right + by[2] - x, top + by[3] - y);
            held.run("shape.resize", json!({"id": held.activity, "x": x, "y": y, "width": size.0, "height": size.1}));
            let what = format!("{edge}, dragged by {by:?}");
            assert_at(held.place(), on_side(doc(&held.s), held.activity, side, 0.3), &what);
            held.is_at(side, 0.3, &what);
        }
    }
}

#[test]
fn an_event_farther_along_than_its_side_is_long_stands_at_the_end_of_the_side() {
    let mut held = Held::new("bpmn.task", "left", 0.6);
    let [x, y, ..] = sides_of(doc(&held.s), held.activity);
    held.run("shape.resize", json!({"id": held.activity, "x": x, "y": y, "width": 1.0, "height": 0.4}));
    assert_at(held.place(), (x, y + 0.4), "the top end of the left side");
    held.is_at(Side::Left, 0.4, "a side that is too short");
}

#[test]
fn an_attached_event_turns_and_flips_with_its_activity() {
    for (edge, side, _) in SIDES {
        let mut held = Held::new("bpmn.task", edge, 0.3);
        let ((px, py), (x, y)) = (middle(doc(&held.s), held.activity), held.place());
        held.run("shape.rotate", json!({"ids": [held.activity], "by": 90}));
        assert_at(held.place(), (px - (y - py), py + (x - px)), &format!("{edge}, turned"));
        held.is_at(side, 0.3, &format!("{edge}, turned"));
        held.run("shape.rotate", json!({"ids": [held.activity], "by": -90}));
        assert_at(held.place(), (x, y), &format!("{edge}, turned back"));
        held.run("shape.flip", json!({"ids": [held.activity], "axis": "horizontal"}));
        let (qx, qy) = middle(doc(&held.s), held.activity);
        assert_at(held.place(), (qx - (x - px), qy + (y - py)), &format!("{edge}, flipped"));
        held.is_at(side, 0.3, &format!("{edge}, flipped"));
    }
}

#[test]
fn two_events_on_one_side_both_stay() {
    let mut held = Held::new("bpmn.task", "bottom", 0.2);
    let second = attached(&mut held.s, held.activity, "bottom", 0.7);
    held.run("shape.move", json!({"ids": [held.activity], "dx": 0.25, "dy": 0.75}));
    let d = doc(&held.s);
    assert_at(held.place(), on_side(d, held.activity, Side::Bottom, 0.2), "the first");
    assert_at(middle(d, second), on_side(d, held.activity, Side::Bottom, 0.7), "the second");
    assert_eq!(attached_events(d, 1, held.activity), [held.event, second]);
    assert_eq!(records(d).len(), 2);
}

#[test]
fn an_event_on_an_activity_in_a_lane_goes_with_the_lane_and_stays_attached() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2}));
    let (frame, lanes) = (ids(&json!([made["frame"]]))[0], ids(&made["lanes"]));
    let list = list_of(&s, lanes[1]);
    let activity = drop_shape(&mut s, "bpmn.task", 4.0, 5.8);
    run(&mut s, "container.add_member", json!({"ids": [activity], "container": lanes[1]}));
    let event = attached(&mut s, activity, "bottom", 0.3);
    let mut held = Held { s, activity, event };
    // A flowchart with no phase gives two ties.
    assert_eq!(codes(doc(&held.s), event).get(&4), Some(&vec![lanes[1], list]), "the event is in the lane of its activity");
    let was = held.place();
    held.run("shape.move", json!({"ids": [frame], "dx": 0.5, "dy": 0.25}));
    assert_at(held.place(), (was.0 + 0.5, was.1 + 0.25), "with the pool, and not twice");
    held.is_at(Side::Bottom, 0.3, "with the pool");
    held.run("swimlane.move", json!({"lane": lanes[1], "to": 0}));
    assert_at(held.place(), on_side(doc(&held.s), activity, Side::Bottom, 0.3), "with its lane");
    held.is_at(Side::Bottom, 0.3, "with its lane");
}

#[test]
fn an_activity_moved_into_a_lane_takes_its_event_into_the_lane() {
    let mut held = Held::new("bpmn.task", "right", 0.3);
    let made = held.run("swimlane.create", json!({"x": 1.0, "y": 3.5, "length": 6.0, "thickness": 1.5, "lanes": 2}));
    let lane = ids(&made["lanes"])[0];
    let [_, bottom, _, top] = sides_of(doc(&held.s), lane);
    let by = f64::midpoint(bottom, top) - middle(doc(&held.s), held.activity).1;
    held.run("shape.move", json!({"ids": [held.activity], "dx": 0.0, "dy": by}));
    held.is_at(Side::Right, 0.3, "in the lane");
    for id in [held.activity, held.event] {
        assert_eq!(codes(doc(&held.s), id).get(&4), Some(&vec![lane, list_of(&held.s, lane)]), "shape {id} is in the lane");
    }
}

#[test]
fn a_flow_from_an_attached_event_is_routed_again_when_the_activity_is_moved() {
    let mut held = Held::new("bpmn.task", "bottom", 0.5);
    let other = drop_shape(&mut held.s, "bpmn.task", 7.0, 2.0);
    let flow = id_of(&held.run("connector.add", json!({"from": {"id": held.event}, "to": {"id": other}})));
    let starts_at_the_event = |held: &Held, what: &str| {
        let (start, at) = (route(doc(&held.s), flow)[0], held.place());
        assert!((start.0 - at.0).hypot(start.1 - at.1) < 0.2, "{what}: the flow starts at {start:?} and the event is at {at:?}");
    };
    starts_at_the_event(&held, "drawn");
    held.run("shape.move", json!({"ids": [held.activity], "dx": -1.5, "dy": 1.0}));
    starts_at_the_event(&held, "the activity moved");
    held.is_at(Side::Bottom, 0.5, "the event went with its activity");
}

#[test]
fn an_attached_event_that_is_given_another_size_keeps_its_middle() {
    let mut held = Held::new("bpmn.task", "right", 0.3);
    let was = held.place();
    let [left, bottom, ..] = sides_of(doc(&held.s), held.event);
    held.run("shape.resize", json!({"id": held.event, "x": left, "y": bottom, "width": 0.5, "height": 0.5}));
    assert_at(held.place(), was, "the middle");
    held.is_at(Side::Right, 0.3, "another size");
}
