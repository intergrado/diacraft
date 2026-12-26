//! A shape without a fill does not take the pointer in its empty inside: a click there goes to what lies behind it, and the shape itself is taken by its outline, the name under it or a title.

use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_ui_egui::edit::scene::{Kind, Scene};
use egui::{CursorIcon, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::canvas::touch::{Hand, settle, text_box};
use crate::edit::text::editing::{at, drag_with, edit_window, edit_window_on, frame_of, type_text};
use crate::support::{Rest, Window, button, click, move_to, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// A geometry row: its type, then the cells it holds.
type GeometryRow<'a> = (&'a str, &'a [(&'a str, f64)]);

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// Runs a command in the window and gives its answer.
fn run(w: &mut Window, id: &str, mut params: Value) -> Value {
    let page = page_of(w);
    if let Some(map) = params.as_object_mut() {
        map.entry("page").or_insert_with(|| json!(page));
    }
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

fn id_of(value: &Value) -> u32 {
    u32::try_from(value.as_u64().unwrap()).unwrap()
}

/// Draws a rectangle from corner to corner with the Rectangle tool's command: a filled one with a line.
fn rect(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> u32 {
    let answer = run(w, "shape.draw", json!({"tool": "rectangle", "points": [[from.0, from.1], [to.0, to.1]]}));
    w.state_mut().select(&[]);
    id_of(&answer["id"])
}

fn set_format(w: &mut Window, id: u32, keys: Value) {
    let mut params = json!({"ids": [id]});
    for (key, value) in keys.as_object().unwrap() {
        params[key] = value.clone();
    }
    run(w, "shape.format", params);
}

fn unfilled(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> u32 {
    let id = rect(w, from, to);
    set_format(w, id, json!({"fill": "none"}));
    id
}

fn set_cell(w: &mut Window, id: u32, cell: &str, formula: &str) {
    run(w, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
}

/// Frames enough that the next click is not the second of a double click.
fn pause(w: &mut Window) {
    for _ in 0..30 {
        w.step();
    }
}

fn click_point(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    button(w, pos, true);
    button(w, pos, false);
    w.rest();
}

/// What is selected after one click at a point of the page with nothing selected before.
fn probe(w: &mut Window, x: f64, y: f64) -> Vec<u32> {
    w.state_mut().select(&[]);
    pause(w);
    click_point(w, x, y);
    w.state().selection().to_vec()
}

fn right_click(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// Whether the menu that is open is the page's (no shape under the click) or a shape's.
fn menu_of(w: &Window) -> &'static str {
    match (w.state().element("menu.CanvasGridMenu").is_some(), w.state().element("menu.CanvasGroupMenu").is_some()) {
        (true, false) => "page",
        (false, true) => "shape",
        (page, shape) => panic!("the menu open is neither: page {page}, shape {shape}"),
    }
}

fn close_menu(w: &mut Window) {
    crate::edit::text::editing::key(w, egui::Key::Escape, Modifiers::NONE);
    pause(w);
}

/// The middle of the shape's text block, on the page.
fn block_middle(w: &mut Window, id: u32) -> (f64, f64) {
    let answer = run(w, "text.block", json!({"id": id}));
    let corner = |i: usize| (answer["corners"][i][0].as_f64().unwrap(), answer["corners"][i][1].as_f64().unwrap());
    let (a, c) = (corner(0), corner(2));
    ((a.0 + c.0) / 2.0, (a.1 + c.1) / 2.0)
}

/// A window with A, a rectangle without a fill from (2, 2) to (6, 5), and behind it B, a filled one from (4, 3) to (8, 4).
fn a_and_b() -> (Window, u32, u32) {
    let mut w = edit_window(WIDE);
    let b = rect(&mut w, (4.0, 3.0), (8.0, 4.0));
    let a = unfilled(&mut w, (2.0, 2.0), (6.0, 5.0));
    (w, a, b)
}

#[test]
fn a_click_in_the_empty_inside_selects_nothing_and_over_a_shape_behind_selects_it() {
    let (mut w, a, b) = a_and_b();
    assert_eq!(probe(&mut w, 3.0, 3.5), [] as [u32; 0], "the empty inside of the shape without a fill");
    assert_eq!(probe(&mut w, 5.0, 3.5), [b], "over the filled shape behind it");
    assert_eq!(probe(&mut w, 3.0, 2.0), [a], "and its outline takes it");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The reach is in points of the screen, so the two places are the same at every zoom: 0.03 in and 0.1 in of the page at 100 %.
#[test]
fn the_outline_takes_a_shape_without_a_fill_within_the_reach_at_any_zoom() {
    for percent in [50, 100, 200] {
        let mut w = edit_window(WIDE);
        let a = unfilled(&mut w, (4.5, 3.5), (6.5, 5.0));
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        let k = 100.0 / f64::from(percent);
        assert_eq!(probe(&mut w, 4.5, 4.25), [a], "{percent} %: on the outline");
        assert_eq!(probe(&mut w, 4.5 + 0.03 * k, 4.25), [a], "{percent} %: just inside it");
        assert_eq!(probe(&mut w, 4.5 + 0.1 * k, 4.25), [] as [u32; 0], "{percent} %: past the reach, inside");
    }
}

#[test]
fn a_double_click_in_the_empty_inside_opens_no_text_and_a_right_click_there_opens_the_pages_menu() {
    let (mut w, _, _) = a_and_b();
    w.state_mut().select(&[]);
    pause(&mut w);
    let inside = at(&w, 3.0, 3.5);
    click(&mut w, inside);
    click(&mut w, inside);
    w.rest();
    assert_eq!(w.state().selection(), [] as [u32; 0]);
    assert!(!text_box(&w), "no text opened");
    pause(&mut w);
    right_click(&mut w, 3.0, 3.5);
    assert_eq!(menu_of(&w), "page");
    assert_eq!(w.state().selection(), [] as [u32; 0]);
}

#[test]
fn a_drag_from_the_empty_inside_leaves_the_shape_where_it_is_and_clears_the_selection() {
    let (mut w, a, _) = a_and_b();
    let before = frame_of(&w, a);
    w.state_mut().select(&[]);
    pause(&mut w);
    drag_with(&mut w, (3.0, 3.5), (3.6, 4.5), Modifiers::NONE);
    assert_eq!(frame_of(&w, a), before, "not selected: not moved");
    assert_eq!(w.state().selection(), [] as [u32; 0]);
    w.state_mut().select(&[a]);
    w.rest();
    pause(&mut w);
    drag_with(&mut w, (3.0, 3.5), (3.6, 4.5), Modifiers::NONE);
    assert_eq!(frame_of(&w, a), before, "selected: not moved");
    assert_eq!(w.state().selection(), [] as [u32; 0], "and no longer selected");
}

#[test]
fn a_click_on_the_word_of_a_shape_without_a_fill_and_beside_it_selects_nothing() {
    let mut w = edit_window(WIDE);
    let c = unfilled(&mut w, (2.0, 2.0), (6.0, 5.0));
    run(&mut w, "shape.set_text", json!({"id": c, "text": "word"}));
    let (x, y) = block_middle(&mut w, c);
    assert_eq!(probe(&mut w, x, y), [] as [u32; 0], "on the word");
    assert_eq!(probe(&mut w, x + 1.2, y), [] as [u32; 0], "beside it");
    assert_eq!(probe(&mut w, x - 2.0, y), [c], "the outline");
}

#[test]
fn a_fill_of_any_kind_takes_the_click_and_the_document_theme_too() {
    let mut w = edit_window(WIDE);
    let clear = rect(&mut w, (2.0, 2.0), (3.5, 3.5));
    set_format(&mut w, clear, json!({"fill": "#336699", "fill_transparency": 100}));
    let pattern = rect(&mut w, (4.0, 2.0), (5.5, 3.5));
    set_format(&mut w, pattern, json!({"fill_pattern": 5}));
    assert_eq!(probe(&mut w, 2.75, 2.75), [clear], "a fill of 100 % transparency is a fill");
    assert_eq!(probe(&mut w, 4.75, 2.75), [pattern], "a pattern is a fill");
}

#[test]
fn a_shape_without_a_fill_in_a_group_stays_empty_inside() {
    for group_only in [false, true] {
        let mut w = edit_window(WIDE);
        let square = rect(&mut w, (5.0, 3.0), (6.0, 4.0));
        let a = unfilled(&mut w, (2.0, 3.0), (4.0, 5.0));
        let group = id_of(&run(&mut w, "shape.group", json!({"ids": [square, a]}))["id"]);
        if group_only {
            set_cell(&mut w, group, "SelectMode", "0");
        }
        assert_eq!(probe(&mut w, 3.0, 4.0), [] as [u32; 0], "group only {group_only}: inside the member without a fill");
        assert_eq!(probe(&mut w, 4.5, 4.5), [] as [u32; 0], "group only {group_only}: inside the group's box, on no member");
        assert_eq!(probe(&mut w, 5.5, 3.5), [group], "group only {group_only}: on the filled member");
        assert_eq!(probe(&mut w, 2.0, 4.0), [group], "group only {group_only}: on the outline of the member without a fill");
    }
}

#[test]
fn a_frame_without_a_fill_does_not_hide_the_shapes_in_it() {
    let mut w = edit_window(WIDE);
    let inner: Vec<u32> =
        [(3.0, 3.0), (4.4, 3.0), (3.0, 4.4), (4.4, 4.4)].into_iter().map(|(x, y)| rect(&mut w, (x, y), (x + 0.6, y + 0.6))).collect();
    let frame = unfilled(&mut w, (2.5, 2.5), (5.5, 5.5));
    let around = frame_of(&w, frame);
    for (id, (x, y)) in inner.iter().zip([(3.3, 3.3), (4.7, 3.3), (3.3, 4.7), (4.7, 4.7)]) {
        assert_eq!(probe(&mut w, x, y), [*id], "a click");
        w.state_mut().select(&[]);
        pause(&mut w);
        right_click(&mut w, x, y);
        assert_eq!((menu_of(&w), w.state().selection().to_vec()), ("shape", vec![*id]), "its own menu");
        close_menu(&mut w);
        let before = frame_of(&w, *id);
        w.state_mut().select(&[]);
        pause(&mut w);
        drag_with(&mut w, (x, y), (x + 0.2, y + 0.2), Modifiers::ALT);
        assert_ne!(frame_of(&w, *id), before, "it is dragged");
        assert_eq!(frame_of(&w, frame), around, "and the frame is not");
    }
    // A drag from the empty inside draws the net and takes the four, and not the frame.
    w.state_mut().select(&[]);
    pause(&mut w);
    drag_with(&mut w, (2.7, 2.7), (5.3, 5.3), Modifiers::NONE);
    let mut taken = w.state().selection().to_vec();
    taken.sort_unstable();
    let mut expected = inner.clone();
    expected.sort_unstable();
    assert_eq!(taken, expected);
    assert_eq!(frame_of(&w, frame), around);
}

#[test]
fn a_container_without_a_fill_is_taken_by_its_title_and_its_outline_and_a_lane_likewise() {
    let mut w = edit_window(WIDE);
    let made = run(&mut w, "container.add", json!({"x": 4.0, "y": 4.0, "width": 3.0, "height": 2.0, "heading": "Title"}));
    let container = id_of(&made["id"]);
    let (x, y, width, height) = frame_of(&w, container);
    let title = block_middle(&mut w, container);
    let empty = (x + width / 2.0, y + height * 0.3);
    assert_eq!(probe(&mut w, empty.0, empty.1), [] as [u32; 0], "a container's empty part");
    assert_eq!(probe(&mut w, title.0, title.1), [container], "its title");
    assert_eq!(probe(&mut w, x, y + height * 0.3), [container], "its outline");
    set_format(&mut w, container, json!({"fill": "#ffeeaa"}));
    assert_eq!(probe(&mut w, empty.0, empty.1), [container], "with a fill the empty part takes it");

    let mut w = edit_window(WIDE);
    let made = run(&mut w, "swimlane.create", json!({"lanes": 1, "x": 2.0, "y": 6.0, "length": 5.0, "thickness": 1.5, "label": "Lane"}));
    let lane = id_of(&made["lanes"][0]);
    let (x, y, width, height) = frame_of(&w, lane);
    let title = block_middle(&mut w, lane);
    let empty = (x + width * 0.7, y + height / 2.0);
    assert_eq!(probe(&mut w, empty.0, empty.1), [] as [u32; 0], "a lane's empty part");
    assert_eq!(probe(&mut w, title.0, title.1), [lane], "its title");
    assert_eq!(probe(&mut w, x + width * 0.7, y), [lane], "its outline");
}

/// A phase's separator is a mark across the lanes: the click on it is the lane's, and nothing where the lane has no fill.
#[test]
fn a_click_on_the_line_between_two_phases_selects_nothing_unless_the_lane_has_a_fill() {
    let mut w = edit_window(WIDE);
    let made = run(&mut w, "swimlane.create", json!({"lanes": 1, "phases": 2, "x": 2.0, "y": 6.0, "length": 6.0, "thickness": 2.0}));
    let lane = id_of(&made["lanes"][0]);
    let second = id_of(&made["phases"][1]);
    let (_, y, _, height) = frame_of(&w, lane);
    let line = (frame_of(&w, second).0, y + height / 2.0);
    assert_eq!(probe(&mut w, line.0, line.1), [] as [u32; 0], "no fill: nothing");
    let title = block_middle(&mut w, second);
    assert_eq!(probe(&mut w, title.0, title.1), [second], "the phase is taken by its title");
    set_cell(&mut w, lane, "Geometry2.NoFill", "0");
    set_format(&mut w, lane, json!({"fill": "#ffeeaa"}));
    assert_eq!(probe(&mut w, line.0, line.1), [lane], "a lane with a fill takes it");
}

/// A style with a fill paints the inside by the lists behind the lanes: a click there is the lane's, on a phase's line too, and the lists are not taken inside.
#[test]
fn in_a_style_with_a_fill_a_lane_takes_its_inside_and_the_line_of_a_phase() {
    let mut w = edit_window(WIDE);
    let params = json!({"lanes": 1, "phases": 2, "style": "fill-1", "x": 2.0, "y": 6.0, "length": 6.0, "thickness": 2.0});
    let made = run(&mut w, "swimlane.create", params);
    let lane = id_of(&made["lanes"][0]);
    let second = id_of(&made["phases"][1]);
    let (x, y, width, height) = frame_of(&w, lane);
    assert_eq!(probe(&mut w, x + width * 0.8, y + height / 2.0), [lane], "the fill the lane shows");
    let line = frame_of(&w, second).0;
    assert_eq!(probe(&mut w, line, y + height / 2.0), [lane], "on a phase's line");
    let title = block_middle(&mut w, second);
    assert_eq!(probe(&mut w, title.0, title.1), [second], "the phase is still taken by its title");
}

#[test]
fn a_pool_without_a_fill_is_empty_inside_and_taken_by_its_name_and_its_outline() {
    let mut w = edit_window(WIDE);
    run(&mut w, "shape.drop", json!({"master": "bpmn.pool", "x": 5.5, "y": 4.0}));
    let info = run(&mut w, "swimlane.info", json!({}));
    let structure = &info["structures"][0];
    let frame = id_of(&structure["frame"]);
    let lane = id_of(&structure["lanes"][0]["id"]);
    let (x, y, width, height) = frame_of(&w, lane);
    let name = block_middle(&mut w, frame);
    assert_eq!(probe(&mut w, x + width * 0.7, y + height / 2.0), [] as [u32; 0], "the empty part of the pool");
    assert_eq!(probe(&mut w, name.0, name.1), [frame], "the pool's name");
    assert!(!probe(&mut w, x + width * 0.7, y).is_empty(), "the outline takes a part of the pool");
}

#[test]
fn a_finger_goes_by_the_same_rule() {
    let mut w = edit_window(WIDE);
    let a = unfilled(&mut w, (4.0, 3.0), (6.0, 5.0));
    let tap = |w: &mut Window, x: f64, y: f64| {
        let pos: Pos2 = at(w, x, y);
        let mut hand = Hand::new();
        hand.down(w, 1, pos);
        hand.up(w, 1, pos);
        settle(w);
        crate::canvas::touch::later(w, std::time::Duration::from_millis(600));
    };
    tap(&mut w, 5.0, 4.0);
    assert_eq!(w.state().selection(), [] as [u32; 0], "a tap inside");
    tap(&mut w, 4.0, 4.0);
    assert_eq!(w.state().selection(), [a], "a tap on the outline");
}

#[test]
fn text_outside_the_outline_still_takes_its_shape() {
    let mut w = edit_window(WIDE);
    let event = id_of(&run(&mut w, "shape.drop", json!({"master": "bpmn.start-event", "x": 3.0, "y": 4.5}))["id"]);
    let name = {
        let session = w.state().session();
        let scene = Scene::build(session.document().unwrap(), page_of(&w), session.revision()).unwrap();
        scene.children_of(event).rfind(|m| !m.hidden && m.kind == Kind::Shape).unwrap().id
    };
    run(&mut w, "shape.set_text", json!({"id": name, "text": "Order received"}));
    let under = block_middle(&mut w, name);
    assert!(under.1 < frame_of(&w, event).1, "the name is under the event");
    assert_eq!(probe(&mut w, under.0, under.1), [event], "a click on the name takes the event");

    let server = id_of(&run(&mut w, "shape.drop", json!({"master": "network.server", "x": 6.0, "y": 4.5}))["id"]);
    run(&mut w, "shape.set_text", json!({"id": server, "text": "Server 1"}));
    let under = block_middle(&mut w, server);
    assert!(under.1 < frame_of(&w, server).1, "the name is under the device");
    assert_eq!(probe(&mut w, under.0, under.1), [server], "a click on the name takes the device");
}

#[test]
fn a_shape_with_no_line_and_no_fill_is_taken_by_its_words() {
    let mut w = edit_window(WIDE);
    let id = id_of(&run(&mut w, "text.box", json!({"x": 4.0, "y": 4.0, "text": "A label"}))["id"]);
    let words = block_middle(&mut w, id);
    assert_eq!(probe(&mut w, words.0, words.1), [id], "the box the Text tool makes is taken by its words");
}

#[test]
fn a_text_block_with_a_background_of_its_own_takes_the_shape() {
    let mut w = edit_window(WIDE);
    let id = unfilled(&mut w, (2.0, 2.0), (6.0, 5.0));
    run(&mut w, "shape.set_text", json!({"id": id, "text": "word"}));
    set_cell(&mut w, id, "TextBkgnd", "2");
    let words = block_middle(&mut w, id);
    assert_eq!(probe(&mut w, words.0, words.1), [id]);
}

#[test]
fn the_pointer_shows_the_move_sign_on_the_outline_and_not_in_the_empty_inside() {
    let mut w = edit_window(WIDE);
    unfilled(&mut w, (4.0, 3.0), (6.0, 5.0));
    let sign = |w: &mut Window, x: f64, y: f64| {
        let pos = at(w, x, y);
        for _ in 0..3 {
            move_to(w, pos);
        }
        w.output().platform_output.cursor_icon
    };
    assert_eq!(sign(&mut w, 4.0, 4.0), CursorIcon::Move, "on the outline");
    assert_ne!(sign(&mut w, 5.0, 4.0), CursorIcon::Move, "in the empty inside");
}

/// The Text tool goes by the same rule: a press in the empty inside is on no shape, and makes a box of its own.
#[test]
fn the_text_tool_makes_a_box_in_the_empty_inside() {
    let mut w = edit_window(WIDE);
    let a = unfilled(&mut w, (2.0, 2.0), (6.0, 5.0));
    run_command(&mut w, "tool.text", json!({}));
    click_point(&mut w, 4.0, 3.5);
    type_text(&mut w, "new");
    crate::edit::text::editing::key(&mut w, egui::Key::Escape, Modifiers::NONE);
    let shapes = crate::edit::text::editing::shape_ids(&w);
    assert_eq!(shapes.len(), 2, "a text box was made and the shape was not edited: {shapes:?}");
    assert_eq!(shapes[0], a);
}

/// Glue to the inside of a shape and the box a drop goes by are not the pointer's rule: they are unchanged.
#[test]
fn a_connector_end_dropped_inside_a_shape_without_a_fill_is_still_glued_to_it() {
    let mut w = edit_window(WIDE);
    let from = rect(&mut w, (1.5, 3.0), (2.5, 4.0));
    let to = unfilled(&mut w, (4.5, 2.5), (6.5, 4.5));
    run_command(&mut w, "tool.connector", json!({}));
    drag_with(&mut w, (2.0, 3.5), (5.5, 3.5), Modifiers::NONE);
    let doc = w.state().session().document().unwrap();
    let joined: Vec<u32> = doc.pages.get(0).unwrap().connects.iter().map(|c| c.to_sheet).collect();
    assert!(joined.contains(&from) && joined.contains(&to), "{joined:?}");
}

#[test]
fn a_click_inside_the_open_text_of_a_shape_without_a_fill_places_the_cursor() {
    let mut w = edit_window(WIDE);
    let id = unfilled(&mut w, (2.0, 2.0), (6.0, 5.0));
    w.state_mut().select(&[id]);
    w.rest();
    crate::edit::text::editing::key(&mut w, egui::Key::F2, Modifiers::NONE);
    assert!(text_box(&w), "F2 opens its text");
    click_point(&mut w, 3.0, 3.0);
    assert!(text_box(&w), "the click is the text's: it is still open");
}

/// A shape 2 by 2 whose box starts at (`x`, `y`), with a line, the fill pattern `fill` and one geometry section of `rows`.
fn drawn_by_rows(id: u32, (x, y): (f64, f64), fill: &str, rows: &[GeometryRow<'_>]) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id);
    for (cell, value) in [("Width", 2.0), ("Height", 2.0), ("PinX", x + 1.0), ("PinY", y + 1.0), ("LocPinX", 1.0), ("LocPinY", 1.0)] {
        shape = shape.cell_u(cell, &value.to_string(), "IN");
    }
    shape = shape.cell("LinePattern", "1").cell("FillPattern", fill);
    for (at, (kind, cells)) in rows.iter().enumerate() {
        let key = RowKey::Ix(u32::try_from(at + 1).unwrap());
        shape = shape.row_type("Geometry", Some(0), key.clone(), kind);
        for (cell, value) in *cells {
            shape = shape.row_cell("Geometry", Some(0), key.clone(), cell, &value.to_string());
        }
    }
    shape
}

/// An open path that the page fills is closed by a straight piece there, and a click in that fill takes it. The same path without a fill is taken by its line alone.
#[test]
fn an_open_arc_and_an_open_polyline_are_taken_inside_where_they_are_filled_only() {
    // The upper half of a circle from (0, 0) to (2, 0) through (1, 1), and two sides of the box.
    let arc: [GeometryRow<'_>; 2] =
        [("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("EllipticalArcTo", &[("X", 2.0), ("Y", 0.0), ("A", 1.0), ("B", 1.0), ("C", 0.0), ("D", 1.0)])];
    let sides: [GeometryRow<'_>; 3] =
        [("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("LineTo", &[("X", 2.0), ("Y", 0.0)]), ("LineTo", &[("X", 2.0), ("Y", 2.0)])];
    let low = 3.0;
    let page = PageBuilder::new()
        .shape(drawn_by_rows(1, (1.0, low), "1", &arc))
        .shape(drawn_by_rows(2, (3.3, low), "1", &sides))
        .shape(drawn_by_rows(3, (5.6, low), "0", &arc))
        .shape(drawn_by_rows(4, (7.9, low), "0", &sides));
    let doc = DocBuilder::new().page(1, page).build();
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    let mut w = edit_window_on(session, WIDE);
    assert_eq!(probe(&mut w, 2.0, low + 0.5), [1], "between a filled arc and the line from its end to its start");
    assert_eq!(probe(&mut w, 4.8, low + 0.5), [2], "inside a filled open polyline");
    assert_eq!(probe(&mut w, 6.6, low + 0.5), [] as [u32; 0], "the same arc without a fill");
    assert_eq!(probe(&mut w, 6.6, low + 1.0), [3], "its line");
    assert_eq!(probe(&mut w, 9.4, low + 0.5), [] as [u32; 0], "the same polyline without a fill");
    assert_eq!(probe(&mut w, 8.9, low + 1.0), [] as [u32; 0], "where no line closes it");
    assert_eq!(probe(&mut w, 8.9, low), [4], "its line");
}
