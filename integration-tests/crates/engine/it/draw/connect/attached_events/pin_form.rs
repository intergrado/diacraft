//! The formulas of the pin of an attached event: which point of the activity they name, how far from it they put the event, and that they are true after each edit. The distance is
//! told in the directions of the page, so a turn and a flip of the activity write it anew.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::attached::{Side, attached_to};
use serde_json::json;

use super::{FREE, Held, P, SIDES, assert_at, attached, glued_at, handle, middle, on_side, pin, records};
use crate::draw::alt_text::alt_text_files::{first_page, ids, reopened};
use crate::draw::container::lanes::swimlane;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

impl Held {
    /// Holds that the event, on the page's own list, is glued to its activity by its pin. → the point and the two distances from it.
    #[track_caller]
    fn glue(&self, what: &str) -> (u32, P) {
        let d = doc(&self.s);
        let at = attached_to(d, 1, self.event).unwrap_or_else(|| panic!("{what}: the event is attached to nothing"));
        assert_eq!((at.activity, at.is_by_pin), (self.activity, true), "{what}");
        assert_eq!(handle(d, self.event), FREE, "{what}: the text handle");
        (at.point, glued_at(d, 1, self.event, (self.activity, at.point), what))
    }
}

/// A task at (4, 5) on the page of `s`, with an event 0.3 along its bottom side: 0.05 to the right of the point 12.
fn on_the_bottom(mut s: Session) -> Held {
    let activity = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    let event = attached(&mut s, activity, "bottom", 0.3);
    Held { s, activity, event }
}

#[test]
fn an_event_is_glued_to_the_nearest_point_with_its_distance_from_it() {
    // The place along the side of a task 1 by 0.75, the point and the distance from it.
    let places: [(&str, f64, u32, P); 9] = [
        ("bottom", 0.25, 12, (0.0, 0.0)),
        ("bottom", 0.3, 12, (0.05, 0.0)),
        ("bottom", 0.1, 12, (-0.15, 0.0)),
        ("top", 0.7, 6, (-0.05, 0.0)),
        ("top", 0.6, 5, (0.1, 0.0)),
        ("left", 0.3, 2, (0.0, -0.075)),
        ("left", 0.1, 1, (0.0, -0.0875)),
        ("right", 0.6, 7, (0.0, 0.0375)),
        // The corner is nearer to a point of the other side.
        ("bottom", 1.0, 9, (0.0, -0.1875)),
    ];
    for (edge, along, point, off) in places {
        let held = Held::new("bpmn.task", edge, along);
        let what = format!("{along} along the {edge}");
        let (at, by) = held.glue(&what);
        assert_eq!(at, point, "{what}");
        assert_at(by, off, &what);
        assert_eq!(records(doc(&held.s)), [(held.event, held.activity, format!("Connections.X{point}"))], "{what}: its record");
    }
}

/// The formulas of the pin of `event`, with `#` for the `ID` of `activity`.
fn letters(d: &Document, page: u32, event: u32, activity: u32) -> [String; 2] {
    pin(d, page, event).map(|formula| formula.expect("a formula").replace(&format!("Sheet.{activity}!"), "Sheet.#!"))
}

/// The reference application counts `+-0.15DL` as glue, and neither `-0.15DL` nor `+(-0.15DL)`: no copy and no file may write it another way.
#[test]
fn a_distance_to_the_left_keeps_its_letters_in_copies_and_files() {
    let mut held = Held::new("bpmn.task", "bottom", 0.1);
    let glue = "(LOCTOPAR(PNT(Sheet.#!Connections.X12,Sheet.#!Connections.Y12),Sheet.#!EventXFMod,EventXFMod))";
    let wanted = [format!("PNTX{glue}+-0.15DL"), format!("PNTY{glue}+0DL")];
    assert_eq!(letters(doc(&held.s), 1, held.event, held.activity), wanted);
    for file in ["left.vsdx", "left.diacraft", "left.odg"] {
        let dir = Dir::new();
        let path = dir.path(file);
        held.run("file.save_as", json!({ "path": path }));
        let mut again = reopened(&path);
        let (page, shapes) = (first_page(&again), ids(&again));
        assert_eq!(letters(doc(&again), page, shapes[1], shapes[0]), wanted, "{file}: opened again");
        // A save into the open file writes what an edit changed and keeps the rest.
        run(&mut again, "shape.move", json!({"ids": [shapes[0]], "dx": 0.5, "dy": 0.0, "page": page}));
        run(&mut again, "file.save", json!({}));
        assert_eq!(letters(doc(&reopened(&path)), page, shapes[1], shapes[0]), wanted, "{file}: saved again");
    }
    held.run("shape.duplicate", json!({"ids": [held.activity]}));
    let d = doc(&held.s);
    let copies: Vec<u32> = d.page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| ![held.activity, held.event].contains(id)).collect();
    let [activity, event] = copies[..] else { panic!("the copy made {copies:?}") };
    assert_eq!(letters(d, 1, event, activity), wanted, "a copy");
}

#[test]
fn an_event_on_a_side_keeps_its_place_when_its_activity_is_turned_or_flipped() {
    let edits = [
        ("shape.rotate", json!({"by": 30})),
        ("shape.rotate", json!({"by": 90})),
        ("shape.flip", json!({"axis": "horizontal"})),
        ("shape.flip", json!({"axis": "vertical"})),
        ("shape.rotate", json!({"by": -75})),
    ];
    for (edge, side, _) in SIDES {
        let mut held = Held::new("bpmn.task", edge, 0.4);
        for (command, params) in &edits {
            let mut params = params.clone();
            params["ids"] = json!([held.activity]);
            held.run(command, params.clone());
            let what = format!("{edge}, {command} {params}");
            held.glue(&what);
            let at = attached_to(doc(&held.s), 1, held.event).unwrap();
            assert_eq!(at.side, side, "{what}");
            assert!((at.along - 0.4).abs() < 1e-6, "{what}: {at:?}");
        }
    }
}

#[test]
fn a_turned_and_a_flipped_event_keeps_its_glue() {
    let mut held = on_the_bottom(blank_session());
    let (was, glue) = (held.place(), pin(doc(&held.s), 1, held.event));
    for (command, params) in [
        ("shape.rotate", json!({"ids": [held.event], "by": 30})),
        ("shape.flip", json!({"ids": [held.event], "axis": "horizontal"})),
        ("shape.flip", json!({"ids": [held.event], "axis": "vertical"})),
    ] {
        held.run(command, params);
        held.is_at(Side::Bottom, 0.3, command);
        assert_eq!((held.place(), pin(doc(&held.s), 1, held.event)), (was, glue.clone()), "{command}");
    }
}

/// The formulas take the event along with the point, and a wider task takes the point away from the event's place: the distance from the left end of the side is a length.
#[test]
fn a_move_leaves_the_formulas_and_a_new_size_writes_them_anew() {
    let mut held = on_the_bottom(blank_session());
    let glue = pin(doc(&held.s), 1, held.event);
    held.run("shape.move", json!({"ids": [held.activity], "dx": 1.0, "dy": -0.5}));
    assert_eq!(pin(doc(&held.s), 1, held.event), glue, "moved");
    held.is_at(Side::Bottom, 0.3, "moved");
    held.run("shape.resize", json!({"id": held.activity, "x": 4.5, "y": 4.125, "width": 2.0, "height": 0.75}));
    held.is_at(Side::Bottom, 0.3, "twice as wide");
    held.run("shape.resize", json!({"id": held.activity, "x": 4.5, "y": 4.125, "width": 0.9, "height": 0.75}));
    let (point, off) = held.glue("narrower");
    assert_eq!(point, 12, "narrower");
    assert_at(off, (0.075, 0.0), "narrower");
    held.is_at(Side::Bottom, 0.3, "narrower");
}

#[test]
fn an_event_grouped_with_its_activity_stays_glued_in_the_group_and_out_of_it() {
    let mut held = on_the_bottom(blank_session());
    let is_glued = |held: &Held, what: &str| {
        let at = attached_to(doc(&held.s), 1, held.event).unwrap_or_else(|| panic!("{what}: the event is attached to nothing"));
        assert_eq!((at.activity, at.side, at.is_by_pin), (held.activity, Side::Bottom, true), "{what}");
        assert!((at.along - 0.3).abs() < 1e-6, "{what}: {at:?}");
    };
    let group = held.run("shape.group", json!({"ids": [held.activity, held.event]}))["id"].clone();
    is_glued(&held, "in a group");
    for (command, params) in [
        ("shape.move", json!({"ids": [group], "dx": 1.0, "dy": 0.5})),
        ("shape.rotate", json!({"ids": [group], "by": 30})),
        ("shape.flip", json!({"ids": [group], "axis": "horizontal"})),
    ] {
        held.run(command, params.clone());
        is_glued(&held, &format!("{command} {params}"));
    }
    held.run("shape.ungroup", json!({"ids": [group]}));
    is_glued(&held, "out of the group");
    held.glue("out of the group");
}

#[test]
fn an_event_in_a_lane_is_glued_to_its_activity_and_goes_with_the_lane() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2}));
    let lanes = swimlane::ids(&made["lanes"]);
    let activity = drop_shape(&mut s, "bpmn.task", 4.0, 5.8);
    run(&mut s, "container.add_member", json!({"ids": [activity], "container": lanes[1]}));
    let event = attached(&mut s, activity, "bottom", 0.3);
    let mut held = Held { s, activity, event };
    held.is_at(Side::Bottom, 0.3, "in a lane");
    held.run("swimlane.move", json!({"lane": lanes[1], "to": 0}));
    held.is_at(Side::Bottom, 0.3, "in a lane that was moved");
}

/// `DL` is an inch on a page of any unit.
#[test]
fn the_distance_is_in_inches_on_a_page_in_millimetres() {
    let mut s = blank_session();
    run(&mut s, "page.units", json!({"page": 1, "units": "MM"}));
    let mut held = on_the_bottom(s);
    let (point, off) = held.glue("in millimetres");
    assert_eq!(point, 12);
    assert_at(off, (0.05, 0.0), "in millimetres");
    held.run("shape.move", json!({"ids": [held.activity], "dx": 0.5, "dy": 0.25}));
    held.is_at(Side::Bottom, 0.3, "in millimetres, moved");
}

/// An activity that is made a gateway takes no event: the event stays where it was, by itself.
#[test]
fn an_event_lets_go_of_an_activity_that_is_made_something_else() {
    let mut held = on_the_bottom(blank_session());
    let was = held.place();
    held.run("shape.change", json!({"ids": [held.activity], "master": "bpmn.gateway"}));
    held.is_free("a gateway takes no event");
    assert_at(held.place(), was, "where it was");
}

#[test]
fn an_event_whose_pin_is_guarded_is_not_attached() {
    let mut s = blank_session();
    let activity = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    let event = drop_shape(&mut s, "bpmn.intermediate-event", 4.0, 4.625);
    for (cell, formula) in [("PinX", "GUARD(4 in)"), ("PinY", "GUARD(4.625 in)")] {
        run(&mut s, "sheet.set_cell", json!({"id": event, "cell": cell, "formula": formula}));
    }
    let attach = json!({"id": event, "container": activity, "edge": "bottom", "along": 0.5});
    let words = s.execute("container.attach_edge", &attach).expect_err("the pin is guarded").to_string();
    assert!(words.contains("GUARD") && words.contains("not attached"), "{words}");
    assert_eq!(attached_to(doc(&s), 1, event), None);
}

/// A connection point added to a task is one to be glued to, and the glue follows the point's row when a row before it goes.
#[test]
fn an_event_is_glued_to_a_point_that_was_added() {
    let mut s = blank_session();
    let activity = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    run(&mut s, "sheet.add_row", json!({"id": activity, "section": "Connections"}));
    for (cell, formula) in [("Connections.X13", "Width*0.1"), ("Connections.Y13", "0")] {
        run(&mut s, "sheet.set_cell", json!({"id": activity, "cell": cell, "formula": formula}));
    }
    let event = attached(&mut s, activity, "bottom", 0.1);
    let mut held = Held { s, activity, event };
    assert_eq!(held.glue("at the new point"), (13, (0.0, 0.0)));
    held.run("shape.move", json!({"ids": [held.activity], "dx": 1.0, "dy": 0.0}));
    held.is_at(Side::Bottom, 0.1, "moved");
}

#[test]
fn the_handle_and_the_pin_of_an_event_on_the_edge_of_an_expanded_sub_process_are_as_they_were() {
    let mut held = Held::new("bpmn.expanded-sub-process", "bottom", 0.8);
    held.run("shape.move", json!({"ids": [held.activity], "dx": 0.5, "dy": 0.25}));
    let d = doc(&held.s);
    assert_eq!((attached_to(d, 1, held.event), handle(d, held.event)), (None, FREE.map(str::to_owned)));
    assert_eq!((pin(d, 1, held.event), records(d)), ([None, None], vec![]));
    assert_at(middle(d, held.event), on_side(d, held.activity, Side::Bottom, 0.8), "on the edge");
}
