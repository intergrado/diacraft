//! A shape drawn inside a container joins it, as a dropped shape does.

use diacraft_doc::{Cell, CellAddr, Owner, RowKey, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, boxed, members, ties};
use crate::draw::container::lanes::lane_ties::{Lanes, in_containers};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

/// Points of a stroke of `tool` in a box with this middle and half size.
fn points(tool: &str, (cx, cy): (f64, f64), (half_w, half_h): (f64, f64)) -> Json {
    match tool {
        "line" => json!([[cx - half_w, cy], [cx + half_w, cy]]),
        "freeform" | "pencil" => json!([[cx - half_w, cy], [cx, cy + half_h], [cx + half_w, cy]]),
        _ => json!([[cx - half_w, cy - half_h], [cx + half_w, cy + half_h]]),
    }
}

fn draw(s: &mut Session, tool: &str, points: Json) -> Json {
    run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points}))
}

/// Draws `tool` at the middle of `c`.
fn draw_in(s: &mut Session, c: u32, tool: &str) -> u32 {
    let (x0, y0, x1, y1) = boxed(doc(s), c);
    let middle = (f64::midpoint(x0, x1), f64::midpoint(y0, y1));
    id_of(&draw(s, tool, points(tool, middle, (0.35, 0.25))))
}

fn empty_container(s: &mut Session) -> u32 {
    add_container(s, json!({"page": 1, "x": 5.5, "y": 4.5, "width": 4.0, "height": 3.0}))
}

#[test]
fn every_drawing_tool_makes_a_member_of_the_container_it_is_drawn_in() {
    for tool in ["rectangle", "ellipse", "line", "freeform", "arc", "pencil"] {
        let mut s = blank_session();
        let c = empty_container(&mut s);
        let id = draw_in(&mut s, c, tool);
        assert!(members(&mut s, c).contains(&id), "{tool}: a drawn shape joins the container it is made inside: {:?}", members(&mut s, c));
        check_session(&s).unwrap();
    }
}

#[test]
fn a_shape_drawn_across_an_edge_joins_when_its_middle_is_inside_and_the_container_grows() {
    for tool in ["rectangle", "ellipse", "line", "freeform", "arc", "pencil"] {
        let mut s = blank_session();
        let c = empty_container(&mut s);
        let was = boxed(doc(&s), c);
        let middle = (was.2 - 0.2, f64::midpoint(was.1, was.3));
        let id = id_of(&draw(&mut s, tool, points(tool, middle, (0.8, 0.3))));
        assert!(members(&mut s, c).contains(&id), "{tool}: the middle is inside, so it joins");
        let now = boxed(doc(&s), c);
        assert!(now.2 > was.2 + 0.1, "{tool}: the container grows round the shape: was {was:?}, now {now:?}");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_callout_put_inside_the_frame_joins_it_and_the_frame_grows_and_one_put_outside_does_not() {
    let mut s = blank_session();
    let low = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let high = drop_shape(&mut s, "rectangle", 5.0, 4.4);
    let c = add_container(&mut s, json!({"ids": [low, high]}));
    let was = boxed(doc(&s), c);
    let callout = id_of(&run(&mut s, "callout.insert", json!({"ids": [low], "style": "speech_round_box"})));
    assert_eq!(members(&mut s, c), [low, high, callout], "the callout of the lower shape is put inside the frame");
    let (now, its) = (boxed(doc(&s), c), boxed(doc(&s), callout));
    assert!(its.3 > was.3 && now.3 > its.3, "the frame grows up round the callout: was {was:?}, now {now:?}, the callout {its:?}");
    check_session(&s).unwrap();
    let outside = id_of(&run(&mut s, "callout.insert", json!({"ids": [high], "style": "speech_round_box"})));
    assert_eq!(members(&mut s, c), [low, high, callout], "the callout of the shape at the corner stands outside: {:?}", boxed(doc(&s), outside));
    assert_eq!(boxed(doc(&s), c), now, "and the frame stays");
}

#[test]
fn a_shape_drawn_across_an_edge_with_its_middle_outside_joins_no_container() {
    for tool in ["rectangle", "ellipse", "line", "freeform", "arc", "pencil"] {
        let mut s = blank_session();
        let c = empty_container(&mut s);
        let was = boxed(doc(&s), c);
        let middle = (was.2 + 0.2, f64::midpoint(was.1, was.3));
        let id = id_of(&draw(&mut s, tool, points(tool, middle, (0.8, 0.3))));
        assert!(!members(&mut s, c).contains(&id), "{tool}: the middle is outside, so it joins nothing");
        assert_eq!(boxed(doc(&s), c), was, "{tool}: the container stays as it was");
    }
}

#[test]
fn a_shape_drawn_in_a_container_in_a_container_joins_only_the_inner_one() {
    let mut s = blank_session();
    let inner = empty_container(&mut s);
    let outer = add_container(&mut s, json!({"page": 1, "ids": [inner], "heading": "Outer"}));
    let id = draw_in(&mut s, inner, "rectangle");
    assert!(members(&mut s, inner).contains(&id), "the inner container holds the drawn shape");
    assert_eq!(members(&mut s, outer), [inner], "the outer container holds only the inner one");
    assert_eq!(ties(doc(&s), id), in_containers(&[inner]), "the drawn shape names only the inner container");
    check_session(&s).unwrap();
}

#[test]
fn a_rectangle_drawn_in_a_lane_and_phase_joins_them_and_a_plain_list_takes_it_only_if_a_drop_does() {
    let mut c = Lanes::plain(1);
    let at = c.crossing(0, 0);
    let lane = id_of(&draw(&mut c.s, "rectangle", points("rectangle", at, (0.4, 0.3))));
    c.assert_names("drawn in the lane and the phase", lane, &[c.lanes[0], c.list, c.phases[0]]);

    let mut s = blank_session();
    let list = empty_container(&mut s);
    s.edit("test: type", |d| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), list).unwrap());
        let cell = Cell::with_formula("\"List\"", Some(Value::from_text("List")));
        d.counted_mut(&at).unwrap().set_cell(&CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value"), cell).unwrap();
        Ok(())
    })
    .unwrap();
    let (x0, y0, x1, y1) = boxed(doc(&s), list);
    let middle = (f64::midpoint(x0, x1), f64::midpoint(y0, y1));
    let dropped = drop_shape(&mut s, "rectangle", middle.0, middle.1);
    let drop_joined = members(&mut s, list).contains(&dropped);
    let drawn = id_of(&draw(&mut s, "rectangle", points("rectangle", middle, (0.35, 0.25))));
    assert_eq!(members(&mut s, list).contains(&drawn), drop_joined, "a plain list takes a drawn shape exactly when a drop joins it");
}

#[test]
fn a_locked_container_and_a_container_on_a_locked_layer_take_no_drawn_shape_and_the_layer_is_noted() {
    let mut s = blank_session();
    let locked = empty_container(&mut s);
    run(&mut s, "container.lock", json!({"ids": [locked], "locked": true}));
    let id = draw_in(&mut s, locked, "rectangle");
    assert!(!members(&mut s, locked).contains(&id), "a locked container takes no drawn shape");

    let mut s = blank_session();
    let frozen = empty_container(&mut s);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [frozen], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let was = boxed(doc(&s), frozen);
    let (x0, y0, x1, y1) = boxed(doc(&s), frozen);
    let middle = (f64::midpoint(x0, x1), f64::midpoint(y0, y1));
    let answer = draw(&mut s, "rectangle", points("rectangle", middle, (0.35, 0.25)));
    let id = id_of(&answer);
    assert!(!members(&mut s, frozen).contains(&id), "a container on a locked layer takes no drawn shape");
    assert_eq!(boxed(doc(&s), frozen), was, "it is not resized");
    let notes = answer["notes"].as_array().map(|n| n.iter().filter_map(|n| n.as_str()).collect::<Vec<_>>()).unwrap_or_default();
    assert!(notes.iter().any(|note| note.contains(&format!("container {frozen}")) && note.contains("Frozen")), "{answer}");
}

#[test]
fn moving_a_container_takes_a_drawn_shape_along() {
    let mut s = blank_session();
    let c = empty_container(&mut s);
    let id = draw_in(&mut s, c, "rectangle");
    assert!(members(&mut s, c).contains(&id));
    let was_box = boxed(doc(&s), id);
    let was_container = boxed(doc(&s), c);
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 1.25, "dy": -0.75}));
    let now_box = boxed(doc(&s), id);
    let now_container = boxed(doc(&s), c);
    assert!(
        (now_box.0 - was_box.0 - 1.25).abs() < 1.0e-9 && (now_box.1 - was_box.1 + 0.75).abs() < 1.0e-9,
        "the drawn shape goes with its container"
    );
    assert!((now_container.0 - was_container.0 - 1.25).abs() < 1.0e-9 && (now_container.1 - was_container.1 + 0.75).abs() < 1.0e-9);
}

#[test]
fn one_undo_takes_a_drawn_shape_and_its_membership_back() {
    let mut s = blank_session();
    let c = empty_container(&mut s);
    let before = snapshot(&s);
    let id = draw_in(&mut s, c, "rectangle");
    assert!(members(&mut s, c).contains(&id));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo takes the shape and its membership back");
}

#[test]
fn a_line_drawn_in_a_container_joins_it_and_one_glued_to_two_members_follows_the_connector_rule() {
    let mut s = blank_session();
    let c = empty_container(&mut s);
    let line = draw_in(&mut s, c, "line");
    assert!(members(&mut s, c).contains(&line), "a line drawn inside joins");

    let (mut s, a, b, c) = crate::draw::container::container::two_in_a_container();
    let outer = add_container(&mut s, json!({"page": 1, "ids": [c], "heading": "Outer"}));
    let glued = id_of(&run(
        &mut s,
        "shape.draw",
        json!({
            "page": 1,
            "tool": "line",
            "points": [[10.0, 1.0], [12.0, 1.0]],
            "begin": {"id": a, "point": 0},
            "end": {"id": b, "point": 0},
        }),
    ));
    assert!(members(&mut s, c).contains(&glued), "a line glued at both ends to members joins their container");
    assert_eq!(ties(doc(&s), glued), in_containers(&[c, outer]), "and the container above it, as a connector does");
}

#[test]
fn closing_or_continuing_a_drawn_shape_keeps_its_place_as_a_resize_does() {
    let mut s = blank_session();
    let c = empty_container(&mut s);
    let id = draw_in(&mut s, c, "line");
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[6.0, 4.5], [6.5, 5.0]], "continue": id}));
    assert!(members(&mut s, c).contains(&id), "continuing keeps the shape a member");
    run(&mut s, "shape.close", json!({"page": 1, "id": id}));
    assert!(members(&mut s, c).contains(&id), "closing keeps the shape a member");
}
