//! The border round the items at the default position goes round each of them where a Heading's Vertical Offset moves it up or down, through `Session::execute` as
//! the control channel, the CLI and MCP call the commands.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, num, shape, user_of};
use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, check_session, run};

/// How far the border reaches past the highest and the lowest item and past the leftmost and the rightmost, in that order.
type Pads = [f64; 4];

fn heading(vertical: &str, horizontal: &str) -> Json {
    json!({"type": "text", "style": "Heading 1", "field": "{Name}", "details": {"Vertical Offset": vertical, "Horizontal Offset": horizontal}})
}

fn bar() -> Json {
    json!({"type": "data_bar", "style": "Estuary Gauge", "field": "{Load}"})
}

/// A rectangle with a text Name and a number Load, given the data graphic `Look` of `items` with its border.
fn boxed(items: &[Json]) -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let fields = json!([{"label": "Name", "name": "Name", "type": "string", "value": "Pump"},
        {"label": "Load", "name": "Load", "type": "number", "value": "40"}]);
    run(&mut s, "shapedata.define", json!({"id": id, "fields": fields}));
    run(&mut s, "data_graphic.define", json!({"name": "Look", "show_border": true, "items": items}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Look", "ids": [id]}));
    (s, id)
}

/// The members of the shape `host`: the border and the items, each as left, bottom, right and top in the frame of the shape.
fn boxes(s: &Session, host: u32) -> ([f64; 4], Vec<[f64; 4]>) {
    let box_of = |id: u32| {
        let (x, y) = (num(s, id, "PinX") - num(s, id, "LocPinX"), num(s, id, "PinY") - num(s, id, "LocPinY"));
        [x, y, x + num(s, id, "Width"), y + num(s, id, "Height")]
    };
    let (mut border, mut items) = (None, Vec::new());
    for member in shape(s, host).children.iter().filter(|c| user_of(c, "visDGCalloutItem").is_some()) {
        let is_border = member.master.and_then(|id| doc(s).master(id)).is_some_and(|m| m.name_u.as_deref() == Some("Border rectangle"));
        if is_border { border = Some(box_of(member.id)) } else { items.push(box_of(member.id)) }
    }
    (border.expect("a border"), items)
}

fn pads(s: &Session, host: u32) -> Pads {
    let (border, items) = boxes(s, host);
    let most = |edge: usize| items.iter().map(|i| i[edge]).fold(f64::NEG_INFINITY, f64::max);
    let least = |edge: usize| items.iter().map(|i| i[edge]).fold(f64::INFINITY, f64::min);
    [border[3] - most(3), least(1) - border[1], least(0) - border[0], border[2] - most(2)]
}

#[track_caller]
fn same_pads(got: Pads, want: Pads, what: &str) {
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1.0e-6), "{what}: pads {got:?}, wanted {want:?}");
}

/// The pads of a border round items that no offset moves: the same on every side.
fn plain() -> Pads {
    let (s, a) = boxed(&[heading("None", "None")]);
    let found = pads(&s, a);
    assert!(found[0] > 0.0, "{found:?}");
    found
}

#[test]
fn the_border_goes_with_a_heading_alone_that_is_moved_up_or_down() {
    let want = plain();
    for way in ["Up", "Down"] {
        let (s, a) = boxed(&[heading(way, "None")]);
        same_pads(pads(&s, a), want, way);
        check_session(&s).unwrap();
    }
}

#[test]
fn the_border_reaches_from_the_lowest_to_the_highest_item_of_a_stack() {
    let want = plain();
    for way in ["Up", "Down"] {
        let (s, a) = boxed(&[heading(way, "None"), bar()]);
        same_pads(pads(&s, a), want, &format!("the heading first, moved {way}"));
        let (s, a) = boxed(&[bar(), heading(way, "None")]);
        same_pads(pads(&s, a), want, &format!("the heading last, moved {way}"));
    }
}

#[test]
fn a_callout_offset_and_a_vertical_offset_at_once_are_both_taken_in() {
    let want = plain();
    for (way, side) in [("Up", "Left"), ("Down", "Right")] {
        let (s, a) = boxed(&[heading(way, side)]);
        same_pads(pads(&s, a), want, &format!("{way} and {side}"));
    }
}

#[test]
fn the_border_follows_its_shape_made_taller() {
    let want = plain();
    let (mut s, a) = boxed(&[heading("Up", "None"), bar()]);
    run(&mut s, "shape.resize", json!({"id": a, "x": 2.0, "y": 3.0, "width": 2.0, "height": 3.0}));
    same_pads(pads(&s, a), want, "taller");
    check_session(&s).unwrap();
}
