//! What a connector's end shows it glues to while it is dragged, and what the release glues: the whole of a shape away from its points, one point on
//! it, nothing on a container or a lane away from its points, and nothing on a raised bed.

use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners};
use egui::{Modifiers, Pos2};
use serde_json::{Value, json};

use crate::edit::autoconnect::autoconnect::{arrow, glide, glue_outlines, rectangle_at, rest_at, show_arrows};
use crate::edit::guides::guides::press_and_drag;
use crate::edit::text::editing::{at, drag_with, edit_window, edit_window_on};
use crate::support::{Rest, Window, button, run_command};

/// A place inside the rectangle of [`garden`], away from its connection points: the one in its middle would take a press at (9.5, 4).
const IN_RECT: (f64, f64) = (9.1, 4.25);

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn run(w: &mut Window, command: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    w.rest();
    answer
}

/// A window on a landscape page in the light theme, with rectangles of 1.5 by 1 centred at (2, 6) and (6, 6).
fn two_boxes() -> (Window, u32, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.theme", json!({"theme": "light"}));
    let (a, b) = (rectangle_at(&mut w, 2.0, 6.0), rectangle_at(&mut w, 6.0, 6.0));
    (w, a, b)
}

/// The number and the place of the connection point of `id` that is furthest right (`sign` 1) or left (`sign` -1), in paper inches.
fn side_point(w: &Window, id: u32, sign: f64) -> (u32, (f64, f64)) {
    let doc = w.state().session().document().unwrap();
    let page = page_id(w);
    let per_inch = diacraft_engine::draw::units_per_inch(doc, page);
    let found = connection_points(doc, page, id)
        .into_iter()
        .max_by(|a, b| (a.x * sign).total_cmp(&(b.x * sign)))
        .expect("the rectangle has connection points");
    (found.index, (found.x / per_inch, found.y / per_inch))
}

/// The shape and the `ToPart` (3 for the whole of the shape, 100 and more for a point) the end `cell` of connector `id` is glued to, if to one.
fn glue(w: &Window, id: u32, cell: &str) -> Option<(u32, u32)> {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    page.connects.iter().find(|c| c.from_sheet == id && c.from_cell.as_deref() == Some(cell)).map(|c| (c.to_sheet, c.to_part.unwrap_or(0)))
}

/// The `ID` of the last shape made on the page.
fn last_shape(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|s| s.id).max().unwrap()
}

fn connector_tool(w: &mut Window) {
    run_command(w, "tool.connector", json!({}));
    w.rest();
}

/// Presses at `from` and drags to `to`, the button still down. → where the pointer is.
fn drag_held(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> Pos2 {
    let (from, to) = (at(w, from.0, from.1), at(w, to.0, to.1));
    press_and_drag(w, from, to);
    to
}

/// What the preview shows the dragged end glued to: the shape, and the point or none for the whole of it.
fn shown(w: &Window) -> Option<(u32, Option<u32>)> {
    w.state().drag_preview().expect("the drag is on").end_glued
}

/// Whether the glue outline is painted round the box of shape `id`: a painted path in the glue colour that passes every corner of it.
fn outlined(w: &Window, id: u32) -> bool {
    let doc = w.state().session().document().unwrap();
    let page = page_id(w);
    let per_inch = diacraft_engine::draw::units_per_inch(doc, page);
    let corners: Vec<Pos2> = shape_corners(doc, page, id).unwrap().iter().map(|c| at(w, c.0 / per_inch, c.1 / per_inch)).collect();
    glue_outlines(w).iter().any(|path| corners.iter().all(|corner| path.iter().any(|p| (*p - *corner).length() < 0.5)))
}

#[test]
fn a_connector_dragged_from_inside_a_box_to_inside_another_glues_both_ends_to_the_whole_of_them() {
    let (mut w, a, b) = two_boxes();
    connector_tool(&mut w);
    let to = drag_held(&mut w, (1.8, 6.1), (6.2, 6.1));
    w.step();
    assert_eq!(shown(&w), Some((b, None)), "the whole of the second box is the target");
    assert!(outlined(&w, b), "a green outline goes round the whole box");
    button(&mut w, to, false);
    w.rest();
    let made = last_shape(&w);
    assert_eq!((glue(&w, made, "BeginX"), glue(&w, made, "EndX")), (Some((a, 3)), Some((b, 3))), "both ends are whole");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_press_on_a_point_and_a_release_on_a_point_glue_those_two_points() {
    let (mut w, a, b) = two_boxes();
    let ((right, from), (left, onto)) = (side_point(&w, a, 1.0), side_point(&w, b, -1.0));
    connector_tool(&mut w);
    let to = drag_held(&mut w, from, onto);
    w.step();
    assert_eq!(shown(&w), Some((b, Some(left))));
    assert!(!outlined(&w, b), "a point is marked, not the whole box");
    button(&mut w, to, false);
    w.rest();
    let made = last_shape(&w);
    assert_eq!((glue(&w, made, "BeginX"), glue(&w, made, "EndX")), (Some((a, 100 + right)), Some((b, 100 + left))));
}

#[test]
fn an_end_handle_let_go_inside_a_box_glues_the_end_to_the_whole_of_it() {
    let (mut w, a, b) = two_boxes();
    let page = page_id(&w);
    let c = id_of(&run(&mut w, "connector.add", json!({"page": page, "from": {"id": a}, "to": {"x": 4.0, "y": 3.0}})));
    run_command(&mut w, "tool.pointer", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [c]}));
    w.rest();
    let handle = w.state().connector_end_point(c, true).expect("an end handle");
    let onto = at(&w, 6.2, 6.1);
    press_and_drag(&mut w, handle, onto);
    w.step();
    assert_eq!(shown(&w), Some((b, None)), "the whole of the box is the target");
    assert!(outlined(&w, b));
    button(&mut w, onto, false);
    w.rest();
    assert_eq!((glue(&w, c, "BeginX"), glue(&w, c, "EndX")), (Some((a, 3)), Some((b, 3))));
}

#[test]
fn an_autoconnect_arrow_let_go_inside_a_box_glues_both_ends_to_the_whole_of_them() {
    let (mut w, a, b) = two_boxes();
    let on = at(&w, 2.0, 6.0);
    show_arrows(&mut w, on);
    let from = arrow(&w, "right");
    let onto = at(&w, 6.2, 6.1);
    rest_at(&mut w, from);
    button(&mut w, from, true);
    glide(&mut w, from, onto);
    w.step();
    assert_eq!(shown(&w), Some((b, None)), "the whole of the box is the target");
    assert!(outlined(&w, b));
    button(&mut w, onto, false);
    w.rest();
    let made = last_shape(&w);
    assert_eq!((glue(&w, made, "BeginX"), glue(&w, made, "EndX")), (Some((a, 3)), Some((b, 3))));
}

/// Drags the Connector tool from inside the box at (2, 6) to the place `onto` of `held`, which takes glue at its points only, and lets go: no whole
/// target is shown, no outline, the end is free, and nothing is said.
fn end_let_go_on(w: &mut Window, a: u32, held: u32, onto: (f64, f64)) {
    connector_tool(w);
    let to = drag_held(w, (1.8, 6.1), onto);
    w.step();
    assert_eq!(shown(w), None, "no whole target");
    assert!(!outlined(w, held), "no green outline");
    button(w, to, false);
    w.rest();
    let made = last_shape(w);
    assert_eq!((glue(w, made, "BeginX"), glue(w, made, "EndX")), (Some((a, 3)), None), "the end is not glued");
    assert_eq!(w.state().notice(), None, "and no error is shown");
}

#[test]
fn a_new_container_takes_no_glue_to_its_whole() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.theme", json!({"theme": "light"}));
    let a = rectangle_at(&mut w, 2.0, 6.0);
    let page = page_id(&w);
    let k = id_of(&run(&mut w, "container.add", json!({"page": page, "x": 6.5, "y": 4.0, "width": 3.0, "height": 2.0})));
    end_let_go_on(&mut w, a, k, (6.2, 4.2));
}

#[test]
fn a_lane_takes_no_glue_to_its_whole() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.theme", json!({"theme": "light"}));
    let page = page_id(&w);
    let lane = id_of(&run(&mut w, "shape.drop", json!({"master": "xfunc.swimlane", "page": page, "x": 6.0, "y": 3.0})));
    // Made after the flowchart, so that it lies over its frame.
    let a = rectangle_at(&mut w, 2.0, 6.0);
    let doc = w.state().session().document().unwrap();
    let per_inch = diacraft_engine::draw::units_per_inch(doc, page);
    let corners = shape_corners(doc, page, lane).unwrap();
    let middle = corners.iter().fold((0.0_f64, 0.0_f64), |m, c| (m.0 + c.0 / 4.0 / per_inch, m.1 + c.1 / 4.0 / per_inch));
    end_let_go_on(&mut w, a, lane, middle);
}

/// The raised-bed garden with a bed at (5, 4) and a rectangle to its right, in a window.
fn garden() -> (Window, u32, u32) {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({"template": "raised_bed_garden", "units": "us"})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    run_command(&mut w, "view.fitPage", json!({}));
    let page = page_id(&w);
    let bed = id_of(&run(&mut w, "shape.drop", json!({"master": "garden-planning.raised-bed", "page": page, "x": 5.0, "y": 4.0})));
    let rect = id_of(&run(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 9.5, "y": 4.0})));
    run(&mut w, "snap.set", json!({"snap": false}));
    (w, bed, rect)
}

#[test]
fn a_raised_bed_is_no_target_of_the_connector_tool_and_a_plant_on_it_is() {
    let (mut w, _, rect) = garden();
    connector_tool(&mut w);
    let to = drag_held(&mut w, IN_RECT, (5.6, 4.2));
    w.step();
    let preview = w.state().drag_preview().expect("the drag is on");
    let end = preview.end.expect("the end is free at the pointer");
    assert!((end.0 - 5.6).abs() < 0.02 && (end.1 - 4.2).abs() < 0.02, "at the pointer: {end:?}");
    assert_eq!(preview.end_glued, None);
    button(&mut w, to, false);
    w.rest();
    let made = last_shape(&w);
    assert_eq!((glue(&w, made, "BeginX"), glue(&w, made, "EndX")), (Some((rect, 3)), None), "free");
    assert_eq!(w.state().notice(), None);
    let page = page_id(&w);
    let plant = id_of(&run(&mut w, "shape.drop", json!({"master": "ellipse", "page": page, "x": 4.2, "y": 4.0})));
    // Beside the ellipse's middle, which is a connection point too.
    let to = drag_held(&mut w, IN_RECT, (4.5, 4.25));
    w.step();
    assert_eq!(shown(&w), Some((plant, None)), "what stands on the bed is the target");
    button(&mut w, to, false);
    w.rest();
    let made = last_shape(&w);
    assert_eq!(glue(&w, made, "EndX"), Some((plant, 3)));
}

#[test]
fn an_end_handle_let_go_inside_a_raised_bed_stays_free() {
    let (mut w, _, rect) = garden();
    let page = page_id(&w);
    let c = id_of(&run(&mut w, "connector.add", json!({"page": page, "from": {"id": rect}, "to": {"x": 9.0, "y": 7.0}})));
    run_command(&mut w, "tool.pointer", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [c]}));
    w.rest();
    let handle = w.state().connector_end_point(c, true).expect("an end handle");
    let onto = at(&w, 5.6, 4.2);
    press_and_drag(&mut w, handle, onto);
    w.step();
    assert_eq!(shown(&w), None);
    button(&mut w, onto, false);
    w.rest();
    assert_eq!((glue(&w, c, "BeginX"), glue(&w, c, "EndX")), (Some((rect, 3)), None));
    assert_eq!(w.state().notice(), None);
}

/// A bed of a drawing may hold a connection point of its own, which no end is glued to either: the end stays free, and nothing is said,
/// with Alt held or not.
#[test]
fn a_connection_point_of_a_raised_bed_takes_no_end() {
    for keys in [Modifiers::NONE, Modifiers::ALT] {
        let (mut w, bed, rect) = garden();
        let page = page_id(&w);
        // A bed has the section, with no row in it.
        run(&mut w, "sheet.add_row", json!({"page": page, "id": bed, "section": "Connection"}));
        run(&mut w, "sheet.set_cell", json!({"page": page, "id": bed, "cell": "Connections.X1", "formula": "0"}));
        run(&mut w, "sheet.set_cell", json!({"page": page, "id": bed, "cell": "Connections.Y1", "formula": "Height*0.5"}));
        let (_, point) = side_point(&w, bed, -1.0);
        connector_tool(&mut w);
        drag_with(&mut w, IN_RECT, point, keys);
        let made = last_shape(&w);
        assert_eq!((glue(&w, made, "BeginX"), glue(&w, made, "EndX")), (Some((rect, 3)), None), "{keys:?}: the end is free");
        assert_eq!(w.state().notice(), None, "{keys:?}");
    }
}
